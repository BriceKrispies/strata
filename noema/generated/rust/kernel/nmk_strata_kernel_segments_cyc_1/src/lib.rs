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
use nmk_strata_kernel_aggregates_cyc_1::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_definitions::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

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
pub enum __nm_Tstd_Option_c96297e8 {
C0,
C1(Tstrata_kernel_segments_Batch),
}
#[derive(Clone)]
pub struct Tstd_Option_c96297e8 { pub v: Arc<__nm_Tstd_Option_c96297e8> }

impl Tstd_Option_c96297e8 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) } }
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
pub struct Tstd_Tuple2_9c80922e {
pub f_0: Tstrata_kernel_segments_Referencing,
pub f_1: Arc<Vec<Tstrata_types_Record>>,
}

impl Tstd_Tuple2_9c80922e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9c80922e { f_0: Tstrata_kernel_segments_Referencing { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_2: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_RecordId { f_0: 0u64 } }, f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9fae6ad9 {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Batch>>,
}

impl Tstd_Tuple2_9fae6ad9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9fae6ad9 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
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
pub struct Tstd_Tuple3_ac63af33 {
pub f_0: Tstd_Set_129b97bf,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_2: Arc<Vec<Tstrata_kernel_segments_Batch>>,
}

impl Tstd_Tuple3_ac63af33 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple3_ac63af33 { f_0: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple5_6d2c9438 {
pub f_0: Tstd_Set_129b97bf,
pub f_1: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_2: Tstd_Option_9c2dd50d,
pub f_3: u8,
pub f_4: Big,
}

impl Tstd_Tuple5_6d2c9438 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple5_6d2c9438 { f_0: Tstd_Set_129b97bf { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_3: 0u8, f_4: Big::default() } }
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
pub enum __nm_Tstrata_types_Result_f114a8ef {
C0(Tstrata_kernel_segments_SegmentWrite),
C1(Tstrata_types_DomainError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_f114a8ef { pub v: Arc<__nm_Tstrata_types_Result_f114a8ef> }

impl Tstrata_types_Result_f114a8ef {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(Tstrata_kernel_segments_SegmentWrite { f_0: Tstd_Map_b7f1bec7 { f_0: Arc::new(Vec::new()) }, f_1: Arc::new(Vec::new()), f_2: Arc::new(Vec::new()), f_3: Arc::new(Vec::new()), f_4: Arc::new(Vec::new()), f_5: Arc::new(Vec::new()), f_6: Arc::new(Vec::new()), f_7: Arc::new(Vec::new()), f_8: Arc::new(Vec::new()), f_9: Arc::new(Vec::new()), f_10: Arc::new(Vec::new()), f_11: Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) } })) } }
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

pub fn k_std_array_any_4deb9a73_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Target>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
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

pub fn k_std_array_any_a50ee0a0_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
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

pub fn k_std_array_bsearch_85c07e0c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Target) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_c8a45f0c_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_f878cb23_u(mut a0: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> Tstd_Tuple2_1d799ad8>, mut a2: Arc<Vec<Tstd_Tuple2_a59ed162>>, mut a3: Tstd_Tuple2_1d799ad8) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_6ae6083e_u(a0, a1, a2, a3, t_0, t_1);
}

pub fn k_std_array_bsearch_fb89db06_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>, mut a2: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a3: Tstrata_kernel_segments_Referencing) -> Big {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
t_0 = Big::S(0i64);
t_1 = __nm_bofu((((a2.len() as u64)) as u128));
return k_std_array_bsearch_go_e3ba14ef_u(a0, a1, a2, a3, t_0, t_1);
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

pub fn k_std_array_bsearch_go_c8a45f0c_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>, mut a2: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a3: Tstrata_kernel_segments_Target, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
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

pub fn k_std_array_bsearch_go_e3ba14ef_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>, mut a2: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a3: Tstrata_kernel_segments_Referencing, mut a4: Big, mut a5: Big) -> Big {
let mut t_0: u8 = 0u8;
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut x_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_9: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>);
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut r_13: Big = Big::default();
let mut r_14: Big = Big::default();
let mut tcp_a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut tcp_a1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Tstrata_kernel_segments_Referencing { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>);
let mut tcp_a2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut tcp_a3: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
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

pub fn k_std_array_concat_27633ede_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<Vec<Tstrata_kernel_segments_Batch>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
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

pub fn k_std_array_concat_5dae7524_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Referencing>>) -> Arc<Vec<Tstrata_kernel_segments_Referencing>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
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

pub fn k_std_array_concat_85ba4464_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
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

pub fn k_std_array_filter_95bb7281_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>, mut a1: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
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

pub fn k_std_array_insert_at_0a2e8aa4_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Referencing>>, mut a1: Big, mut a2: Tstrata_kernel_segments_Referencing) -> Arc<Vec<Tstrata_kernel_segments_Referencing>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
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
return k_std_array_concat_5dae7524_u(t_3, t_7);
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

pub fn k_std_array_insert_at_bcad8568_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a1: Big, mut a2: Tstrata_kernel_segments_Target) -> Arc<Vec<Tstrata_kernel_segments_Target>> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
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
return k_std_array_concat_85ba4464_u(t_3, t_7);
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

fn k_std_map_empty_c8a1f4a8__nm_init() -> Tstd_Map_ea03e5d9 {
let mut t_0: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstd_Tuple2_1bd63e95>::new());
return Tstd_Map_ea03e5d9 { f_0: t_0 };
}

pub fn k_std_map_empty_c8a1f4a8() -> Tstd_Map_ea03e5d9 {
thread_local! { static __NM_C: Tstd_Map_ea03e5d9 = k_std_map_empty_c8a1f4a8__nm_init(); }
__NM_C.with(|c| c.clone())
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

fn k_std_set_empty_f7be649e__nm_init() -> Tstd_Set_20622254 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Set_20622254 { f_0: t_0 };
}

pub fn k_std_set_empty_f7be649e() -> Tstd_Set_20622254 {
thread_local! { static __NM_C: Tstd_Set_20622254 = k_std_set_empty_f7be649e__nm_init(); }
__NM_C.with(|c| c.clone())
}

pub fn k_std_set_insert_2b2ce73a_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Tstd_Set_20622254, mut a2: Tstrata_kernel_segments_Referencing) -> Tstd_Set_20622254 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Tstrata_kernel_segments_Referencing { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Tstrata_kernel_segments_Referencing { k_std_set_insert_2b2ce73a_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing>) };
t_2 = k_std_set_elements_605ceef8(a1.clone());
x_3 = k_std_array_bsearch_fb89db06_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_605ceef8(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_0a2e8aa4_u(t_6, t_9, a2);
r_11 = Tstd_Set_20622254 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_2b2ce73a_u_l_0(mut a0: Tstrata_kernel_segments_Referencing) -> Tstrata_kernel_segments_Referencing {
return a0;
}

pub fn k_std_set_insert_4f68949e_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>, mut a1: Tstd_Set_1e124318, mut a2: Tstrata_kernel_segments_Target) -> Tstd_Set_1e124318 {
let mut t_1: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>);
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_11: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_kernel_segments_Target { k_std_set_insert_4f68949e_u_l_0(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target>) };
t_2 = k_std_set_elements_c3cea6e8(a1.clone());
x_3 = k_std_array_bsearch_85c07e0c_u(a0, t_1, t_2, a2.clone());
t_4 = Big::S(0i64);
t_5 = __nm_ble(t_4, x_3.clone());
if (t_5) != 0 {
r_11 = a1;
} else {
t_6 = k_std_set_elements_c3cea6e8(a1);
t_7 = __nm_bneg(x_3);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = k_std_array_insert_at_bcad8568_u(t_6, t_9, a2);
r_11 = Tstd_Set_1e124318 { f_0: t_10 };
}
return r_11;
}

pub fn k_std_set_insert_4f68949e_u_l_0(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Target {
return a0;
}

pub fn k_std_set_of_array_dfdbf636_u(mut a0: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_kernel_segments_Referencing>>) -> Tstd_Set_20622254 {
let mut t_0: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_1: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_2: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
t_0 = k_std_set_empty_f7be649e();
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
t_1 = k_std_set_insert_2b2ce73a_u(a0.clone(), t_1, t_2);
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

pub fn k_strata_kernel_segments_MAX_PREVIEW_43c65c28(mut a0: u8) -> u32 {
return 1000u32;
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

pub fn k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(mut a0: Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Tstd_Ordering { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>) };
}

pub fn k_strata_kernel_segments_Referencing_cmp_d4c5d6d4_l_0(mut cp_1: Tstrata_kernel_segments_Referencing, mut a0: Tstrata_kernel_segments_Referencing) -> Tstd_Ordering {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_10: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_11: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_15: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_17: Tstd_Ordering = Tstd_Ordering::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = a0.f_0.clone();
t_4 = k_strata_types_SegmentId_cmp_c8179957_u(t_2, t_3);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_17 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_5 = cp_1.f_1.clone();
t_6 = a0.f_1.clone();
t_7 = k_strata_types_ObjectTypeId_cmp_311ec8bc_u(t_5, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_16 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_8 = cp_1.f_2.clone();
t_9 = a0.f_2.clone();
t_10 = k_strata_types_FieldId_cmp_4d61d8d6_u(t_8, t_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_15 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
t_11 = cp_1.f_3.clone();
t_12 = a0.f_3.clone();
t_13 = k_strata_types_RecordId_cmp_56318dd7_u(t_11, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C0) };
}
__nm_Tstd_Ordering::C1 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C1) };
}
__nm_Tstd_Ordering::C2 => {
r_14 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_14;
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
r_17 = r_16;
}
__nm_Tstd_Ordering::C2 => {
r_17 = Tstd_Ordering { v: Arc::new(__nm_Tstd_Ordering::C2) };
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-define");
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

pub fn k_strata_kernel_segments_batch_current_c095229c(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_0(mut cp_9: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
t_8 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_batch_current_c095229c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
return k_std_array_any_831478f2_u(t_8, cp_9);
}

pub fn k_strata_kernel_segments_batch_current_c095229c_l_1(mut cp_3: Tstrata_types_SegmentId, mut cp_6: u64, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_2: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_4: u8 = 0u8;
let mut t_5: u64 = 0u64;
let mut t_7: u8 = 0u8;
t_2 = a0.f_0.clone();
t_4 = k_strata_types_SegmentId_eq_70eafeff_u(t_2, cp_3);
t_5 = a0.f_4.clone();
t_7 = (((t_5) == (cp_6)) as u8);
return ((t_4) & (t_7));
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

pub fn k_strata_kernel_segments_batch_load_f921f36f(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> { k_strata_kernel_segments_batch_load_f921f36f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_0(mut cp_25: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad> {
return { let __c0 = a0; let __c1 = cp_25; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_BatchLoad { k_strata_kernel_segments_batch_load_f921f36f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad>) };
}

pub fn k_strata_kernel_segments_batch_load_f921f36f_l_1(mut cp_2: Tstrata_kernel_segments_Batch, mut cp_4: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_BatchLoad {
let mut t_3: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_6: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u32 = 0u32;
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_12: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_14: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u32 = 0u32;
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u32 = 0u32;
let mut r_24: Tstrata_kernel_segments_BatchLoad = Tstrata_kernel_segments_BatchLoad::__nm_zero();
t_3 = cp_2.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchScope::C0 => {
t_5 = cp_4.f_2.clone();
t_6 = cp_2.f_3.clone();
t_7 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_7, t_8);
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_10 = ((__nm_btos(t_9)) as u32);
r_24 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C0(t_5, t_6, t_10)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C1(__f0, __f1) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
t_13 = cp_4.f_2.clone();
t_14 = cp_2.f_3.clone();
t_15 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_16 = Big::S(1i64);
t_17 = __nm_badd(t_15, t_16);
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_17.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_18 = ((__nm_btos(t_17)) as u32);
r_24 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C1(t_13, v_11, v_12, t_14, t_18)) };
}
__nm_Tstrata_kernel_segments_BatchScope::C2 => {
t_19 = cp_4.f_0.clone();
t_20 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_21 = Big::S(1i64);
t_22 = __nm_badd(t_20, t_21);
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_22.clone())))) != 0 {
__nm_fail("strata.kernel.segments.batch_load", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_23 = ((__nm_btos(t_22)) as u32);
r_24 = Tstrata_kernel_segments_BatchLoad { v: Arc::new(__nm_Tstrata_kernel_segments_BatchLoad::C2(t_19, a0, t_23)) };
}
_ => {
__nm_trap();
}
}
}
return r_24;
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

pub fn k_strata_kernel_segments_batch_targets_3dd986bb(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_0(mut cp_115: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Batch) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>> {
return { let __c0 = a0; let __c1 = cp_115; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> { k_strata_kernel_segments_batch_targets_3dd986bb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_1(mut cp_113: Tstrata_kernel_segments_Batch, mut cp_114: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>> {
return { let __c0 = cp_113; let __c1 = cp_114; let __c2 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> { k_strata_kernel_segments_batch_targets_3dd986bb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_2(mut cp_110: Tstrata_kernel_segments_Batch, mut cp_111: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_112: Arc<Vec<Tstrata_types_Record>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75> {
return { let __c0 = cp_110; let __c1 = cp_111; let __c2 = a0; let __c3 = cp_112; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_ad799d75 { k_strata_kernel_segments_batch_targets_3dd986bb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75>) };
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_3(mut cp_4: Tstrata_kernel_segments_Batch, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_33: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_63: Arc<Vec<Tstrata_types_Record>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_ad799d75 {
let mut x_5: Big = Big::default();
let mut t_7: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_8: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_14: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: u8 = 0u8;
let mut r_19: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut r_20: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_21: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_22: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_23: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_25: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut v_29: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_30: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_31: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_32: u8 = 0u8;
let mut x_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut r_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut x_39: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>);
let mut t_45: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut x_49: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_50: u8 = 0u8;
let mut t_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_52: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_55: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_56: u64 = 0u64;
let mut t_57: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_58: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_59: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut r_61: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_62: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: u8 = 0u8;
let mut r_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut x_69: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_72: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_73: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_81: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_82: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_83: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_84: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_85: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_86: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_87: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_89: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_90: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_91: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut r_92: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut x_93: Tstd_Tuple2_e6ca380d = Tstd_Tuple2_e6ca380d::__nm_zero();
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_96: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_97: u64 = 0u64;
let mut t_98: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_99: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_100: u64 = 0u64;
let mut t_101: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_102: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_103: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut r_105: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut x_106: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_107: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_108: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
let mut r_109: Tstd_Tuple2_ad799d75 = Tstd_Tuple2_ad799d75::__nm_zero();
x_5 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_7 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_6[__nm_ix(t_10)].clone();
{ let __nm_s = t_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_13 = t_9.f_0.clone();
t_14 = cp_4.f_0.clone();
t_15 = k_strata_types_SegmentId_eq_70eafeff_u(t_13, t_14);
if (t_15) != 0 {
t_16 = t_9.f_4.clone();
t_17 = cp_4.f_2.clone();
t_18 = (((t_16) == (t_17)) as u8);
if (t_18) != 0 {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_9)) };
} else {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_20 = r_19;
} else {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_8;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_22;
t_10 = (t_10).wrapping_add(1u64);
}
x_23 = t_8;
{ let __nm_s = x_23;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_24 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_25 = cp_4.f_0.clone();
t_26 = cp_4.f_1.clone();
t_27 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_26);
t_28 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_25, t_27)) };
r_109 = Tstd_Tuple2_ad799d75 { f_0: t_24, f_1: t_28 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_29 = __f0.clone();
t_30 = cp_4.f_1.clone();
t_31 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
t_32 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_30, t_31);
if (t_32) != 0 {
x_34 = __nm_bofu((((cp_33.len() as u64)) as u128));
t_35 = Big::S(0i64);
t_36 = __nm_ble(x_34.clone(), x_5.clone());
if (t_36) != 0 {
r_37 = x_34.clone();
} else {
r_37 = x_5.clone();
}
t_38 = __nm_bofu((((cp_33.len() as u64)) as u128));
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (((__nm_blt(r_37.clone(), Big::S(0i64))) | (((__nm_blt(t_38.clone(), t_35.clone())) | (__nm_blt(__nm_bsub(t_38.clone(), t_35.clone()), r_37.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_39 = __nm_arr_slice("strata.kernel.segments.batch_targets", cp_33, ((__nm_btos(t_35)) as u64), ((__nm_btos(r_37)) as u64));
t_44 = { let __c0 = v_29.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_Target { k_strata_kernel_segments_batch_targets_3dd986bb_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target>) };
t_45 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_46 = 0u64;
t_47 = (x_39.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
{ let __v = (&*(t_44.clone()))(x_39[__nm_ix(t_46)].clone()); __nm_push("strata.kernel.segments.batch_targets", &mut t_45, __v); }
t_46 = (t_46).wrapping_add(1u64);
}
x_49 = t_45;
t_50 = __nm_blt(x_5, x_34);
if (t_50) != 0 {
t_51 = cp_4.f_0.clone();
t_52 = cp_4.f_1.clone();
t_53 = cp_4.f_2.clone();
t_54 = cp_4.f_3.clone();
t_55 = cp_4.f_4.clone();
t_56 = cp_4.f_5.clone();
t_57 = Tstrata_kernel_segments_Batch { f_0: t_51, f_1: t_52, f_2: t_53, f_3: t_54, f_4: t_55, f_5: t_56, f_6: a0 };
r_61 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_57)) };
} else {
t_58 = cp_4.f_0.clone();
t_59 = cp_4.f_1.clone();
t_60 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_59);
r_61 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_58, t_60)) };
}
x_62 = r_61;
r_108 = Tstd_Tuple2_ad799d75 { f_0: x_49, f_1: x_62 };
} else {
x_64 = __nm_bofu((((cp_63.len() as u64)) as u128));
t_65 = Big::S(0i64);
t_66 = __nm_ble(x_64.clone(), x_5.clone());
if (t_66) != 0 {
r_67 = x_64.clone();
} else {
r_67 = x_5.clone();
}
t_68 = __nm_bofu((((cp_63.len() as u64)) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(r_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), t_65.clone())) | (__nm_blt(__nm_bsub(t_68.clone(), t_65.clone()), r_67.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.batch_targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_69 = __nm_arr_slice("strata.kernel.segments.batch_targets", cp_63, ((__nm_btos(t_65)) as u64), ((__nm_btos(r_67)) as u64));
t_70 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_71 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_72 = Tstd_Tuple2_e6ca380d { f_0: t_70, f_1: t_71 };
t_73 = t_72;
t_75 = 0u64;
t_76 = (x_69.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.segments.batch_targets");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_69[__nm_ix(t_75)].clone();
t_78 = v_29.f_9.clone();
t_79 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_74.clone(), t_78);
{ let __nm_s = t_79;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_80 = t_73.f_0.clone();
t_81 = t_74.f_0.clone();
t_82 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_81)) };
r_92 = Tstd_Tuple2_e6ca380d { f_0: t_80, f_1: t_82 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_83 = __f0.clone();
t_84 = t_73.f_0.clone();
t_85 = v_29.f_0.clone();
t_86 = t_74.f_0.clone();
t_87 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_86)) };
t_88 = Tstrata_kernel_segments_Target { f_0: t_85, f_1: v_83, f_2: t_87 };
t_89 = { let mut __t = t_84; let __v = t_88; __nm_push("strata.kernel.segments.batch_targets", &mut __t, __v); __t };
t_90 = t_74.f_0.clone();
t_91 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_90)) };
r_92 = Tstd_Tuple2_e6ca380d { f_0: t_89, f_1: t_91 };
}
_ => {
__nm_trap();
}
}
}
t_73 = r_92;
t_75 = (t_75).wrapping_add(1u64);
}
x_93 = t_73;
t_94 = __nm_blt(x_5, x_64);
if (t_94) != 0 {
t_95 = cp_4.f_0.clone();
t_96 = cp_4.f_1.clone();
t_97 = cp_4.f_2.clone();
t_98 = x_93.f_1.clone();
t_99 = cp_4.f_4.clone();
t_100 = cp_4.f_5.clone();
t_101 = Tstrata_kernel_segments_Batch { f_0: t_95, f_1: t_96, f_2: t_97, f_3: t_98, f_4: t_99, f_5: t_100, f_6: a0 };
r_105 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_101)) };
} else {
t_102 = cp_4.f_0.clone();
t_103 = cp_4.f_1.clone();
t_104 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_103);
r_105 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C1(t_102, t_104)) };
}
x_106 = r_105;
t_107 = x_93.f_0.clone();
r_108 = Tstd_Tuple2_ad799d75 { f_0: t_107, f_1: x_106 };
}
r_109 = r_108;
}
_ => {
__nm_trap();
}
}
}
return r_109;
}

pub fn k_strata_kernel_segments_batch_targets_3dd986bb_l_40(mut cp_41: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_Target {
let mut t_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_43: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
t_42 = a0.f_1.clone();
t_43 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
return Tstrata_kernel_segments_Target { f_0: cp_41, f_1: t_42, f_2: t_43 };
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

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_Record) -> Tstd_Set_9f8c6afd {
let mut t_0: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_12: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_14: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = { let __c0 = a0.f_6.clone(); let __c1 = a1.f_6.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_changed_fields_2feeca72_u_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_12 = a0.f_6.clone();
t_13 = k_std_map_keys_4df52101(t_12);
t_14 = a1.f_6.clone();
t_15 = k_std_map_keys_4df52101(t_14);
t_16 = k_std_array_concat_02eb6597_u(t_13, t_15);
t_17 = k_std_array_filter_39d6e810_u(t_11, t_16);
return k_std_set_of_array_9490bc44_u(t_0, t_17);
}

pub fn k_strata_kernel_segments_changed_fields_2feeca72_u_l_1(mut cp_3: Tstd_Map_53439446, mut cp_7: Tstd_Map_53439446, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_2: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_10: u8 = 0u8;
t_2 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_5 = k_std_map_get_or_f4cc90b5_u(t_2, cp_3, a0.clone(), t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) };
t_9 = k_std_map_get_or_f4cc90b5_u(t_6, cp_7, a0, t_8);
t_10 = k_strata_types_Value_eq_f48447d0_u(t_5, t_9);
return ((t_10) ^ (1u8));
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

pub fn k_strata_kernel_segments_decide_targets_b0650388(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_targets_b0650388_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_0(mut cp_574: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = a0; let __c1 = cp_574; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_targets_b0650388_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_1(mut cp_572: Tstrata_types_State, mut cp_573: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_572; let __c1 = a0; let __c2 = cp_573; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_targets_b0650388_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_2(mut cp_569: Tstrata_types_State, mut cp_570: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_571: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_569; let __c1 = a0; let __c2 = cp_570; let __c3 = cp_571; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_targets_b0650388_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3(mut cp_4: Tstrata_types_State, mut cp_27: Tstrata_kernel_segments_Rows, mut cp_28: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_56: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
let mut t_5: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_10: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_11: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_23: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_24: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_26: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_29: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_30: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_31: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_32: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_33: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut v_37: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_38: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_40: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_41: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_43: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_45: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_48: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_49: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_52: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_54: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut x_55: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_57: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_58: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_59: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_64: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_65: u8 = 0u8;
let mut r_66: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_67: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_68: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_69: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_70: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_71: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_72: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_73: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_74: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_75: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_76: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_77: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_81: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_82: u64 = 0u64;
let mut t_83: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_84: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_85: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_86: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_87: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_88: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_89: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_90: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_92: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_93: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_94: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_95: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_96: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_97: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_98: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_99: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_101: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_102: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_103: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_104: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_105: u8 = 0u8;
let mut t_106: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_107: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_109: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_110: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_112: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_113: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_115: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_116: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_117: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_118: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_119: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_120: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_121: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_122: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_123: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_124: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_125: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_126: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_127: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_128: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_129: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_130: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_131: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_132: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_133: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_134: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_135: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_137: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_138: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_139: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_140: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_141: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_142: u8 = 0u8;
let mut t_143: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut x_144: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_145: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_146: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_147: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut x_148: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_149: u8 = 0u8;
let mut x_150: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_152: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_153: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_154: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_155: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_156: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_157: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_158: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_159: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_160: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_161: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_162: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_163: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_164: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_165: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_166: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_167: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_168: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_169: u64 = 0u64;
let mut t_170: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_171: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_172: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_173: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_174: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_175: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_176: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_177: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_178: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_179: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_180: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_181: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_182: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_183: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_184: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_185: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_186: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_187: u64 = 0u64;
let mut t_188: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_189: u64 = 0u64;
let mut t_190: u64 = 0u64;
let mut t_191: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_192: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_193: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_194: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_195: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_196: u64 = 0u64;
let mut t_197: u64 = 0u64;
let mut t_198: u8 = 0u8;
let mut t_199: u8 = 0u8;
let mut t_200: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_201: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_202: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_204: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_205: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_206: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_207: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_208: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_209: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_210: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_211: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_212: u64 = 0u64;
let mut t_213: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_214: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_215: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_216: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_217: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_218: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_219: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_220: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_221: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_222: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_223: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_224: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_225: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_226: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_227: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_228: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_229: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_230: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_231: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_233: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_234: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_235: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_236: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_237: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_238: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_239: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_240: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_241: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_242: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_243: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_244: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_245: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_246: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_247: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_248: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_249: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_250: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_251: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_252: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_253: u64 = 0u64;
let mut t_254: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_255: u64 = 0u64;
let mut t_256: u64 = 0u64;
let mut t_257: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_258: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_259: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_260: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_261: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_262: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_263: u8 = 0u8;
let mut t_264: u8 = 0u8;
let mut t_265: u8 = 0u8;
let mut r_266: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_267: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_268: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_269: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_270: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_271: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_272: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_273: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_274: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_275: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_276: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_277: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_279: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_280: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_281: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_282: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_283: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_284: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_285: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_286: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_287: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_290: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_291: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_292: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_294: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_295: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_296: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_297: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_298: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_299: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_300: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_301: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_302: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_303: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_304: u8 = 0u8;
let mut t_305: u8 = 0u8;
let mut t_306: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_307: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_308: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_309: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_310: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_311: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_312: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_313: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_314: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_315: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_316: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_317: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_318: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_319: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_320: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_321: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_322: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_323: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_324: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_325: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_326: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_327: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_328: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_329: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_330: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_331: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_332: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_333: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut x_334: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_335: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut x_336: u8 = 0u8;
let mut x_337: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_338: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_339: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_340: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_341: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_342: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_343: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_344: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_345: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_346: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_347: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_348: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_349: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_350: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_351: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_352: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_353: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_354: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_355: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_356: u64 = 0u64;
let mut t_357: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_358: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_359: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_360: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_361: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_362: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_363: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_364: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_365: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_366: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_367: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_368: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_369: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_370: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_371: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_372: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_373: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_374: u64 = 0u64;
let mut t_375: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_376: u64 = 0u64;
let mut t_377: u64 = 0u64;
let mut t_378: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_379: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_380: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_381: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_382: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_383: u64 = 0u64;
let mut t_384: u64 = 0u64;
let mut t_385: u8 = 0u8;
let mut t_386: u8 = 0u8;
let mut t_387: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_388: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_389: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_390: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_391: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_392: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_393: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_394: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_395: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_396: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_397: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_398: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_399: u64 = 0u64;
let mut t_400: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_401: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_402: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_403: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_404: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_405: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_406: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_407: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_408: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_409: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_410: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_411: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_412: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_413: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_414: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_415: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_416: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_417: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_418: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_419: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_420: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_421: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_422: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_423: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_424: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_425: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_426: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_427: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_428: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_429: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_430: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_431: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_432: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_433: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_434: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_435: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_436: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_437: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_438: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_439: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_440: u64 = 0u64;
let mut t_441: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_442: u64 = 0u64;
let mut t_443: u64 = 0u64;
let mut t_444: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_445: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_446: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_447: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_448: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_449: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_450: u8 = 0u8;
let mut t_451: u8 = 0u8;
let mut t_452: u8 = 0u8;
let mut r_453: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_454: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_455: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_456: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_457: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_458: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_459: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_460: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_461: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_462: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_463: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_464: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_465: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_466: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_467: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_468: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_469: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_470: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_471: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_472: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_473: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_474: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_475: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_476: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_477: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_478: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_479: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_480: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_481: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_482: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_483: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_484: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_485: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_486: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_487: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_488: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_489: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_490: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_491: u8 = 0u8;
let mut t_492: u8 = 0u8;
let mut t_493: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_494: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_495: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_496: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_497: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_498: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_499: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_500: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_501: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_502: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_503: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_504: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_505: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_506: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_507: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_508: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_509: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_510: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_511: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_512: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_513: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_514: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut r_515: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut x_516: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_517: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut v_518: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_519: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_520: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_521: u8 = 0u8;
let mut t_522: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_523: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_524: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_525: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_526: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_527: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_528: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_529: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_530: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_531: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_532: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_533: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_534: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_535: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_536: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_537: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_538: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_539: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_540: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_541: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut r_542: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_543: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_544: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_545: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_546: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_547: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut t_548: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_549: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_550: Arc<str> = Arc::<str>::from("");
let mut t_551: Arc<str> = Arc::<str>::from("");
let mut t_552: Arc<str> = Arc::<str>::from("");
let mut t_553: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_554: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_555: Arc<str> = Arc::<str>::from("");
let mut t_556: Arc<str> = Arc::<str>::from("");
let mut t_557: Arc<str> = Arc::<str>::from("");
let mut t_558: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_559: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_560: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut r_561: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_562: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_563: Tstrata_types_Result_44c501b1 = Tstrata_types_Result_44c501b1::__nm_zero();
let mut v_564: Tstd_Tuple2_fada4cb3 = Tstd_Tuple2_fada4cb3::__nm_zero();
let mut t_565: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_566: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_567: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut r_568: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_5 = cp_4.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, Arc::<str>::from("no such tenant"));
r_568 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0.clone();
t_9 = cp_4.f_2.clone();
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_8, f_1: t_9 };
t_11 = k_std_map_empty_07528fba();
t_12 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_13 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_14 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_15 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_16 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_17 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_18 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_19 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_20 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_21 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_22 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_23 = Tstrata_kernel_segments_SegmentWrite { f_0: t_11, f_1: t_12, f_2: t_13, f_3: t_14, f_4: t_15, f_5: t_16, f_6: t_17, f_7: t_18, f_8: t_19, f_9: t_20, f_10: t_21, f_11: t_22 };
t_24 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_25 = Arc::new(Vec::<Tstrata_types_Check>::new());
x_26 = Tstrata_kernel_segments_Decided { f_0: t_23, f_1: t_24, f_2: t_25 };
t_29 = k_std_set_empty_dfc58152();
t_30 = Tstd_Tuple2_fada4cb3 { f_0: x_26, f_1: t_29 };
t_31 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_30)) };
t_32 = t_31;
t_34 = 0u64;
t_35 = (cp_28.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = cp_28[__nm_ix(t_34)].clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_37 = __f0.clone();
t_38 = t_33.f_0.clone();
t_39 = t_33.f_1.clone();
x_40 = Tstd_Tuple2_8b48a8ec { f_0: t_38, f_1: t_39 };
t_41 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_42 = k_std_Tuple2_cmp_4dab94eb(t_41);
t_43 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_44 = (&*(t_42))(t_43);
t_45 = v_37.f_1.clone();
t_46 = k_std_set_has_51e6e3b1_u(t_44, t_45, x_40.clone());
if (t_46) != 0 {
t_47 = v_37.f_0.clone();
t_48 = v_37.f_1.clone();
t_49 = Tstd_Tuple2_fada4cb3 { f_0: t_47, f_1: t_48 };
r_561 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_49)) };
} else {
t_50 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_51 = k_std_Tuple2_cmp_4dab94eb(t_50);
t_52 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_53 = (&*(t_51))(t_52);
t_54 = v_37.f_1.clone();
x_55 = k_std_set_insert_0b86739c_u(t_53, t_54, x_40.clone());
t_57 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_58 = t_57;
t_60 = 0u64;
t_61 = (cp_56.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.segments.decide_targets");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = cp_56[__nm_ix(t_60)].clone();
{ let __nm_s = t_58.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_63 = t_59.f_0.clone();
t_64 = t_33.f_0.clone();
t_65 = k_strata_types_SegmentId_eq_70eafeff_u(t_63, t_64);
if (t_65) != 0 {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_59)) };
} else {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_68 = r_66;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_67 = __f0.clone();
r_68 = t_58;
}
_ => {
__nm_trap();
}
}
}
t_58 = r_68;
t_60 = (t_60).wrapping_add(1u64);
}
x_69 = t_58;
{ let __nm_s = x_69;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_70 = v_37.f_0.clone();
t_71 = Tstd_Tuple2_fada4cb3 { f_0: t_70, f_1: x_55 };
r_560 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_71)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_37.f_0.clone();
t_74 = t_73.f_0.clone();
t_75 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_76 = t_74.f_0.clone();
t_77 = v_72.f_0.clone();
t_78 = k_std_map_has_44c3bb35_u(t_75, t_76, t_77);
if (t_78) != 0 {
r_84 = t_74.f_0.clone();
} else {
t_79 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_80 = t_74.f_0.clone();
t_81 = v_72.f_0.clone();
t_82 = v_72.f_4.clone();
t_83 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_82)) };
r_84 = k_std_map_insert_7ddb8aa8_u(t_79, t_80, t_81, t_83);
}
t_85 = t_74.f_1.clone();
t_86 = t_74.f_2.clone();
t_87 = t_74.f_3.clone();
t_88 = t_74.f_4.clone();
t_89 = t_74.f_5.clone();
t_90 = t_74.f_6.clone();
t_91 = t_74.f_7.clone();
t_92 = t_74.f_8.clone();
t_93 = t_74.f_9.clone();
t_94 = t_74.f_10.clone();
t_95 = t_74.f_11.clone();
t_96 = Tstrata_kernel_segments_SegmentWrite { f_0: r_84, f_1: t_85, f_2: t_86, f_3: t_87, f_4: t_88, f_5: t_89, f_6: t_90, f_7: t_91, f_8: t_92, f_9: t_93, f_10: t_94, f_11: t_95 };
t_97 = t_73.f_1.clone();
t_98 = t_73.f_2.clone();
x_99 = Tstrata_kernel_segments_Decided { f_0: t_96, f_1: t_97, f_2: t_98 };
t_100 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_101 = k_std_Tuple2_cmp_4dab94eb(t_100);
t_102 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_103 = (&*(t_101))(t_102);
t_104 = cp_27.f_0.clone();
t_105 = k_std_set_has_51e6e3b1_u(t_103, t_104, x_40.clone());
if (t_105) != 0 {
t_106 = x_99.f_0.clone();
t_107 = t_106.f_0.clone();
t_108 = t_106.f_1.clone();
t_109 = v_72.f_0.clone();
t_110 = t_33.f_1.clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_112 = k_std_Tuple2_cmp_4dab94eb(t_111);
t_113 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_114 = (&*(t_112))(t_113);
t_115 = cp_27.f_1.clone();
t_116 = k_std_map_get_3c6714a7_u(t_114, t_115, x_40.clone());
t_117 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_118 = k_std_Tuple2_cmp_4dab94eb(t_117);
t_119 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_120 = (&*(t_118))(t_119);
t_121 = cp_27.f_2.clone();
t_122 = k_std_map_get_ddb72bdb_u(t_120, t_121, x_40.clone());
t_123 = Tstrata_kernel_segments_Seen { f_0: t_109, f_1: t_110, f_2: t_116, f_3: t_122 };
t_124 = { let mut __t = t_108; let __v = t_123; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_125 = t_106.f_2.clone();
t_126 = t_106.f_3.clone();
t_127 = t_106.f_4.clone();
t_128 = t_106.f_5.clone();
t_129 = t_106.f_6.clone();
t_130 = t_106.f_7.clone();
t_131 = t_106.f_8.clone();
t_132 = t_106.f_9.clone();
t_133 = t_106.f_10.clone();
t_134 = t_106.f_11.clone();
t_135 = Tstrata_kernel_segments_SegmentWrite { f_0: t_107, f_1: t_124, f_2: t_125, f_3: t_126, f_4: t_127, f_5: t_128, f_6: t_129, f_7: t_130, f_8: t_131, f_9: t_132, f_10: t_133, f_11: t_134 };
t_136 = x_99.f_1.clone();
t_137 = x_99.f_2.clone();
x_138 = Tstrata_kernel_segments_Decided { f_0: t_135, f_1: t_136, f_2: t_137 };
t_139 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_140 = cp_27.f_3.clone();
t_141 = t_33.f_1.clone();
t_142 = k_std_set_has_f7dc0dff_u(t_139, t_140, t_141);
if (t_142) != 0 {
t_143 = Tstd_Tuple2_fada4cb3 { f_0: x_138, f_1: x_55 };
r_547 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_143)) };
} else {
x_144 = k_strata_kernel_segments_locate_b6f1ef24_u(v_72.clone(), x_10.clone(), t_33.clone());
{ let __nm_s = x_144;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_145 = __f0.clone();
{ let __nm_s = v_145;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_146 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
t_147 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
x_148 = Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: t_146, f_2: t_147 };
x_149 = x_148.f_0.clone();
x_150 = x_148.f_1.clone();
t_151 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_152 = k_std_Tuple2_cmp_4dab94eb(t_151);
t_153 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_154 = (&*(t_152))(t_153);
t_155 = cp_27.f_1.clone();
t_156 = k_std_map_get_3c6714a7_u(t_154, t_155, x_40.clone());
{ let __nm_s = t_156;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_149) != 0 {
t_157 = x_138.f_0.clone();
t_158 = t_157.f_0.clone();
t_159 = t_157.f_1.clone();
t_160 = t_157.f_2.clone();
t_161 = t_157.f_3.clone();
t_162 = t_157.f_4.clone();
t_163 = t_157.f_5.clone();
t_164 = v_72.f_0.clone();
t_165 = t_33.f_1.clone();
t_166 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_167 = v_72.f_0.clone();
t_168 = t_33.f_1.clone();
t_169 = v_72.f_4.clone();
t_170 = a0.f_3.clone();
t_171 = Tstrata_kernel_segments_Membership { f_0: t_167, f_1: t_168, f_2: t_169, f_3: t_170 };
t_172 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_171)) };
t_173 = Tstrata_kernel_segments_MembershipChange { f_0: t_164, f_1: t_165, f_2: t_166, f_3: t_172 };
t_174 = { let mut __t = t_163; let __v = t_173; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_175 = t_157.f_6.clone();
t_176 = t_157.f_7.clone();
t_177 = t_157.f_8.clone();
t_178 = t_157.f_9.clone();
t_179 = t_157.f_10.clone();
t_180 = t_157.f_11.clone();
t_181 = Tstrata_kernel_segments_SegmentWrite { f_0: t_158, f_1: t_159, f_2: t_160, f_3: t_161, f_4: t_162, f_5: t_174, f_6: t_175, f_7: t_176, f_8: t_177, f_9: t_178, f_10: t_179, f_11: t_180 };
t_182 = x_138.f_1.clone();
t_183 = v_72.f_0.clone();
t_184 = t_33.f_1.clone();
t_185 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
t_186 = a0.f_0.clone();
t_187 = v_72.f_4.clone();
t_188 = a0.f_2.clone();
t_189 = a0.f_1.clone();
t_190 = (t_189).wrapping_add(1u64);
t_191 = Tstrata_types_SegmentMembershipEvent { f_0: t_183, f_1: t_184, f_2: t_185, f_3: t_186, f_4: t_187, f_5: t_188, f_6: t_190 };
t_192 = { let mut __t = t_182; let __v = t_191; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_193 = x_138.f_2.clone();
r_194 = Tstrata_kernel_segments_Decided { f_0: t_181, f_1: t_192, f_2: t_193 };
} else {
r_194 = x_138;
}
r_261 = r_194;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_195 = __f0.clone();
if (x_149) != 0 {
t_196 = v_195.f_2.clone();
t_197 = v_72.f_4.clone();
t_198 = (((t_196) == (t_197)) as u8);
t_199 = ((t_198) ^ (1u8));
if (t_199) != 0 {
t_200 = x_138.f_0.clone();
t_201 = t_200.f_0.clone();
t_202 = t_200.f_1.clone();
t_203 = t_200.f_2.clone();
t_204 = t_200.f_3.clone();
t_205 = t_200.f_4.clone();
t_206 = t_200.f_5.clone();
t_207 = v_72.f_0.clone();
t_208 = t_33.f_1.clone();
t_209 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_195.clone())) };
t_210 = v_195.f_0.clone();
t_211 = v_195.f_1.clone();
t_212 = v_72.f_4.clone();
t_213 = v_195.f_3.clone();
t_214 = Tstrata_kernel_segments_Membership { f_0: t_210, f_1: t_211, f_2: t_212, f_3: t_213 };
t_215 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_214)) };
t_216 = Tstrata_kernel_segments_MembershipChange { f_0: t_207, f_1: t_208, f_2: t_209, f_3: t_215 };
t_217 = { let mut __t = t_206; let __v = t_216; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_218 = t_200.f_6.clone();
t_219 = t_200.f_7.clone();
t_220 = t_200.f_8.clone();
t_221 = t_200.f_9.clone();
t_222 = t_200.f_10.clone();
t_223 = t_200.f_11.clone();
t_224 = Tstrata_kernel_segments_SegmentWrite { f_0: t_201, f_1: t_202, f_2: t_203, f_3: t_204, f_4: t_205, f_5: t_217, f_6: t_218, f_7: t_219, f_8: t_220, f_9: t_221, f_10: t_222, f_11: t_223 };
t_225 = x_138.f_1.clone();
t_226 = x_138.f_2.clone();
r_227 = Tstrata_kernel_segments_Decided { f_0: t_224, f_1: t_225, f_2: t_226 };
} else {
r_227 = x_138;
}
r_260 = r_227;
} else {
t_228 = x_138.f_0.clone();
t_229 = t_228.f_0.clone();
t_230 = t_228.f_1.clone();
t_231 = t_228.f_2.clone();
t_232 = t_228.f_3.clone();
t_233 = t_228.f_4.clone();
t_234 = t_228.f_5.clone();
t_235 = v_72.f_0.clone();
t_236 = t_33.f_1.clone();
t_237 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_195)) };
t_238 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_239 = Tstrata_kernel_segments_MembershipChange { f_0: t_235, f_1: t_236, f_2: t_237, f_3: t_238 };
t_240 = { let mut __t = t_234; let __v = t_239; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_241 = t_228.f_6.clone();
t_242 = t_228.f_7.clone();
t_243 = t_228.f_8.clone();
t_244 = t_228.f_9.clone();
t_245 = t_228.f_10.clone();
t_246 = t_228.f_11.clone();
t_247 = Tstrata_kernel_segments_SegmentWrite { f_0: t_229, f_1: t_230, f_2: t_231, f_3: t_232, f_4: t_233, f_5: t_240, f_6: t_241, f_7: t_242, f_8: t_243, f_9: t_244, f_10: t_245, f_11: t_246 };
t_248 = x_138.f_1.clone();
t_249 = v_72.f_0.clone();
t_250 = t_33.f_1.clone();
t_251 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_252 = a0.f_0.clone();
t_253 = v_72.f_4.clone();
t_254 = a0.f_2.clone();
t_255 = a0.f_1.clone();
t_256 = (t_255).wrapping_add(1u64);
t_257 = Tstrata_types_SegmentMembershipEvent { f_0: t_249, f_1: t_250, f_2: t_251, f_3: t_252, f_4: t_253, f_5: t_254, f_6: t_256 };
t_258 = { let mut __t = t_248; let __v = t_257; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_259 = x_138.f_2.clone();
r_260 = Tstrata_kernel_segments_Decided { f_0: t_247, f_1: t_258, f_2: t_259 };
}
r_261 = r_260;
}
_ => {
__nm_trap();
}
}
}
x_262 = r_261;
t_263 = v_72.f_5.clone();
t_264 = v_72.f_6.clone();
t_265 = ((t_263) & (t_264));
if (t_265) != 0 {
r_266 = x_150;
} else {
r_266 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
{ let __nm_s = r_266;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_267 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_268 = k_std_Tuple2_cmp_4dab94eb(t_267);
t_269 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_270 = (&*(t_268))(t_269);
t_271 = cp_27.f_2.clone();
t_272 = k_std_map_get_ddb72bdb_u(t_270, t_271, x_40);
{ let __nm_s = t_272;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_294 = x_262;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_273 = __f0.clone();
t_274 = x_262.f_0.clone();
t_275 = t_274.f_0.clone();
t_276 = t_274.f_1.clone();
t_277 = t_274.f_2.clone();
t_278 = t_274.f_3.clone();
t_279 = t_274.f_4.clone();
t_280 = t_274.f_5.clone();
t_281 = t_274.f_6.clone();
t_282 = v_72.f_0.clone();
t_283 = t_33.f_1.clone();
t_284 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_282, t_283)) };
t_285 = { let mut __t = t_281; let __v = t_284; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_286 = t_274.f_7.clone();
t_287 = t_274.f_8.clone();
t_288 = t_274.f_9.clone();
t_289 = t_274.f_10.clone();
t_290 = t_274.f_11.clone();
t_291 = Tstrata_kernel_segments_SegmentWrite { f_0: t_275, f_1: t_276, f_2: t_277, f_3: t_278, f_4: t_279, f_5: t_280, f_6: t_285, f_7: t_286, f_8: t_287, f_9: t_288, f_10: t_289, f_11: t_290 };
t_292 = x_262.f_1.clone();
t_293 = x_262.f_2.clone();
r_294 = Tstrata_kernel_segments_Decided { f_0: t_291, f_1: t_292, f_2: t_293 };
}
_ => {
__nm_trap();
}
}
}
r_328 = r_294;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_295 = __f0.clone();
t_296 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_297 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_298 = k_std_Tuple2_cmp_4dab94eb(t_297);
t_299 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_300 = (&*(t_298))(t_299);
t_301 = cp_27.f_2.clone();
t_302 = k_std_map_get_ddb72bdb_u(t_300, t_301, x_40);
t_303 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_295.clone())) };
t_304 = k_std_Option_eq_39d8a494_u(t_296, t_302, t_303);
t_305 = ((t_304) ^ (1u8));
if (t_305) != 0 {
t_306 = x_262.f_0.clone();
t_307 = t_306.f_0.clone();
t_308 = t_306.f_1.clone();
t_309 = t_306.f_2.clone();
t_310 = t_306.f_3.clone();
t_311 = t_306.f_4.clone();
t_312 = t_306.f_5.clone();
t_313 = t_306.f_6.clone();
t_314 = v_72.f_0.clone();
t_315 = t_33.f_1.clone();
t_316 = Tstrata_kernel_segments_Wake { f_0: t_314, f_1: t_315, f_2: v_295 };
t_317 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_316)) };
t_318 = { let mut __t = t_313; let __v = t_317; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_319 = t_306.f_7.clone();
t_320 = t_306.f_8.clone();
t_321 = t_306.f_9.clone();
t_322 = t_306.f_10.clone();
t_323 = t_306.f_11.clone();
t_324 = Tstrata_kernel_segments_SegmentWrite { f_0: t_307, f_1: t_308, f_2: t_309, f_3: t_310, f_4: t_311, f_5: t_312, f_6: t_318, f_7: t_319, f_8: t_320, f_9: t_321, f_10: t_322, f_11: t_323 };
t_325 = x_262.f_1.clone();
t_326 = x_262.f_2.clone();
r_327 = Tstrata_kernel_segments_Decided { f_0: t_324, f_1: t_325, f_2: t_326 };
} else {
r_327 = x_262;
}
r_328 = r_327;
}
_ => {
__nm_trap();
}
}
}
x_329 = r_328;
t_330 = Tstd_Tuple2_fada4cb3 { f_0: x_329, f_1: x_55 };
r_544 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_330)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_331 = __f0.clone();
t_332 = t_33.f_1.clone();
t_333 = a0.f_3.clone();
x_334 = k_strata_kernel_segments_evaluate_4531040b_u(v_72.clone(), cp_4.clone(), v_331, t_332, t_333);
{ let __nm_s = x_334;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_335 = __f0.clone();
x_336 = v_335.f_0.clone();
x_337 = v_335.f_1.clone();
t_338 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_339 = k_std_Tuple2_cmp_4dab94eb(t_338);
t_340 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_341 = (&*(t_339))(t_340);
t_342 = cp_27.f_1.clone();
t_343 = k_std_map_get_3c6714a7_u(t_341, t_342, x_40.clone());
{ let __nm_s = t_343;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
if (x_336) != 0 {
t_344 = x_138.f_0.clone();
t_345 = t_344.f_0.clone();
t_346 = t_344.f_1.clone();
t_347 = t_344.f_2.clone();
t_348 = t_344.f_3.clone();
t_349 = t_344.f_4.clone();
t_350 = t_344.f_5.clone();
t_351 = v_72.f_0.clone();
t_352 = t_33.f_1.clone();
t_353 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_354 = v_72.f_0.clone();
t_355 = t_33.f_1.clone();
t_356 = v_72.f_4.clone();
t_357 = a0.f_3.clone();
t_358 = Tstrata_kernel_segments_Membership { f_0: t_354, f_1: t_355, f_2: t_356, f_3: t_357 };
t_359 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_358)) };
t_360 = Tstrata_kernel_segments_MembershipChange { f_0: t_351, f_1: t_352, f_2: t_353, f_3: t_359 };
t_361 = { let mut __t = t_350; let __v = t_360; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_362 = t_344.f_6.clone();
t_363 = t_344.f_7.clone();
t_364 = t_344.f_8.clone();
t_365 = t_344.f_9.clone();
t_366 = t_344.f_10.clone();
t_367 = t_344.f_11.clone();
t_368 = Tstrata_kernel_segments_SegmentWrite { f_0: t_345, f_1: t_346, f_2: t_347, f_3: t_348, f_4: t_349, f_5: t_361, f_6: t_362, f_7: t_363, f_8: t_364, f_9: t_365, f_10: t_366, f_11: t_367 };
t_369 = x_138.f_1.clone();
t_370 = v_72.f_0.clone();
t_371 = t_33.f_1.clone();
t_372 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) };
t_373 = a0.f_0.clone();
t_374 = v_72.f_4.clone();
t_375 = a0.f_2.clone();
t_376 = a0.f_1.clone();
t_377 = (t_376).wrapping_add(1u64);
t_378 = Tstrata_types_SegmentMembershipEvent { f_0: t_370, f_1: t_371, f_2: t_372, f_3: t_373, f_4: t_374, f_5: t_375, f_6: t_377 };
t_379 = { let mut __t = t_369; let __v = t_378; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_380 = x_138.f_2.clone();
r_381 = Tstrata_kernel_segments_Decided { f_0: t_368, f_1: t_379, f_2: t_380 };
} else {
r_381 = x_138;
}
r_448 = r_381;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_382 = __f0.clone();
if (x_336) != 0 {
t_383 = v_382.f_2.clone();
t_384 = v_72.f_4.clone();
t_385 = (((t_383) == (t_384)) as u8);
t_386 = ((t_385) ^ (1u8));
if (t_386) != 0 {
t_387 = x_138.f_0.clone();
t_388 = t_387.f_0.clone();
t_389 = t_387.f_1.clone();
t_390 = t_387.f_2.clone();
t_391 = t_387.f_3.clone();
t_392 = t_387.f_4.clone();
t_393 = t_387.f_5.clone();
t_394 = v_72.f_0.clone();
t_395 = t_33.f_1.clone();
t_396 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_382.clone())) };
t_397 = v_382.f_0.clone();
t_398 = v_382.f_1.clone();
t_399 = v_72.f_4.clone();
t_400 = v_382.f_3.clone();
t_401 = Tstrata_kernel_segments_Membership { f_0: t_397, f_1: t_398, f_2: t_399, f_3: t_400 };
t_402 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_401)) };
t_403 = Tstrata_kernel_segments_MembershipChange { f_0: t_394, f_1: t_395, f_2: t_396, f_3: t_402 };
t_404 = { let mut __t = t_393; let __v = t_403; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_405 = t_387.f_6.clone();
t_406 = t_387.f_7.clone();
t_407 = t_387.f_8.clone();
t_408 = t_387.f_9.clone();
t_409 = t_387.f_10.clone();
t_410 = t_387.f_11.clone();
t_411 = Tstrata_kernel_segments_SegmentWrite { f_0: t_388, f_1: t_389, f_2: t_390, f_3: t_391, f_4: t_392, f_5: t_404, f_6: t_405, f_7: t_406, f_8: t_407, f_9: t_408, f_10: t_409, f_11: t_410 };
t_412 = x_138.f_1.clone();
t_413 = x_138.f_2.clone();
r_414 = Tstrata_kernel_segments_Decided { f_0: t_411, f_1: t_412, f_2: t_413 };
} else {
r_414 = x_138;
}
r_447 = r_414;
} else {
t_415 = x_138.f_0.clone();
t_416 = t_415.f_0.clone();
t_417 = t_415.f_1.clone();
t_418 = t_415.f_2.clone();
t_419 = t_415.f_3.clone();
t_420 = t_415.f_4.clone();
t_421 = t_415.f_5.clone();
t_422 = v_72.f_0.clone();
t_423 = t_33.f_1.clone();
t_424 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_382)) };
t_425 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
t_426 = Tstrata_kernel_segments_MembershipChange { f_0: t_422, f_1: t_423, f_2: t_424, f_3: t_425 };
t_427 = { let mut __t = t_421; let __v = t_426; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_428 = t_415.f_6.clone();
t_429 = t_415.f_7.clone();
t_430 = t_415.f_8.clone();
t_431 = t_415.f_9.clone();
t_432 = t_415.f_10.clone();
t_433 = t_415.f_11.clone();
t_434 = Tstrata_kernel_segments_SegmentWrite { f_0: t_416, f_1: t_417, f_2: t_418, f_3: t_419, f_4: t_420, f_5: t_427, f_6: t_428, f_7: t_429, f_8: t_430, f_9: t_431, f_10: t_432, f_11: t_433 };
t_435 = x_138.f_1.clone();
t_436 = v_72.f_0.clone();
t_437 = t_33.f_1.clone();
t_438 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_439 = a0.f_0.clone();
t_440 = v_72.f_4.clone();
t_441 = a0.f_2.clone();
t_442 = a0.f_1.clone();
t_443 = (t_442).wrapping_add(1u64);
t_444 = Tstrata_types_SegmentMembershipEvent { f_0: t_436, f_1: t_437, f_2: t_438, f_3: t_439, f_4: t_440, f_5: t_441, f_6: t_443 };
t_445 = { let mut __t = t_435; let __v = t_444; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_446 = x_138.f_2.clone();
r_447 = Tstrata_kernel_segments_Decided { f_0: t_434, f_1: t_445, f_2: t_446 };
}
r_448 = r_447;
}
_ => {
__nm_trap();
}
}
}
x_449 = r_448;
t_450 = v_72.f_5.clone();
t_451 = v_72.f_6.clone();
t_452 = ((t_450) & (t_451));
if (t_452) != 0 {
r_453 = x_337;
} else {
r_453 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
{ let __nm_s = r_453;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
t_454 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_455 = k_std_Tuple2_cmp_4dab94eb(t_454);
t_456 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_457 = (&*(t_455))(t_456);
t_458 = cp_27.f_2.clone();
t_459 = k_std_map_get_ddb72bdb_u(t_457, t_458, x_40);
{ let __nm_s = t_459;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_481 = x_449;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_460 = __f0.clone();
t_461 = x_449.f_0.clone();
t_462 = t_461.f_0.clone();
t_463 = t_461.f_1.clone();
t_464 = t_461.f_2.clone();
t_465 = t_461.f_3.clone();
t_466 = t_461.f_4.clone();
t_467 = t_461.f_5.clone();
t_468 = t_461.f_6.clone();
t_469 = v_72.f_0.clone();
t_470 = t_33.f_1.clone();
t_471 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_469, t_470)) };
t_472 = { let mut __t = t_468; let __v = t_471; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_473 = t_461.f_7.clone();
t_474 = t_461.f_8.clone();
t_475 = t_461.f_9.clone();
t_476 = t_461.f_10.clone();
t_477 = t_461.f_11.clone();
t_478 = Tstrata_kernel_segments_SegmentWrite { f_0: t_462, f_1: t_463, f_2: t_464, f_3: t_465, f_4: t_466, f_5: t_467, f_6: t_472, f_7: t_473, f_8: t_474, f_9: t_475, f_10: t_476, f_11: t_477 };
t_479 = x_449.f_1.clone();
t_480 = x_449.f_2.clone();
r_481 = Tstrata_kernel_segments_Decided { f_0: t_478, f_1: t_479, f_2: t_480 };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_481;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_482 = __f0.clone();
t_483 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_484 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_485 = k_std_Tuple2_cmp_4dab94eb(t_484);
t_486 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_487 = (&*(t_485))(t_486);
t_488 = cp_27.f_2.clone();
t_489 = k_std_map_get_ddb72bdb_u(t_487, t_488, x_40);
t_490 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_482.clone())) };
t_491 = k_std_Option_eq_39d8a494_u(t_483, t_489, t_490);
t_492 = ((t_491) ^ (1u8));
if (t_492) != 0 {
t_493 = x_449.f_0.clone();
t_494 = t_493.f_0.clone();
t_495 = t_493.f_1.clone();
t_496 = t_493.f_2.clone();
t_497 = t_493.f_3.clone();
t_498 = t_493.f_4.clone();
t_499 = t_493.f_5.clone();
t_500 = t_493.f_6.clone();
t_501 = v_72.f_0.clone();
t_502 = t_33.f_1.clone();
t_503 = Tstrata_kernel_segments_Wake { f_0: t_501, f_1: t_502, f_2: v_482 };
t_504 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_503)) };
t_505 = { let mut __t = t_500; let __v = t_504; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_506 = t_493.f_7.clone();
t_507 = t_493.f_8.clone();
t_508 = t_493.f_9.clone();
t_509 = t_493.f_10.clone();
t_510 = t_493.f_11.clone();
t_511 = Tstrata_kernel_segments_SegmentWrite { f_0: t_494, f_1: t_495, f_2: t_496, f_3: t_497, f_4: t_498, f_5: t_499, f_6: t_505, f_7: t_506, f_8: t_507, f_9: t_508, f_10: t_509, f_11: t_510 };
t_512 = x_449.f_1.clone();
t_513 = x_449.f_2.clone();
r_514 = Tstrata_kernel_segments_Decided { f_0: t_511, f_1: t_512, f_2: t_513 };
} else {
r_514 = x_449;
}
r_515 = r_514;
}
_ => {
__nm_trap();
}
}
}
x_516 = r_515;
t_517 = Tstd_Tuple2_fada4cb3 { f_0: x_516, f_1: x_55 };
r_543 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_517)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_518 = __f0.clone();
t_519 = v_518.f_0.clone();
t_520 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_521 = k_strata_types_ErrorKind_eq_2f326402_u(t_519, t_520);
if (t_521) != 0 {
t_522 = x_138.f_0.clone();
t_523 = t_522.f_0.clone();
t_524 = t_522.f_1.clone();
t_525 = t_522.f_2.clone();
t_526 = t_522.f_3.clone();
t_527 = t_522.f_4.clone();
t_528 = t_522.f_5.clone();
t_529 = t_522.f_6.clone();
t_530 = t_522.f_7.clone();
t_531 = t_522.f_8.clone();
t_532 = t_522.f_9.clone();
t_533 = t_522.f_10.clone();
t_534 = t_522.f_11.clone();
t_535 = Tstrata_kernel_segments_SegmentWrite { f_0: t_523, f_1: t_524, f_2: t_525, f_3: t_526, f_4: t_527, f_5: t_528, f_6: t_529, f_7: t_530, f_8: t_531, f_9: t_532, f_10: t_533, f_11: t_534 };
t_536 = x_138.f_1.clone();
t_537 = x_138.f_2.clone();
t_538 = v_518.f_2.clone();
t_539 = k_std_array_concat_a022c4f7_u(t_537, t_538);
t_540 = Tstrata_kernel_segments_Decided { f_0: t_535, f_1: t_536, f_2: t_539 };
t_541 = Tstd_Tuple2_fada4cb3 { f_0: t_540, f_1: x_55 };
r_542 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_541)) };
} else {
r_542 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_518)) };
}
r_543 = r_542;
}
_ => {
__nm_trap();
}
}
}
r_544 = r_543;
}
_ => {
__nm_trap();
}
}
}
r_546 = r_544;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_545 = __f0.clone();
r_546 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_545)) };
}
_ => {
__nm_trap();
}
}
}
r_547 = r_546;
}
r_559 = r_547;
} else {
t_548 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) };
t_549 = t_33.f_1.clone();
t_550 = t_549.f_0.clone();
t_551 = __nm_cat(&*(Arc::<str>::from("the membership of ")), &*(t_550));
t_552 = __nm_cat(&*(t_551), &*(Arc::<str>::from(" in segment ")));
t_553 = v_72.f_0.clone();
t_554 = t_553.f_0.clone();
t_555 = t_554.f_0.clone();
t_556 = __nm_cat(&*(t_552), &*(t_555));
t_557 = __nm_cat(&*(t_556), &*(Arc::<str>::from(" was not loaded")));
t_558 = k_strata_kernel_intent_DomainError_new_996df661_u(t_548, t_557);
r_559 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(t_558)) };
}
r_560 = r_559;
}
_ => {
__nm_trap();
}
}
}
r_561 = r_560;
}
r_563 = r_561;
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_562 = __f0.clone();
r_563 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_562)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_563;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
v_564 = __f0.clone();
t_565 = v_564.f_0.clone();
r_567 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_565)) };
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
v_566 = __f0.clone();
r_567 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_566)) };
}
_ => {
__nm_trap();
}
}
}
r_568 = r_567;
}
_ => {
__nm_trap();
}
}
}
return r_568;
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

pub fn k_strata_kernel_segments_decide_write_7e44a47d(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_0(mut cp_41: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = cp_41; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_1(mut cp_39: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_40: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = cp_39; let __c1 = cp_40; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_write_7e44a47d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_2(mut cp_36: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_37: Tstrata_types_State, mut cp_38: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_36; let __c1 = cp_37; let __c2 = cp_38; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_write_7e44a47d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_3(mut cp_32: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_33: Tstrata_types_State, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_35: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = cp_34; let __c3 = cp_35; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_write_7e44a47d_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_4(mut cp_5: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_6: Tstrata_types_State, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_8: Tstrata_kernel_segments_Rows, mut cp_9: Tstrata_kernel_segments_Occasion, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
let mut t_10: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
let mut v_11: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut t_12: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_13: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_25: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_26: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_29: Tstrata_kernel_segments_Decided = Tstrata_kernel_segments_Decided::__nm_zero();
let mut v_30: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_31: Tstrata_types_Result_3861bb73 = Tstrata_types_Result_3861bb73::__nm_zero();
t_10 = k_strata_kernel_segments_decide_targets_b0650388_u(cp_5, cp_6, cp_7, cp_8, cp_9);
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_3861bb73::C0(__f0) => {
v_11 = __f0.clone();
t_12 = v_11.f_0.clone();
t_13 = t_12.f_0.clone();
t_14 = t_12.f_1.clone();
t_15 = v_11.f_1.clone();
t_16 = k_strata_kernel_segments_stamp_cc652fbc_u(t_15, a0);
t_17 = t_12.f_3.clone();
t_18 = t_12.f_4.clone();
t_19 = t_12.f_5.clone();
t_20 = t_12.f_6.clone();
t_21 = t_12.f_7.clone();
t_22 = t_12.f_8.clone();
t_23 = t_12.f_9.clone();
t_24 = t_12.f_10.clone();
t_25 = t_12.f_11.clone();
t_26 = Tstrata_kernel_segments_SegmentWrite { f_0: t_13, f_1: t_14, f_2: t_16, f_3: t_17, f_4: t_18, f_5: t_19, f_6: t_20, f_7: t_21, f_8: t_22, f_9: t_23, f_10: t_24, f_11: t_25 };
t_27 = v_11.f_1.clone();
t_28 = v_11.f_2.clone();
t_29 = Tstrata_kernel_segments_Decided { f_0: t_26, f_1: t_27, f_2: t_28 };
r_31 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_29)) };
}
__nm_Tstrata_types_Result_3861bb73::C1(__f0) => {
v_30 = __f0.clone();
r_31 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_30)) };
}
_ => {
__nm_trap();
}
}
}
return r_31;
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

pub fn k_strata_kernel_segments_define_33ed1fd6(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> { k_strata_kernel_segments_define_33ed1fd6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_0(mut cp_399: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> {
return { let __c0 = cp_399; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Definition| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> { k_strata_kernel_segments_define_33ed1fd6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_1(mut cp_397: Tstrata_types_TenantState, mut cp_398: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> {
return { let __c0 = cp_397; let __c1 = a0; let __c2 = cp_398; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_af620026 { k_strata_kernel_segments_define_33ed1fd6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_195(mut cp_197: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_196: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_198: u8 = 0u8;
t_196 = a0.f_0.clone();
t_198 = k_strata_types_SegmentId_eq_70eafeff_u(t_196, cp_197);
return ((t_198) ^ (1u8));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_kernel_segments_Definition, mut cp_44: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut t_5: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_6: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_11: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut x_14: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_15: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_16: u8 = 0u8;
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut x_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_27: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_28: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_29: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_30: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_31: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_33: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_34: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_43: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_45: u8 = 0u8;
let mut t_46: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_49: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_52: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_53: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_54: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_55: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_56: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_57: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_58: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_59: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_60: u64 = 0u64;
let mut t_61: u64 = 0u64;
let mut t_63: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_64: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_65: u8 = 0u8;
let mut r_66: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_67: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_68: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut x_69: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_70: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_72: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_73: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_74: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_78: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: u8 = 0u8;
let mut t_82: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_83: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_84: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_85: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_86: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_87: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_89: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_90: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_91: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_92: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_93: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_94: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: u64 = 0u64;
let mut t_103: u64 = 0u64;
let mut t_105: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_106: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_108: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: u64 = 0u64;
let mut t_111: u64 = 0u64;
let mut v_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut r_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_117: Arc<str> = Arc::<str>::from("");
let mut r_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_120: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_121: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_122: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_123: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_124: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_125: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_126: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_127: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_128: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_130: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut t_131: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut v_132: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut t_133: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut x_134: u8 = 0u8;
let mut t_135: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_137: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_138: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_140: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut v_141: u32 = 0u32;
let mut t_142: u8 = 0u8;
let mut r_143: u32 = 0u32;
let mut x_144: u32 = 0u32;
let mut t_145: Big = Big::default();
let mut t_146: Big = Big::default();
let mut t_147: u8 = 0u8;
let mut t_148: u32 = 0u32;
let mut t_149: Big = Big::default();
let mut t_150: Big = Big::default();
let mut t_151: u8 = 0u8;
let mut t_152: u8 = 0u8;
let mut t_153: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_154: Big = Big::default();
let mut t_155: Arc<str> = Arc::<str>::from("");
let mut t_156: Arc<str> = Arc::<str>::from("");
let mut t_157: Big = Big::default();
let mut t_158: Arc<str> = Arc::<str>::from("");
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: u32 = 0u32;
let mut t_162: Big = Big::default();
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_167: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_168: Big = Big::default();
let mut t_169: Arc<str> = Arc::<str>::from("");
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: u32 = 0u32;
let mut t_173: Big = Big::default();
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_178: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_179: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_180: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_181: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_182: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_183: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_184: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_185: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_186: u32 = 0u32;
let mut t_187: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_188: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_189: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_190: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_191: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut r_192: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut r_193: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_194: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_199: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_200: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_201: Big = Big::default();
let mut t_202: Big = Big::default();
let mut t_203: Big = Big::default();
let mut t_204: Big = Big::default();
let mut t_205: u8 = 0u8;
let mut t_206: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_207: Big = Big::default();
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_211: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_212: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_213: Big = Big::default();
let mut t_214: Arc<str> = Arc::<str>::from("");
let mut t_215: Arc<str> = Arc::<str>::from("");
let mut t_216: Arc<str> = Arc::<str>::from("");
let mut t_217: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_218: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_219: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_220: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_221: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_222: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_223: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_224: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_225: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_226: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_227: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_228: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_230: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_231: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_232: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_233: u64 = 0u64;
let mut t_234: u64 = 0u64;
let mut t_236: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_244: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_245: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_246: Big = Big::default();
let mut t_247: Big = Big::default();
let mut t_248: Big = Big::default();
let mut t_249: Big = Big::default();
let mut t_250: u8 = 0u8;
let mut t_251: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_252: Arc<str> = Arc::<str>::from("");
let mut t_253: Arc<str> = Arc::<str>::from("");
let mut t_254: Arc<str> = Arc::<str>::from("");
let mut t_255: Arc<str> = Arc::<str>::from("");
let mut t_256: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_257: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_258: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_259: Big = Big::default();
let mut t_260: Arc<str> = Arc::<str>::from("");
let mut t_261: Arc<str> = Arc::<str>::from("");
let mut t_262: Arc<str> = Arc::<str>::from("");
let mut t_263: Arc<str> = Arc::<str>::from("");
let mut t_264: Arc<str> = Arc::<str>::from("");
let mut t_265: Arc<str> = Arc::<str>::from("");
let mut t_266: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_267: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_268: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_269: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_270: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_271: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut v_272: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_273: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_274: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_275: u8 = 0u8;
let mut t_276: u8 = 0u8;
let mut t_277: u8 = 0u8;
let mut t_282: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut t_283: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut x_284: Big = Big::default();
let mut t_285: Big = Big::default();
let mut t_286: Big = Big::default();
let mut t_287: Big = Big::default();
let mut t_288: u8 = 0u8;
let mut t_289: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_290: Arc<str> = Arc::<str>::from("");
let mut t_291: Arc<str> = Arc::<str>::from("");
let mut t_292: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_293: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_294: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_295: Big = Big::default();
let mut t_296: Arc<str> = Arc::<str>::from("");
let mut t_297: Arc<str> = Arc::<str>::from("");
let mut t_298: Arc<str> = Arc::<str>::from("");
let mut t_299: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_300: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_301: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_302: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_303: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_304: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_305: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_306: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_307: Tstd_Tuple2_62acca40 = Tstd_Tuple2_62acca40::__nm_zero();
let mut t_308: Tstd_Option_6699705b = Tstd_Option_6699705b::__nm_zero();
let mut t_309: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_310: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut x_311: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_312: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_313: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_314: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_315: u8 = 0u8;
let mut r_316: u8 = 0u8;
let mut x_317: u8 = 0u8;
let mut v_318: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_319: u64 = 0u64;
let mut r_320: u64 = 0u64;
let mut r_321: u64 = 0u64;
let mut x_322: u64 = 0u64;
let mut t_323: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut v_324: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_325: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_326: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_327: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_328: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_329: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut x_330: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_331: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_332: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_333: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_334: u8 = 0u8;
let mut t_335: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_336: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_337: u8 = 0u8;
let mut t_338: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_339: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_340: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_341: u64 = 0u64;
let mut v_342: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_343: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_344: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_345: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_346: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_347: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_348: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_349: u64 = 0u64;
let mut r_350: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_351: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_352: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_353: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_354: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_355: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_356: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_357: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_358: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_359: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_360: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_361: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_362: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_363: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_364: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_365: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_366: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_367: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_368: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_369: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut r_370: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_371: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_372: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_373: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut x_374: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_375: Tstrata_kernel_segments_Defined = Tstrata_kernel_segments_Defined::__nm_zero();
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
let mut v_390: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_391: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_392: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_393: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut v_394: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_395: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
let mut r_396: Tstrata_types_Result_af620026 = Tstrata_types_Result_af620026::__nm_zero();
t_5 = cp_3.f_0.clone();
t_6 = a0.f_0.clone();
t_7 = k_strata_types_TenantId_eq_dc38ce95_u(t_5, t_6);
t_8 = ((t_7) ^ (1u8));
if (t_8) != 0 {
t_9 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) };
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_9, Arc::<str>::from("the snapshot is of another tenant"));
r_396 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(t_10)) };
} else {
x_11 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_12 = a0.f_1.clone();
t_13 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
x_14 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3.clone(), t_12, t_13, x_11);
t_15 = x_14.f_0.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_16 = __f0.clone();
t_17 = cp_4.f_1.clone();
x_18 = k_std_str_trim_f3b21b62(t_17);
t_19 = __nm_bofu(((__nm_sblen(&*(x_18.clone()))) as u128));
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
t_22 = k_strata_kernel_segments_MAX_NAME_CHARS_5514e03b(0u8);
t_23 = k_std_str_char_len_96e96389(x_18.clone());
t_24 = __nm_blt(t_22, t_23);
t_25 = ((t_21) | (t_24));
if (t_25) != 0 {
t_26 = x_14.f_1.clone();
t_27 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:name"), Arc::<str>::from("a name has 1 to 120 characters"));
x_28 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_29 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a segment name has 1 to 120 characters"), x_28.clone());
t_30 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_29)) };
r_33 = Tstd_Tuple2_62acca40 { f_0: t_30, f_1: x_28 };
} else {
t_31 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_32 = x_14.f_1.clone();
r_33 = Tstd_Tuple2_62acca40 { f_0: t_31, f_1: t_32 };
}
t_34 = r_33.f_0.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_43 = { let __c0 = cp_4.f_0.clone(); let __c1 = x_18.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_35(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_45 = k_std_array_any_831478f2_u(t_43, cp_44.clone());
if (x_45) != 0 {
t_46 = r_33.f_1.clone();
t_47 = __nm_cat(&*(x_18.clone()), &*(Arc::<str>::from(" is taken")));
t_48 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:name"), t_47);
x_49 = { let mut __t = t_46; let __v = t_48; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_50 = __nm_cat(&*(Arc::<str>::from("another segment is named ")), &*(x_18.clone()));
t_51 = k_strata_kernel_segments_invalid_67836d3b_u(t_50, x_49.clone());
t_52 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_51)) };
r_55 = Tstd_Tuple2_62acca40 { f_0: t_52, f_1: x_49 };
} else {
t_53 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_54 = r_33.f_1.clone();
r_55 = Tstd_Tuple2_62acca40 { f_0: t_53, f_1: t_54 };
}
t_56 = r_55.f_0.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_57 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_58 = t_57;
t_60 = 0u64;
t_61 = (cp_44.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = cp_44[__nm_ix(t_60)].clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_63 = t_59.f_0.clone();
t_64 = cp_4.f_0.clone();
t_65 = k_strata_types_SegmentId_eq_70eafeff_u(t_63, t_64);
if (t_65) != 0 {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_59)) };
} else {
r_66 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_68 = r_66;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_67 = __f0.clone();
r_68 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
t_58 = r_68;
t_60 = (t_60).wrapping_add(1u64);
}
x_69 = t_58;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_70 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_71 = r_55.f_1.clone();
r_90 = Tstd_Tuple2_62acca40 { f_0: t_70, f_1: t_71 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_72.f_2.clone();
t_74 = cp_4.f_2.clone();
t_75 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_73, t_74);
t_76 = ((t_75) ^ (1u8));
t_77 = v_72.f_9.clone();
t_78 = cp_4.f_5.clone();
t_79 = k_strata_types_FieldId_eq_929a38f5_u(t_77, t_78);
t_80 = ((t_79) ^ (1u8));
t_81 = ((t_76) | (t_80));
if (t_81) != 0 {
t_82 = r_55.f_1.clone();
t_83 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:subject"), Arc::<str>::from("the subject type and principal field of a segment do not change"));
x_84 = { let mut __t = t_82; let __v = t_83; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_85 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("the subject type and principal field of a segment do not change; remove it and define another"), x_84.clone());
t_86 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_85)) };
r_89 = Tstd_Tuple2_62acca40 { f_0: t_86, f_1: x_84 };
} else {
t_87 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_88 = r_55.f_1.clone();
r_89 = Tstd_Tuple2_62acca40 { f_0: t_87, f_1: t_88 };
}
r_90 = r_89;
}
_ => {
__nm_trap();
}
}
}
t_91 = r_90.f_0.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_92 = cp_3.f_5.clone();
t_93 = cp_4.f_2.clone();
t_94 = cp_4.f_5.clone();
x_95 = k_strata_kernel_segments_principal_field_p_ce588556_u(t_92, t_93, t_94);
t_96 = Big::S(0i64);
t_97 = __nm_bofu((((x_95.len() as u64)) as u128));
t_98 = __nm_blt(t_96, t_97);
if (t_98) != 0 {
t_99 = r_90.f_1.clone();
t_100 = t_99;
t_102 = 0u64;
t_103 = (x_95.len() as u64);
'l_L_104: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_102) >= (t_103)) as u8)) != 0 {
break 'l_L_104;
} else {
}
t_101 = x_95[__nm_ix(t_102)].clone();
t_105 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:principal-field"), t_101);
{ let __v = t_105; __nm_push("strata.kernel.segments.define", &mut t_100, __v); }
t_102 = (t_102).wrapping_add(1u64);
}
x_106 = t_100;
t_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_108 = t_107;
t_110 = 0u64;
t_111 = (x_95.len() as u64);
'l_L_112: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = x_95[__nm_ix(t_110)].clone();
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_109)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_113 = __f0.clone();
t_114 = __nm_cat(&*(v_113), &*(Arc::<str>::from("; ")));
t_115 = __nm_cat(&*(t_114), &*(t_109));
r_116 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_115)) };
}
_ => {
__nm_trap();
}
}
}
t_108 = r_116;
t_110 = (t_110).wrapping_add(1u64);
}
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_118 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_117 = __f0.clone();
r_118 = v_117;
}
_ => {
__nm_trap();
}
}
}
t_119 = k_strata_kernel_segments_invalid_67836d3b_u(r_118, x_106.clone());
t_120 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_119)) };
r_123 = Tstd_Tuple2_62acca40 { f_0: t_120, f_1: x_106 };
} else {
t_121 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_122 = r_90.f_1.clone();
r_123 = Tstd_Tuple2_62acca40 { f_0: t_121, f_1: t_122 };
}
t_124 = r_123.f_0.clone();
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_125 = a0.f_1.clone();
t_126 = cp_4.f_2.clone();
t_127 = cp_4.f_5.clone();
t_128 = cp_4.f_3.clone();
t_129 = r_123.f_1.clone();
x_130 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_3.clone(), t_125, t_126, t_127, t_128, t_129);
t_131 = x_130.f_0.clone();
{ let __nm_s = t_131;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
v_132 = __f0.clone();
t_133 = v_132.f_0.clone();
x_134 = t_133.f_3.clone();
if (x_134) != 0 {
t_135 = cp_4.f_4.clone();
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_136 = x_130.f_1.clone();
t_137 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), Arc::<str>::from("no refresh interval"));
x_138 = { let mut __t = t_136; let __v = t_137; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_139 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a predicate that reads the time declares a refresh interval (SEG-017)"), x_138.clone());
t_140 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_139)) };
r_182 = Tstd_Tuple2_62acca40 { f_0: t_140, f_1: x_138 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_141 = __f0.clone();
t_142 = v_132.f_1.clone();
if (t_142) != 0 {
r_143 = k_strata_kernel_segments_MIN_REFRESH_SECON_3af568fc(0u8);
} else {
r_143 = k_strata_kernel_segments_MIN_FULL_REFRESH__a43febeb(0u8);
}
x_144 = r_143;
t_145 = __nm_bofu(((v_141) as u128));
t_146 = __nm_bofu(((x_144) as u128));
t_147 = __nm_blt(t_145, t_146);
t_148 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_149 = __nm_bofu(((t_148) as u128));
t_150 = __nm_bofu(((v_141) as u128));
t_151 = __nm_blt(t_149, t_150);
t_152 = ((t_147) | (t_151));
if (t_152) != 0 {
t_153 = x_130.f_1.clone();
t_154 = __nm_bofu(((v_141) as u128));
t_155 = __nm_bdec(t_154);
t_156 = __nm_cat(&*(t_155), &*(Arc::<str>::from(" s is outside ")));
t_157 = __nm_bofu(((x_144) as u128));
t_158 = __nm_bdec(t_157);
t_159 = __nm_cat(&*(t_156), &*(t_158));
t_160 = __nm_cat(&*(t_159), &*(Arc::<str>::from(" s to ")));
t_161 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_162 = __nm_bofu(((t_161) as u128));
t_163 = __nm_bdec(t_162);
t_164 = __nm_cat(&*(t_160), &*(t_163));
t_165 = __nm_cat(&*(t_164), &*(Arc::<str>::from(" s")));
t_166 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), t_165);
x_167 = { let mut __t = t_153; let __v = t_166; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_168 = __nm_bofu(((x_144) as u128));
t_169 = __nm_bdec(t_168);
t_170 = __nm_cat(&*(Arc::<str>::from("the refresh interval of this predicate is from ")), &*(t_169));
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" to ")));
t_172 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_173 = __nm_bofu(((t_172) as u128));
t_174 = __nm_bdec(t_173);
t_175 = __nm_cat(&*(t_171), &*(t_174));
t_176 = __nm_cat(&*(t_175), &*(Arc::<str>::from(" seconds (SEG-017, SEG-1546)")));
t_177 = k_strata_kernel_segments_invalid_67836d3b_u(t_176, x_167.clone());
t_178 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_177)) };
r_181 = Tstd_Tuple2_62acca40 { f_0: t_178, f_1: x_167 };
} else {
t_179 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_180 = x_130.f_1.clone();
r_181 = Tstd_Tuple2_62acca40 { f_0: t_179, f_1: t_180 };
}
r_182 = r_181;
}
_ => {
__nm_trap();
}
}
}
r_193 = r_182;
} else {
t_183 = cp_4.f_4.clone();
{ let __nm_s = t_183;
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
t_184 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_185 = x_130.f_1.clone();
r_192 = Tstd_Tuple2_62acca40 { f_0: t_184, f_1: t_185 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
v_186 = __f0.clone();
t_187 = x_130.f_1.clone();
t_188 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:refresh"), Arc::<str>::from("the predicate does not read the time"));
x_189 = { let mut __t = t_187; let __v = t_188; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_190 = k_strata_kernel_segments_invalid_67836d3b_u(Arc::<str>::from("a predicate that does not read the time has no refresh interval (SEG-020)"), x_189.clone());
t_191 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_190)) };
r_192 = Tstd_Tuple2_62acca40 { f_0: t_191, f_1: x_189 };
}
_ => {
__nm_trap();
}
}
}
r_193 = r_192;
}
t_194 = r_193.f_0.clone();
{ let __nm_s = t_194;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_199 = { let __c0 = cp_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_195(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_200 = k_std_array_filter_2844d08f_u(t_199, cp_44);
t_201 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_202 = __nm_bofu((((x_200.len() as u64)) as u128));
t_203 = Big::S(1i64);
t_204 = __nm_badd(t_202, t_203);
t_205 = __nm_blt(t_201, t_204);
if (t_205) != 0 {
t_206 = r_193.f_1.clone();
t_207 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_208 = __nm_bdec(t_207);
t_209 = __nm_cat(&*(t_208), &*(Arc::<str>::from(" already")));
t_210 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:segments"), t_209);
x_211 = { let mut __t = t_206; let __v = t_210; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_212 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_213 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_214 = __nm_bdec(t_213);
t_215 = __nm_cat(&*(Arc::<str>::from("a tenant holds at most ")), &*(t_214));
t_216 = __nm_cat(&*(t_215), &*(Arc::<str>::from(" segments (SEG-029)")));
t_217 = k_strata_kernel_intent_DomainError_new_996df661_u(t_212, t_216);
t_218 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_217, x_211.clone());
t_219 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_218)) };
r_222 = Tstd_Tuple2_62acca40 { f_0: t_219, f_1: x_211 };
} else {
t_220 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_221 = r_193.f_1.clone();
r_222 = Tstd_Tuple2_62acca40 { f_0: t_220, f_1: t_221 };
}
t_223 = r_222.f_0.clone();
{ let __nm_s = t_223;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_224 = v_132.f_0.clone();
t_225 = cp_4.f_2.clone();
t_226 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_224, t_225);
t_227 = k_std_set_elements_f0e6db89(t_226);
t_228 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_229 = r_222.f_1.clone();
t_230 = Tstd_Tuple2_62acca40 { f_0: t_228, f_1: t_229 };
t_231 = t_230;
t_233 = 0u64;
t_234 = (t_227.len() as u64);
'l_L_235: loop {
__nm_tick("strata.kernel.segments.define");
if ((((t_233) >= (t_234)) as u8)) != 0 {
break 'l_L_235;
} else {
}
t_232 = t_227[__nm_ix(t_233)].clone();
t_236 = t_231.f_0.clone();
{ let __nm_s = t_236;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_244 = { let __c0 = cp_3.f_5.clone(); let __c1 = t_232.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_237(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_245 = k_std_array_filter_2844d08f_u(t_244, x_200.clone());
x_246 = __nm_bofu((((t_245.len() as u64)) as u128));
t_247 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_248 = Big::S(1i64);
t_249 = __nm_badd(x_246.clone(), t_248);
t_250 = __nm_blt(t_247, t_249);
if (t_250) != 0 {
t_251 = t_231.f_1.clone();
t_252 = __nm_bdec(x_246);
t_253 = __nm_cat(&*(t_252), &*(Arc::<str>::from(" segments read ")));
t_254 = t_232.f_0.clone();
t_255 = __nm_cat(&*(t_253), &*(t_254));
t_256 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:segments-per-object"), t_255);
x_257 = { let mut __t = t_251; let __v = t_256; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_258 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_259 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_260 = __nm_bdec(t_259);
t_261 = __nm_cat(&*(Arc::<str>::from("at most ")), &*(t_260));
t_262 = __nm_cat(&*(t_261), &*(Arc::<str>::from(" segments read ")));
t_263 = t_232.f_0.clone();
t_264 = __nm_cat(&*(t_262), &*(t_263));
t_265 = __nm_cat(&*(t_264), &*(Arc::<str>::from(" (SEG-029)")));
t_266 = k_strata_kernel_intent_DomainError_new_996df661_u(t_258, t_265);
t_267 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_266, x_257.clone());
t_268 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_267)) };
r_271 = Tstd_Tuple2_62acca40 { f_0: t_268, f_1: x_257 };
} else {
t_269 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_270 = t_231.f_1.clone();
r_271 = Tstd_Tuple2_62acca40 { f_0: t_269, f_1: t_270 };
}
r_273 = r_271;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_272 = __f0.clone();
r_273 = t_231;
}
_ => {
__nm_trap();
}
}
}
t_231 = r_273;
t_233 = (t_233).wrapping_add(1u64);
}
t_274 = t_231.f_0.clone();
{ let __nm_s = t_274;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_275 = v_132.f_1.clone();
t_276 = ((t_275) ^ (1u8));
t_277 = ((x_134) & (t_276));
if (t_277) != 0 {
t_282 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_278(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_283 = k_std_array_filter_2844d08f_u(t_282, x_200);
x_284 = __nm_bofu((((t_283.len() as u64)) as u128));
t_285 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_286 = Big::S(1i64);
t_287 = __nm_badd(x_284.clone(), t_286);
t_288 = __nm_blt(t_285, t_287);
if (t_288) != 0 {
t_289 = t_231.f_1.clone();
t_290 = __nm_bdec(x_284);
t_291 = __nm_cat(&*(t_290), &*(Arc::<str>::from(" segments refresh in full")));
t_292 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("limit:full-refresh"), t_291);
x_293 = { let mut __t = t_289; let __v = t_292; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_294 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_295 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_296 = __nm_bdec(t_295);
t_297 = __nm_cat(&*(Arc::<str>::from("a tenant holds at most ")), &*(t_296));
t_298 = __nm_cat(&*(t_297), &*(Arc::<str>::from(" time-dependent segments that are not indexable (SEG-1547)")));
t_299 = k_strata_kernel_intent_DomainError_new_996df661_u(t_294, t_298);
t_300 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_299, x_293.clone());
t_301 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_300)) };
r_304 = Tstd_Tuple2_62acca40 { f_0: t_301, f_1: x_293 };
} else {
t_302 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_303 = t_231.f_1.clone();
r_304 = Tstd_Tuple2_62acca40 { f_0: t_302, f_1: t_303 };
}
r_307 = r_304;
} else {
t_305 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) };
t_306 = t_231.f_1.clone();
r_307 = Tstd_Tuple2_62acca40 { f_0: t_305, f_1: t_306 };
}
t_308 = r_307.f_0.clone();
{ let __nm_s = t_308;
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
t_309 = r_307.f_1.clone();
t_310 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("segment:bounds"), Arc::<str>::from("within the tenant's bounds"));
x_311 = { let mut __t = t_309; let __v = t_310; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_316 = 1u8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_312 = __f0.clone();
t_313 = v_312.f_3.clone();
t_314 = cp_4.f_3.clone();
t_315 = k_strata_types_Expr_eq_d8adcf0d_u(t_313, t_314);
r_316 = ((t_315) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_317 = r_316;
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_321 = 1u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_318 = __f0.clone();
if (x_317) != 0 {
t_319 = v_318.f_4.clone();
r_320 = (t_319).wrapping_add(1u64);
} else {
r_320 = v_318.f_4.clone();
}
r_321 = r_320;
}
_ => {
__nm_trap();
}
}
}
x_322 = r_321;
t_323 = a0.f_1.clone();
{ let __nm_s = t_323;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_325 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_324 = __f0.clone();
r_325 = v_324.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_329 = r_325;
}
__nm_Tstrata_types_Principal::C1 => {
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_327 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_326 = __f0.clone();
r_327 = v_326.f_8.clone();
}
_ => {
__nm_trap();
}
}
}
r_329 = r_327;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_328 = __f0.clone();
r_329 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_328)) };
}
_ => {
__nm_trap();
}
}
}
x_330 = r_329;
t_331 = cp_4.f_0.clone();
t_332 = cp_4.f_2.clone();
t_333 = cp_4.f_3.clone();
t_334 = v_132.f_1.clone();
t_335 = cp_4.f_4.clone();
t_336 = cp_4.f_5.clone();
t_337 = cp_4.f_6.clone();
t_338 = cp_3.f_5.clone();
t_339 = t_338.f_0.clone();
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_341 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_340 = __f0.clone();
r_341 = v_340.f_12.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_69.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_343 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_342 = __f0.clone();
r_343 = v_342.f_13.clone();
}
_ => {
__nm_trap();
}
}
}
x_344 = Tstrata_kernel_segments_Segment { f_0: t_331, f_1: x_18, f_2: t_332, f_3: t_333, f_4: x_322, f_5: x_134, f_6: t_334, f_7: t_335, f_8: x_330, f_9: t_336, f_10: t_337, f_11: t_339, f_12: r_341, f_13: r_343 };
t_345 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_346 = k_std_map_empty_07528fba();
t_347 = cp_4.f_0.clone();
{ let __nm_s = x_69;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_350 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_348 = __f0.clone();
t_349 = v_348.f_4.clone();
r_350 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_349)) };
}
_ => {
__nm_trap();
}
}
}
t_351 = k_std_map_insert_7ddb8aa8_u(t_345, t_346, t_347, r_350);
t_352 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_353 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_354 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_355 = { let mut __t = t_354; let __v = x_344.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_356 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_357 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_358 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
if (x_317) != 0 {
t_359 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_360 = cp_4.f_0.clone();
r_361 = { let mut __t = t_359; let __v = t_360; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_361 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}
if (x_317) != 0 {
t_362 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_363 = cp_4.f_0.clone();
t_364 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_365 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_366 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) };
t_367 = a0.f_3.clone();
t_368 = Tstrata_kernel_segments_Batch { f_0: t_363, f_1: t_364, f_2: x_322, f_3: t_365, f_4: t_366, f_5: 0u64, f_6: t_367 };
t_369 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_368)) };
r_370 = { let mut __t = t_362; let __v = t_369; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_370 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}
t_371 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_372 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_373 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
x_374 = Tstrata_kernel_segments_SegmentWrite { f_0: t_351, f_1: t_352, f_2: t_353, f_3: t_355, f_4: t_356, f_5: t_357, f_6: t_358, f_7: r_361, f_8: r_370, f_9: t_371, f_10: t_372, f_11: t_373 };
t_375 = Tstrata_kernel_segments_Defined { f_0: x_344, f_1: x_374, f_2: x_317, f_3: x_311 };
r_377 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C0(t_375)) };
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
__nm_Tstd_Option_6699705b::C1(__f0) => {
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
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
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
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_388 = __f0.clone();
r_389 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_388)) };
}
_ => {
__nm_trap();
}
}
}
r_391 = r_389;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_390 = __f0.clone();
r_391 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_390)) };
}
_ => {
__nm_trap();
}
}
}
r_393 = r_391;
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
v_392 = __f0.clone();
r_393 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_392)) };
}
_ => {
__nm_trap();
}
}
}
r_395 = r_393;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_394 = __f0.clone();
r_395 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_394)) };
}
_ => {
__nm_trap();
}
}
}
r_396 = r_395;
}
return r_396;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_237(mut cp_239: Tstrata_types_TenantSchema, mut cp_243: Tstrata_types_ObjectTypeId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_238: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_240: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_241: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_242: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
t_238 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_240 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_239, a0.clone());
t_241 = a0.f_2.clone();
t_242 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_240, t_241);
return k_std_set_has_8a7a6b7d_u(t_238, t_242, cp_243);
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_278(mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_279: u8 = 0u8;
let mut t_280: u8 = 0u8;
let mut t_281: u8 = 0u8;
t_279 = a0.f_5.clone();
t_280 = a0.f_6.clone();
t_281 = ((t_280) ^ (1u8));
return ((t_279) & (t_281));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_35(mut cp_37: Tstrata_types_SegmentId, mut cp_41: Arc<str>, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_42: u8 = 0u8;
t_36 = a0.f_0.clone();
t_38 = k_strata_types_SegmentId_eq_70eafeff_u(t_36, cp_37);
t_39 = ((t_38) ^ (1u8));
t_40 = a0.f_1.clone();
t_42 = k_std_eq_str_3d2bf7a2_u(t_40, cp_41);
return ((t_39) & (t_42));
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

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_2: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_27: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut x_28: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_31: u8 = 0u8;
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut x_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut x_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: u8 = 0u8;
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut r_45: Big = Big::default();
let mut x_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: u8 = 0u8;
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut r_51: Big = Big::default();
let mut x_52: Big = Big::default();
let mut t_53: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_54: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Big = Big::default();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: u64 = 0u64;
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Big = Big::default();
let mut t_63: Big = Big::default();
let mut t_64: Big = Big::default();
let mut t_65: u64 = 0u64;
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: u64 = 0u64;
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Big = Big::default();
let mut t_77: Big = Big::default();
let mut t_78: Big = Big::default();
let mut t_79: u64 = 0u64;
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut t_86: u64 = 0u64;
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut x_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_2 = Arc::new(Vec::<Big>::new());
t_3 = Big::S(0i64);
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
x_5 = k_std_unicode_encode_7dd1ca56(t_4);
t_6 = __nm_cat(&*(Arc::<str>::from("strata-segment")), &*(x_5.clone()));
t_7 = cp_1.f_0.clone();
t_8 = __nm_cat(&*(t_6), &*(t_7));
t_9 = __nm_cat(&*(t_8), &*(x_5));
t_10 = a0.f_0.clone();
t_11 = __nm_cat(&*(t_9), &*(t_10));
t_12 = k_std_str_bytes_33c0a508(t_11);
x_13 = k_std_crypto_sha256_49443120(t_12);
t_14 = Big::S(16i64);
t_27 = { let __c0 = x_13; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_28 = k_std_array_tabulate_bd59c5d5_u(t_14, t_27);
t_29 = Arc::new(Vec::<Big>::new());
t_30 = t_29;
t_32 = 0u64;
t_33 = (x_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = x_28[__nm_ix(t_32)].clone();
t_35 = Big::S(4i64);
if (((__nm_blt(t_35.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_35.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("u8 out of range")));
} else {
}
t_36 = ((__nm_btos(t_35)) as u8);
if ((((t_36) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("shift amount out of range")));
} else {
}
t_37 = (t_31).wrapping_shr((t_36) as u32);
x_38 = __nm_bofu(((t_37) as u128));
t_39 = ((t_31) & (15u8));
x_40 = __nm_bofu(((t_39) as u128));
t_41 = Big::S(10i64);
t_42 = __nm_blt(x_38.clone(), t_41);
if (t_42) != 0 {
t_43 = Big::S(48i64);
r_45 = __nm_badd(x_38, t_43);
} else {
t_44 = Big::S(87i64);
r_45 = __nm_badd(x_38, t_44);
}
x_46 = r_45;
t_47 = Big::S(10i64);
t_48 = __nm_blt(x_40.clone(), t_47);
if (t_48) != 0 {
t_49 = Big::S(48i64);
r_51 = __nm_badd(x_40, t_49);
} else {
t_50 = Big::S(87i64);
r_51 = __nm_badd(x_40, t_50);
}
x_52 = r_51;
t_53 = { let mut __t = t_30; let __v = x_46; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_30 = { let mut __t = t_53; let __v = x_52; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_32 = (t_32).wrapping_add(1u64);
}
x_54 = t_30;
x_55 = k_std_unicode_encode_7dd1ca56(x_54);
t_56 = Big::S(0i64);
t_57 = Big::S(8i64);
t_58 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_56.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_59 = (((__nm_btos(t_56.clone())) as u64)).wrapping_add(((__nm_btos(t_57.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_56.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_59)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_60 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_56)) as u64), ((__nm_btos(t_57)) as u64));
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from("-")));
t_62 = Big::S(8i64);
t_63 = Big::S(4i64);
t_64 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_62.clone(), Big::S(0i64))) | (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), t_62.clone())) | (__nm_blt(__nm_bsub(t_64.clone(), t_62.clone()), t_63.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_65 = (((__nm_btos(t_62.clone())) as u64)).wrapping_add(((__nm_btos(t_63.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_62.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_65)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_66 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_62)) as u64), ((__nm_btos(t_63)) as u64));
t_67 = __nm_cat(&*(t_61), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from("-")));
t_69 = Big::S(12i64);
t_70 = Big::S(4i64);
t_71 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), t_69.clone())) | (__nm_blt(__nm_bsub(t_71.clone(), t_69.clone()), t_70.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_72 = (((__nm_btos(t_69.clone())) as u64)).wrapping_add(((__nm_btos(t_70.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_69.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_72)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_73 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_69)) as u64), ((__nm_btos(t_70)) as u64));
t_74 = __nm_cat(&*(t_68), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from("-")));
t_76 = Big::S(16i64);
t_77 = Big::S(4i64);
t_78 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), t_76.clone())) | (__nm_blt(__nm_bsub(t_78.clone(), t_76.clone()), t_77.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_79 = (((__nm_btos(t_76.clone())) as u64)).wrapping_add(((__nm_btos(t_77.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_76.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_79)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_80 = __nm_sslice(&*(x_55.clone()), ((__nm_btos(t_76)) as u64), ((__nm_btos(t_77)) as u64));
t_81 = __nm_cat(&*(t_75), &*(t_80));
t_82 = __nm_cat(&*(t_81), &*(Arc::<str>::from("-")));
t_83 = Big::S(20i64);
t_84 = Big::S(12i64);
t_85 = __nm_bofu(((__nm_sblen(&*(x_55.clone()))) as u128));
if (((__nm_blt(t_83.clone(), Big::S(0i64))) | (((__nm_blt(t_84.clone(), Big::S(0i64))) | (((__nm_blt(t_85.clone(), t_83.clone())) | (__nm_blt(__nm_bsub(t_85.clone(), t_83.clone()), t_84.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_86 = (((__nm_btos(t_83.clone())) as u64)).wrapping_add(((__nm_btos(t_84.clone())) as u64));
if ((((((__nm_sbound(&*(x_55.clone()), ((__nm_btos(t_83.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_55.clone()), t_86)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_87 = __nm_sslice(&*(x_55), ((__nm_btos(t_83)) as u64), ((__nm_btos(t_84)) as u64));
x_88 = __nm_cat(&*(t_82), &*(t_87));
t_89 = Tstrata_types_Uuid { f_0: x_88 };
return Tstrata_types_SegmentId { f_0: t_89 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_15(mut cp_16: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_17: Big = Big::default();
let mut x_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_17 = __nm_bofu((((cp_16.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_17, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_18 = cp_16[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_19 = Big::S(6i64);
t_20 = __nm_beq(a0.clone(), t_19);
if (t_20) != 0 {
t_21 = ((x_18) & (15u8));
r_26 = ((t_21) | (128u8));
} else {
t_22 = Big::S(8i64);
t_23 = __nm_beq(a0, t_22);
if (t_23) != 0 {
t_24 = ((x_18) & (63u8));
r_25 = ((t_24) | (128u8));
} else {
r_25 = x_18;
}
r_26 = r_25;
}
return r_26;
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

pub fn k_strata_kernel_segments_erase_1b633f24(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> { k_strata_kernel_segments_erase_1b633f24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_0(mut cp_73: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> {
return { let __c0 = cp_73; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> { k_strata_kernel_segments_erase_1b633f24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_1(mut cp_71: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_72: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> {
return { let __c0 = a0; let __c1 = cp_71; let __c2 = cp_72; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> { k_strata_kernel_segments_erase_1b633f24_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_11(mut cp_13: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> u8 {
let mut t_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_12 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_12, cp_13);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_17(mut cp_19: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange {
let mut t_18: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_21: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
t_18 = a0.f_0.clone();
t_20 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(a0)) };
t_21 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) };
return Tstrata_kernel_segments_MembershipChange { f_0: t_18, f_1: cp_19, f_2: t_20, f_3: t_21 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_2(mut cp_68: Tstrata_types_PrincipalId, mut cp_69: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_70: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> {
return { let __c0 = cp_68; let __c1 = cp_69; let __c2 = cp_70; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstd_Tuple2_13c9c744 { k_strata_kernel_segments_erase_1b633f24_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_28(mut cp_29: Tstrata_kernel_segments_Occasion, mut cp_31: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent {
let mut t_30: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_32: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_33: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: Big = Big::default();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
t_30 = a0.f_0.clone();
t_32 = Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) };
t_33 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C3) };
t_34 = a0.f_2.clone();
t_35 = cp_29.f_2.clone();
t_36 = cp_29.f_1.clone();
t_37 = Big::S(1i64);
if (((__nm_blt(t_37.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_37.clone())))) != 0 {
__nm_fail("strata.kernel.segments.erase", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_38 = ((__nm_btos(t_37)) as u64);
t_39 = (t_36).wrapping_add(t_38);
return Tstrata_types_SegmentMembershipEvent { f_0: t_30, f_1: cp_31, f_2: t_32, f_3: t_33, f_4: t_34, f_5: t_35, f_6: t_39 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_3(mut cp_7: Tstrata_types_PrincipalId, mut cp_9: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_15: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_40: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
let mut t_8: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut x_10: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_14: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>);
let mut x_16: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_22: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>);
let mut t_23: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut x_27: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_41: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>);
let mut t_42: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut x_46: Arc<Vec<Tstrata_types_SegmentMembershipEvent>> = Arc::new(Vec::new());
let mut t_50: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange> = (Arc::new(|_p0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>);
let mut t_51: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_52: u64 = 0u64;
let mut t_53: u64 = 0u64;
let mut x_55: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_56: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_57: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_58: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_59: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_60: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_62: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_64: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_65: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_66: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_67: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
t_8 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
x_10 = k_std_array_filter_3cda37ee_u(t_8, cp_9);
t_14 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>) };
x_16 = k_std_array_filter_d2b0d7f3_u(t_14, cp_15);
t_22 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { k_strata_kernel_segments_erase_1b633f24_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>) };
t_23 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_24 = 0u64;
t_25 = (x_10.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
{ let __v = (&*(t_22.clone()))(x_10[__nm_ix(t_24)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_23, __v); }
t_24 = (t_24).wrapping_add(1u64);
}
x_27 = t_23;
t_41 = { let __c0 = a0; let __c1 = cp_40; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { k_strata_kernel_segments_erase_1b633f24_l_28(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>) };
t_42 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_43 = 0u64;
t_44 = (x_10.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(x_10[__nm_ix(t_43)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
x_46 = t_42;
t_50 = { let __c0 = cp_7.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { k_strata_kernel_segments_erase_1b633f24_l_47(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>) };
t_51 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_52 = 0u64;
t_53 = (x_16.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
{ let __v = (&*(t_50.clone()))(x_16[__nm_ix(t_52)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_51, __v); }
t_52 = (t_52).wrapping_add(1u64);
}
x_55 = t_51;
t_56 = k_std_map_empty_07528fba();
t_57 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_58 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_59 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_60 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_61 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_62 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_63 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_64 = { let mut __t = t_63; let __v = cp_7; __nm_push("strata.kernel.segments.erase", &mut __t, __v); __t };
t_65 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_66 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_67 = Tstrata_kernel_segments_SegmentWrite { f_0: t_56, f_1: t_57, f_2: t_58, f_3: t_59, f_4: t_60, f_5: x_27, f_6: x_55, f_7: t_61, f_8: t_62, f_9: t_64, f_10: t_65, f_11: t_66 };
return Tstd_Tuple2_13c9c744 { f_0: t_67, f_1: x_46 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_4(mut cp_6: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_5 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_5, cp_6);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_47(mut cp_49: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange {
let mut t_48: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_48 = a0.f_0.clone();
return Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(t_48, cp_49)) };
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

pub fn k_strata_kernel_segments_from_decl_aa20516d(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> { k_strata_kernel_segments_from_decl_aa20516d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_0(mut cp_31: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> {
return { let __c0 = cp_31; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentDecl| -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> { k_strata_kernel_segments_from_decl_aa20516d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_1(mut cp_29: Tstrata_types_TenantId, mut cp_30: Tstrata_types_SegmentKey, mut a0: Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> {
return { let __c0 = a0; let __c1 = cp_29; let __c2 = cp_30; (Arc::new(move |_a0: Tstd_Option_e67dac91| -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> { k_strata_kernel_segments_from_decl_aa20516d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_2(mut cp_26: Tstrata_types_SegmentDecl, mut cp_27: Tstrata_types_TenantId, mut cp_28: Tstrata_types_SegmentKey, mut a0: Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> {
return { let __c0 = cp_26; let __c1 = a0; let __c2 = cp_27; let __c3 = cp_28; (Arc::new(move |_a0: u8| -> Tstrata_types_Result_c4b92de2 { k_strata_kernel_segments_from_decl_aa20516d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_3(mut cp_4: Tstrata_types_SegmentDecl, mut cp_9: Tstd_Option_e67dac91, mut cp_14: Tstrata_types_TenantId, mut cp_15: Tstrata_types_SegmentKey, mut a0: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_5: Tstrata_types_Expression = Tstrata_types_Expression::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_8: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_11: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut x_12: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_13: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_20: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut v_21: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut r_23: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_24: Arc<str> = Arc::<str>::from("");
let mut r_25: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
t_5 = cp_4.f_2.clone();
t_6 = t_5.f_0.clone();
t_7 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = cp_9;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_11 = k_strata_kernel_model_FieldId_new_e8fb91f0(Arc::<str>::from("principal"));
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0.clone();
r_11 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_10)) };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
{ let __nm_s = x_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_13 = __f0.clone();
t_16 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_14, cp_15);
t_17 = cp_4.f_0.clone();
t_18 = cp_4.f_1.clone();
t_19 = cp_4.f_3.clone();
t_20 = Tstrata_kernel_segments_Definition { f_0: t_16, f_1: t_17, f_2: t_18, f_3: v_8, f_4: t_19, f_5: v_13, f_6: a0 };
r_23 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_20)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_21 = __f0.clone();
t_22 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_21);
r_23 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_22)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_23;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_24 = __f0.clone();
r_25 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
return r_25;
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

pub fn k_strata_kernel_segments_members_page_2520b934(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> { k_strata_kernel_segments_members_page_2520b934_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_0(mut cp_80: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> {
return { let __c0 = cp_80; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> { k_strata_kernel_segments_members_page_2520b934_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_1(mut cp_78: Tstrata_types_State, mut cp_79: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> {
return { let __c0 = cp_78; let __c1 = a0; let __c2 = cp_79; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> { k_strata_kernel_segments_members_page_2520b934_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_2(mut cp_75: Tstrata_types_State, mut cp_76: Tstrata_kernel_segments_Segment, mut cp_77: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> {
return { let __c0 = cp_75; let __c1 = cp_76; let __c2 = cp_77; let __c3 = a0; (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> { k_strata_kernel_segments_members_page_2520b934_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_3(mut cp_71: Tstrata_types_State, mut cp_72: Tstrata_kernel_segments_Segment, mut cp_73: Tstrata_types_Principal, mut cp_74: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> {
return { let __c0 = cp_71; let __c1 = cp_72; let __c2 = cp_73; let __c3 = a0; let __c4 = cp_74; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_693af206 { k_strata_kernel_segments_members_page_2520b934_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_kernel_segments_Segment, mut cp_11: Tstrata_types_Principal, mut cp_14: Big, mut cp_19: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
let mut t_7: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_12: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_13: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_18: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_20: Big = Big::default();
let mut x_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut x_24: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_27: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut t_28: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut v_32: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_34: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_35: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_36: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_37: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_41: u8 = 0u8;
let mut t_42: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_43: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: Tstrata_types_SegmentMember = Tstrata_types_SegmentMember::__nm_zero();
let mut t_46: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut r_47: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_48: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_49: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut r_50: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_53: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_54: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut x_55: Tstrata_types_Result_26c40adc = Tstrata_types_Result_26c40adc::__nm_zero();
let mut v_56: Arc<Vec<Tstrata_types_SegmentMember>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: u8 = 0u8;
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_63: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_64: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_65: Tstd_Tuple2_99b49fcc = Tstd_Tuple2_99b49fcc::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut v_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_69: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
let mut r_70: Tstrata_types_Result_693af206 = Tstrata_types_Result_693af206::__nm_zero();
t_7 = cp_5.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, Arc::<str>::from("no such tenant"));
r_70 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0.clone();
t_12 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_10.clone(), cp_11.clone(), cp_6.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_13 = __f0.clone();
t_15 = Big::S(1i64);
x_16 = k_std_int_max_e3d80f03_u(cp_14, t_15);
t_17 = cp_5.f_2.clone();
x_18 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: t_17 };
t_20 = __nm_bofu((((cp_19.len() as u64)) as u128));
x_21 = k_std_int_min_dc475d91_u(x_16.clone(), t_20);
t_22 = Big::S(0i64);
t_23 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(t_22.clone(), Big::S(0i64))) | (((__nm_blt(x_21.clone(), Big::S(0i64))) | (((__nm_blt(t_23.clone(), t_22.clone())) | (__nm_blt(__nm_bsub(t_23.clone(), t_22.clone()), x_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_24 = __nm_arr_slice("strata.kernel.segments.members_page", cp_19.clone(), ((__nm_btos(t_22)) as u64), ((__nm_btos(x_21)) as u64));
t_25 = Arc::new(Vec::<Tstrata_types_SegmentMember>::new());
t_26 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_25)) };
t_27 = t_26;
t_29 = 0u64;
t_30 = (x_24.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.segments.members_page");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = x_24[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_32 = __f0.clone();
t_33 = cp_6.f_0.clone();
t_34 = t_28.f_1.clone();
t_35 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_36 = Tstrata_kernel_segments_Target { f_0: t_33, f_1: t_34, f_2: t_35 };
t_37 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_6.clone(), x_18.clone(), x_36);
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_38 = __f0.clone();
{ let __nm_s = v_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_50 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_32)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = k_strata_kernel_segments_member_visible_1e130fae_u(x_18.clone(), cp_11.clone(), cp_6.clone(), v_39, a0.clone());
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_41 = __f0.clone();
if (v_41) != 0 {
t_42 = t_28.f_1.clone();
t_43 = t_28.f_3.clone();
t_44 = t_28.f_2.clone();
t_45 = Tstrata_types_SegmentMember { f_0: t_42, f_1: t_43, f_2: t_44 };
t_46 = { let mut __t = v_32; let __v = t_45; __nm_push("strata.kernel.segments.members_page", &mut __t, __v); __t };
r_47 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_46)) };
} else {
r_47 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_32)) };
}
r_49 = r_47;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_48 = __f0.clone();
r_49 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_48)) };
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
r_52 = r_50;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_51 = __f0.clone();
r_52 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_53 = __f0.clone();
r_54 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_54;
t_29 = (t_29).wrapping_add(1u64);
}
x_55 = t_27;
{ let __nm_s = x_55;
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
v_56 = __f0.clone();
t_57 = __nm_bofu((((cp_19.len() as u64)) as u128));
t_58 = __nm_blt(x_16.clone(), t_57);
if (t_58) != 0 {
t_59 = Big::S(1i64);
t_60 = __nm_bsub(x_16, t_59);
t_61 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(t_60.clone(), Big::S(0i64))) | (__nm_ble(t_61, t_60.clone())))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_62 = cp_19[__nm_ix(((__nm_btos(t_60)) as u64))].clone();
t_63 = t_62.f_1.clone();
r_64 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_63)) };
} else {
r_64 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}
t_65 = Tstd_Tuple2_99b49fcc { f_0: v_56, f_1: r_64 };
r_67 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C0(t_65)) };
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
v_66 = __f0.clone();
r_67 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_68 = __f0.clone();
r_69 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_68)) };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_69;
}
_ => {
__nm_trap();
}
}
}
return r_70;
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

pub fn k_strata_kernel_segments_my_segments_b2816875(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> { k_strata_kernel_segments_my_segments_b2816875_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_0(mut cp_43: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> {
return { let __c0 = a0; let __c1 = cp_43; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Tstrata_types_Result_62aa3ec1 { k_strata_kernel_segments_my_segments_b2816875_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_1(mut cp_2: Tstrata_types_Principal, mut cp_29: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
let mut t_3: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut t_19: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_28: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Segment| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>);
let mut x_30: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u8 = 0u8;
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut x_36: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_37: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_40: Tstrata_types_SegmentSummary = Tstrata_types_SegmentSummary::__nm_zero();
let mut r_41: Arc<Vec<Tstrata_types_SegmentSummary>> = Arc::new(Vec::new());
let mut r_42: Tstrata_types_Result_62aa3ec1 = Tstrata_types_Result_62aa3ec1::__nm_zero();
{ let __nm_s = cp_2;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
t_3 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_4 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(" is held by signed-in persons")));
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_5);
r_42 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_6)) };
}
__nm_Tstrata_types_Principal::C1 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_8 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_9 = __nm_cat(&*(t_8), &*(Arc::<str>::from(" is held by signed-in persons")));
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, t_9);
r_42 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_10)) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_11 = __f0.clone();
t_15 = { let __c0 = v_11; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_16 = k_std_array_filter_3cda37ee_u(t_15, a0);
t_17 = Arc::new(Vec::<Tstrata_types_SegmentSummary>::new());
t_18 = t_17;
t_20 = 0u64;
t_21 = (t_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.segments.my_segments");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = t_16[__nm_ix(t_20)].clone();
t_28 = { let __c0 = t_19.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_30 = k_std_array_filter_2844d08f_u(t_28, cp_29.clone());
t_31 = Big::S(0i64);
t_32 = __nm_bofu((((x_30.len() as u64)) as u128));
t_33 = __nm_blt(t_31, t_32);
if (t_33) != 0 {
t_34 = Big::S(0i64);
t_35 = __nm_bofu((((x_30.len() as u64)) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_34.clone())))) != 0 {
__nm_fail("strata.kernel.segments.my_segments", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_36 = x_30[__nm_ix(((__nm_btos(t_34)) as u64))].clone();
t_37 = x_36.f_0.clone();
t_38 = x_36.f_1.clone();
t_39 = t_19.f_3.clone();
t_40 = Tstrata_types_SegmentSummary { f_0: t_37, f_1: t_38, f_2: t_39 };
r_41 = { let mut __t = t_18; let __v = t_40; __nm_push("strata.kernel.segments.my_segments", &mut __t, __v); __t };
} else {
r_41 = t_18;
}
t_18 = r_41;
t_20 = (t_20).wrapping_add(1u64);
}
r_42 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C0(t_18)) };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_12(mut cp_14: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_13 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_13, cp_14);
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_23(mut cp_25: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_24: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
t_24 = a0.f_0.clone();
t_26 = k_strata_types_SegmentId_eq_70eafeff_u(t_24, cp_25);
t_27 = a0.f_10.clone();
return ((t_26) & (t_27));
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

pub fn k_strata_kernel_segments_needs_for_3c15394f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_needs_for_3c15394f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_0(mut cp_116: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; let __c1 = cp_116; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_needs_for_3c15394f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1(mut cp_2: Tstrata_types_State, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_5: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_6: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_7: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_8: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_14: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_15: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_16: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_20: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: u8 = 0u8;
let mut r_23: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_24: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_25: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_26: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_27: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut v_28: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_30: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_31: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_37: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_38: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_39: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_40: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_41: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_42: u64 = 0u64;
let mut t_43: u64 = 0u64;
let mut t_45: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_46: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_48: u8 = 0u8;
let mut v_49: i64 = 0i64;
let mut v_50: Arc<str> = Arc::<str>::from("");
let mut v_51: i64 = 0i64;
let mut v_52: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_53: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_55: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_56: u8 = 0u8;
let mut t_57: u8 = 0u8;
let mut t_58: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_60: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_61: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_62: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_63: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_64: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_65: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_66: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_67: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_68: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_69: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_71: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut x_74: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_75: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_78: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_79: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_80: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_81: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_82: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_83: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_84: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_85: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_86: u64 = 0u64;
let mut t_87: u64 = 0u64;
let mut t_89: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_90: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut x_91: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_92: u8 = 0u8;
let mut v_93: i64 = 0i64;
let mut v_94: Arc<str> = Arc::<str>::from("");
let mut v_95: i64 = 0i64;
let mut v_96: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_97: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_98: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_99: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: u8 = 0u8;
let mut t_102: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_103: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_104: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_105: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_106: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut r_107: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_108: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_109: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_110: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_111: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut r_112: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_113: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_114: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_115: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_3 = cp_2.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_115 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
t_5 = cp_2.f_2.clone();
x_6 = Tstrata_kernel_rules_Lookup { f_0: v_4.clone(), f_1: t_5 };
t_7 = k_std_set_empty_e303dcfe();
t_8 = t_7;
t_10 = 0u64;
t_11 = (a0.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = a0[__nm_ix(t_10)].clone();
t_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (cp_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = cp_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_20 = t_16.f_0.clone();
t_21 = t_9.f_0.clone();
t_22 = k_strata_types_SegmentId_eq_70eafeff_u(t_20, t_21);
if (t_22) != 0 {
r_23 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_16)) };
} else {
r_23 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_25 = r_23;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_24 = __f0.clone();
r_25 = t_15;
}
_ => {
__nm_trap();
}
}
}
t_15 = r_25;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_114 = t_8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_26 = __f0.clone();
t_27 = t_9.f_2.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_28 = __f0.clone();
t_29 = v_26.f_2.clone();
x_30 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_29, v_28)) };
t_31 = cp_2.f_2.clone();
t_32 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_31, x_30.clone());
if (t_32) != 0 {
t_33 = k_strata_kernel_segments_locate_b6f1ef24_u(v_26.clone(), x_6.clone(), t_9);
{ let __nm_s = t_33;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_34 = __f0.clone();
{ let __nm_s = v_34;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_64 = t_8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_4.f_5.clone();
x_37 = k_strata_kernel_segments_reads_of_21f88d02_u(t_36, v_26);
t_38 = x_37.f_2.clone();
t_39 = k_std_map_entries_72674ccf(t_38);
t_40 = t_8;
t_42 = 0u64;
t_43 = (t_39.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_39[__nm_ix(t_42)].clone();
t_45 = t_41.f_1.clone();
t_46 = t_41.f_0.clone();
x_47 = k_strata_kernel_state_Record_get_4ef205d7_u(v_35.clone(), t_46);
{ let __nm_s = x_47;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_63 = t_40;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_48 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_49 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_50 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_51 = __f0.clone();
r_63 = t_40;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_52 = __f0.clone();
t_53 = cp_2.f_2.clone();
t_54 = t_45.f_0.clone();
t_55 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_54, v_52.clone())) };
t_56 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_53, t_55);
t_57 = ((t_56) ^ (1u8));
if (t_57) != 0 {
t_58 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_59 = t_45.f_0.clone();
t_60 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_59, v_52)) };
r_61 = k_std_set_insert_cc1161f9_u(t_58, t_40, t_60);
} else {
r_61 = t_40;
}
r_63 = r_61;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_62 = __f0.clone();
r_63 = t_40;
}
_ => {
__nm_trap();
}
}
}
t_40 = r_63;
t_42 = (t_42).wrapping_add(1u64);
}
r_64 = t_40;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_64;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_65 = __f0.clone();
r_66 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_68 = r_66;
} else {
t_67 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_68 = k_std_set_insert_cc1161f9_u(t_67, t_8, x_30);
}
r_113 = r_68;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_69 = v_26.f_2.clone();
t_70 = v_26.f_9.clone();
t_71 = t_9.f_1.clone();
t_72 = t_71.f_0.clone();
t_73 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_72)) };
x_74 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_69, t_70, t_73)) };
t_75 = cp_2.f_2.clone();
t_76 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_75, x_74.clone());
if (t_76) != 0 {
t_77 = k_strata_kernel_segments_locate_b6f1ef24_u(v_26.clone(), x_6.clone(), t_9);
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_78 = __f0.clone();
{ let __nm_s = v_78;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_108 = t_8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_79 = __f0.clone();
t_80 = v_4.f_5.clone();
x_81 = k_strata_kernel_segments_reads_of_21f88d02_u(t_80, v_26);
t_82 = x_81.f_2.clone();
t_83 = k_std_map_entries_72674ccf(t_82);
t_84 = t_8;
t_86 = 0u64;
t_87 = (t_83.len() as u64);
'l_L_88: loop {
__nm_tick("strata.kernel.segments.needs_for");
if ((((t_86) >= (t_87)) as u8)) != 0 {
break 'l_L_88;
} else {
}
t_85 = t_83[__nm_ix(t_86)].clone();
t_89 = t_85.f_1.clone();
t_90 = t_85.f_0.clone();
x_91 = k_strata_kernel_state_Record_get_4ef205d7_u(v_79.clone(), t_90);
{ let __nm_s = x_91;
match &*__nm_s.v {
__nm_Tstrata_types_Value::C0 => {
r_107 = t_84;
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_92 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_93 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_94 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_95 = __f0.clone();
r_107 = t_84;
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_96 = __f0.clone();
t_97 = cp_2.f_2.clone();
t_98 = t_89.f_0.clone();
t_99 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_98, v_96.clone())) };
t_100 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_97, t_99);
t_101 = ((t_100) ^ (1u8));
if (t_101) != 0 {
t_102 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_103 = t_89.f_0.clone();
t_104 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_103, v_96)) };
r_105 = k_std_set_insert_cc1161f9_u(t_102, t_84, t_104);
} else {
r_105 = t_84;
}
r_107 = r_105;
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_106 = __f0.clone();
r_107 = t_84;
}
_ => {
__nm_trap();
}
}
}
t_84 = r_107;
t_86 = (t_86).wrapping_add(1u64);
}
r_108 = t_84;
}
_ => {
__nm_trap();
}
}
}
r_110 = r_108;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_109 = __f0.clone();
r_110 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_112 = r_110;
} else {
t_111 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_112 = k_std_set_insert_cc1161f9_u(t_111, t_8, x_74);
}
r_113 = r_112;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_113 = t_8;
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
}
_ => {
__nm_trap();
}
}
}
t_8 = r_114;
t_10 = (t_10).wrapping_add(1u64);
}
r_115 = k_std_set_elements_51b64cf8(t_8);
}
_ => {
__nm_trap();
}
}
}
return r_115;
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

pub fn k_strata_kernel_segments_overlay_e74f38f0(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>| -> Tstrata_types_State { k_strata_kernel_segments_overlay_e74f38f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State>) };
}

pub fn k_strata_kernel_segments_overlay_e74f38f0_l_0(mut cp_1: Tstrata_types_State, mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_6: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_7: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_8: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_9: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_10: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_11: u64 = 0u64;
let mut t_12: u64 = 0u64;
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_16: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_17: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_20: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_22: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_23: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_24: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_25: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_28: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_29: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_31: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_34: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_35: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_36: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_39: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_40: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_41: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_42: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_43: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_44: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_45: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_46: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_47: Tstd_Option_91f6afcc = Tstd_Option_91f6afcc::__nm_zero();
let mut v_48: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut r_49: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut x_50: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_54: Tstd_Map_b6bfd7da = Tstd_Map_b6bfd7da::__nm_zero();
let mut t_55: Tstd_Map_4bb70482 = Tstd_Map_4bb70482::__nm_zero();
let mut x_56: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut r_57: Tstd_Tuple2_dcc56c7f = Tstd_Tuple2_dcc56c7f::__nm_zero();
let mut t_58: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_59: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_60: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_61: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut v_62: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_63: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_64: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut r_65: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_65 = cp_1;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = cp_1.f_2.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_6 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_5 = __f0.clone();
r_6 = v_5;
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
t_8 = Tstd_Tuple2_dcc56c7f { f_0: v_3, f_1: x_7 };
t_9 = t_8;
t_11 = 0u64;
t_12 = (a0.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.overlay");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
t_10 = a0[__nm_ix(t_11)].clone();
t_14 = t_10.f_1.clone();
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_15 = t_10.f_0.clone();
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_16 = t_9.f_0.clone();
t_17 = t_9.f_1.clone();
r_36 = Tstd_Tuple2_dcc56c7f { f_0: t_16, f_1: t_17 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_18 = __f0.clone();
x_19 = v_18.f_1.clone();
x_20 = v_18.f_0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_22 = t_9.f_1.clone();
t_23 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_19.clone(), x_20.clone())) };
x_24 = k_std_set_insert_cc1161f9_u(t_21, t_22, t_23);
t_25 = t_9.f_0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_27 = t_25.f_7.clone();
t_28 = k_std_map_get_c0f25c9a_u(t_26, t_27, x_19.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_34 = t_25.f_7.clone();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_31 = t_25.f_7.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_33 = k_std_map_remove_de2b604d_u(t_32, v_29, x_20);
r_34 = k_std_map_insert_f262bfb6_u(t_30, t_31, x_19, t_33);
}
_ => {
__nm_trap();
}
}
}
x_35 = Tstrata_types_TenantState { f_7: r_34, ..t_25 };
r_36 = Tstd_Tuple2_dcc56c7f { f_0: x_35, f_1: x_24 };
}
_ => {
__nm_trap();
}
}
}
r_57 = r_36;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
x_38 = v_37.f_1.clone();
x_39 = v_37.f_0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_41 = t_9.f_1.clone();
t_42 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_38.clone(), x_39.clone())) };
x_43 = k_std_set_insert_cc1161f9_u(t_40, t_41, t_42);
t_44 = t_9.f_0.clone();
t_45 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_46 = t_44.f_7.clone();
t_47 = k_std_map_get_c0f25c9a_u(t_45, t_46, x_38.clone());
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_91f6afcc::C0 => {
r_49 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
v_48 = __f0.clone();
r_49 = v_48;
}
_ => {
__nm_trap();
}
}
}
x_50 = r_49;
t_51 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_52 = t_44.f_7.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_54 = k_std_map_insert_7a9d6b06_u(t_53, x_50, x_39, v_37);
t_55 = k_std_map_insert_f262bfb6_u(t_51, t_52, x_38, t_54);
x_56 = Tstrata_types_TenantState { f_7: t_55, ..t_44 };
r_57 = Tstd_Tuple2_dcc56c7f { f_0: x_56, f_1: x_43 };
}
_ => {
__nm_trap();
}
}
}
t_9 = r_57;
t_11 = (t_11).wrapping_add(1u64);
}
t_58 = cp_1.f_0.clone();
t_59 = t_9.f_0.clone();
t_60 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_59)) };
t_61 = cp_1.f_2.clone();
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_64 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) };
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
v_62 = __f0.clone();
t_63 = t_9.f_1.clone();
r_64 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = Tstrata_types_State { f_0: t_58, f_1: t_60, f_2: r_64 };
}
_ => {
__nm_trap();
}
}
}
return r_65;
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

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_177(mut cp_179: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_178: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_178 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_178, cp_179, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_216(mut cp_218: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_217: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_217 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_217, cp_218, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_275(mut cp_277: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_276: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_276 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_276, cp_277);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_42(mut cp_43: Tstrata_types_FieldId, mut cp_46: Tstd_Set_9f8c6afd, mut cp_49: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
t_44 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_43);
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_47 = k_std_set_has_f402d93c_u(t_45, cp_46, a0.clone());
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_50 = k_std_map_has_8cbd1594_u(t_48, cp_49, a0);
t_51 = ((t_47) | (t_50));
return ((t_44) | (t_51));
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_0: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_4: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_5: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut x_9: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_10: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_13: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_14: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_22: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_23: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_24: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_25: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_26: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_27: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: u8 = 0u8;
let mut t_32: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_33: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_36: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_49: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_50: u8 = 0u8;
let mut r_51: u8 = 0u8;
let mut r_52: u8 = 0u8;
let mut t_53: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_54: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_55: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_56: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_57: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_60: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_61: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_63: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_64: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_65: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_66: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_67: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_68: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_70: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_71: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_72: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_73: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_74: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_78: u8 = 0u8;
let mut r_79: u8 = 0u8;
let mut x_80: u8 = 0u8;
let mut t_81: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_82: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_83: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_84: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_85: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_86: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_87: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_89: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_90: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_91: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_92: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_93: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_94: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_95: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_96: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_97: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_98: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_99: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_100: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_101: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_102: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_103: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_104: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_105: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_106: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_108: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_109: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_110: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_111: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_112: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_113: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_114: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_115: u8 = 0u8;
let mut r_116: u8 = 0u8;
let mut x_117: u8 = 0u8;
let mut t_118: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_119: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_120: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_121: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_122: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_123: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_124: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_125: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_126: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_127: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_128: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_129: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_132: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_133: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_134: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_135: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_136: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_137: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_138: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_139: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_140: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_141: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_142: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_143: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_144: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_145: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_146: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_147: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_148: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_149: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_150: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_151: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_152: u8 = 0u8;
let mut r_153: u8 = 0u8;
let mut x_154: u8 = 0u8;
let mut t_155: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_156: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_157: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_158: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_159: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_160: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_161: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_162: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_163: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_164: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_165: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_166: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_167: u64 = 0u64;
let mut t_168: u64 = 0u64;
let mut t_170: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_171: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_172: u8 = 0u8;
let mut t_176: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_177: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_178: u8 = 0u8;
let mut t_179: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_180: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_181: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_182: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_183: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_184: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_185: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_186: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_187: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_188: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_189: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_190: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_191: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_192: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_194: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_195: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_196: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_199: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_200: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_201: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_202: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_204: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_205: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_206: u64 = 0u64;
let mut t_207: u64 = 0u64;
let mut t_209: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_210: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_211: u8 = 0u8;
let mut t_215: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_216: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_217: u8 = 0u8;
let mut t_218: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_219: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_220: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_221: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_222: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_223: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_224: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_225: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_226: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_227: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_228: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_229: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_230: u8 = 0u8;
let mut t_231: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_232: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_233: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_234: u64 = 0u64;
let mut t_235: u64 = 0u64;
let mut t_237: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_238: Arc<str> = Arc::<str>::from("");
let mut v_239: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_240: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_241: u64 = 0u64;
let mut v_242: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_243: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_244: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_245: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_246: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_247: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_248: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_249: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_250: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_251: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_252: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_253: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_254: Arc<str> = Arc::<str>::from("");
let mut v_255: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_256: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_257: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_258: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_259: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_260: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_261: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_262: u64 = 0u64;
let mut v_263: Arc<str> = Arc::<str>::from("");
let mut r_264: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_265: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_266: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_267: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_268: u64 = 0u64;
let mut t_269: u64 = 0u64;
let mut t_274: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_275: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_276: u8 = 0u8;
let mut t_277: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_278: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_279: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_280: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_281: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_282: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_283: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_284: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_285: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_286: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_287: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_288: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_291: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_292: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_293: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_294: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_0 = k_strata_kernel_segments_changes_14599c0f(a2.clone());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_3 = Tstd_Tuple2_a9e8399a { f_0: t_1, f_1: t_2 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (a0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = a0[__nm_ix(t_6)].clone();
x_9 = k_strata_kernel_segments_reads_of_21f88d02_u(a1.clone(), t_5.clone());
t_10 = k_std_set_empty_1d526e9c();
t_11 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_12 = Tstd_Tuple2_8a3fb8e3 { f_0: t_10, f_1: t_11 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_0.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_0[__nm_ix(t_15)].clone();
t_18 = t_14.f_0.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_19 = t_14.f_1.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_20 = __f0.clone();
t_21 = v_20.f_1.clone();
r_22 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_22;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_23 = __f0.clone();
t_24 = v_23.f_1.clone();
r_25 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
{ let __nm_s = x_26;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_27 = t_13.f_0.clone();
t_28 = t_13.f_1.clone();
r_228 = Tstd_Tuple2_8a3fb8e3 { f_0: t_27, f_1: t_28 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_29 = __f0.clone();
t_30 = t_5.f_2.clone();
t_31 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_29.clone(), t_30);
if (t_31) != 0 {
t_32 = t_14.f_0.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_52 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_33 = __f0.clone();
t_34 = t_14.f_1.clone();
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_51 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
x_36 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_33, v_35);
t_37 = x_9.f_1.clone();
t_48 = { let __c0 = t_5.f_9.clone(); let __c1 = x_9.f_0.clone(); let __c2 = x_9.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_38(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_49 = k_std_set_elements_78e553b6(x_36);
t_50 = k_std_array_any_5fb98682_u(t_48, t_49);
r_51 = ((t_37) | (t_50));
}
_ => {
__nm_trap();
}
}
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
if (r_52) != 0 {
t_53 = t_14.f_0.clone();
{ let __nm_s = t_53;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_54 = t_14.f_1.clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_66 = t_13.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_55 = __f0.clone();
t_56 = t_5.f_9.clone();
t_57 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_55.clone(), t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_65 = t_13.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_58 = __f0.clone();
t_59 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_60 = t_13.f_0.clone();
t_61 = t_5.f_0.clone();
t_62 = v_55.f_0.clone();
t_63 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_62)) };
t_64 = Tstrata_kernel_segments_Target { f_0: t_61, f_1: v_58, f_2: t_63 };
r_65 = k_std_set_insert_4f68949e_u(t_59, t_60, t_64);
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = t_14.f_0.clone();
{ let __nm_s = t_68;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_87 = x_67;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_69 = __f0.clone();
t_70 = t_5.f_9.clone();
t_71 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_69, t_70);
{ let __nm_s = t_71;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_86 = x_67;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_72 = __f0.clone();
t_73 = t_14.f_1.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_74 = __f0.clone();
t_75 = t_5.f_9.clone();
t_76 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_74, t_75);
{ let __nm_s = t_76;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_78 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_77 = __f0.clone();
r_78 = k_strata_types_PrincipalId_eq_f32e258b_u(v_77, v_72.clone());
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
x_80 = r_79;
if (x_80) != 0 {
r_85 = x_67;
} else {
t_81 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_82 = t_5.f_0.clone();
t_83 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_84 = Tstrata_kernel_segments_Target { f_0: t_82, f_1: v_72, f_2: t_83 };
r_85 = k_std_set_insert_4f68949e_u(t_81, x_67, t_84);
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
t_88 = t_13.f_1.clone();
r_187 = Tstd_Tuple2_8a3fb8e3 { f_0: r_87, f_1: t_88 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_89 = __f0.clone();
t_90 = t_14.f_1.clone();
{ let __nm_s = t_90;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_91 = t_14.f_1.clone();
{ let __nm_s = t_91;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_103 = t_13.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_92 = __f0.clone();
t_93 = t_5.f_9.clone();
t_94 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_92.clone(), t_93);
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_102 = t_13.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_95 = __f0.clone();
t_96 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_97 = t_13.f_0.clone();
t_98 = t_5.f_0.clone();
t_99 = v_92.f_0.clone();
t_100 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_99)) };
t_101 = Tstrata_kernel_segments_Target { f_0: t_98, f_1: v_95, f_2: t_100 };
r_102 = k_std_set_insert_4f68949e_u(t_96, t_97, t_101);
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
x_104 = r_103;
t_105 = t_14.f_0.clone();
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_124 = x_104;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_106 = __f0.clone();
t_107 = t_5.f_9.clone();
t_108 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_106, t_107);
{ let __nm_s = t_108;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_123 = x_104;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_109 = __f0.clone();
t_110 = t_14.f_1.clone();
{ let __nm_s = t_110;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_116 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_111 = __f0.clone();
t_112 = t_5.f_9.clone();
t_113 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_111, t_112);
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_115 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_114 = __f0.clone();
r_115 = k_strata_types_PrincipalId_eq_f32e258b_u(v_114, v_109.clone());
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
x_117 = r_116;
if (x_117) != 0 {
r_122 = x_104;
} else {
t_118 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_119 = t_5.f_0.clone();
t_120 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_121 = Tstrata_kernel_segments_Target { f_0: t_119, f_1: v_109, f_2: t_120 };
r_122 = k_std_set_insert_4f68949e_u(t_118, x_104, t_121);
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
t_125 = t_13.f_1.clone();
r_186 = Tstd_Tuple2_8a3fb8e3 { f_0: r_124, f_1: t_125 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_126 = __f0.clone();
x_127 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_89, v_126.clone());
t_128 = t_14.f_1.clone();
{ let __nm_s = t_128;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_140 = t_13.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_129 = __f0.clone();
t_130 = t_5.f_9.clone();
t_131 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_129.clone(), t_130);
{ let __nm_s = t_131;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_139 = t_13.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_132 = __f0.clone();
t_133 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_134 = t_13.f_0.clone();
t_135 = t_5.f_0.clone();
t_136 = v_129.f_0.clone();
t_137 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_136)) };
t_138 = Tstrata_kernel_segments_Target { f_0: t_135, f_1: v_132, f_2: t_137 };
r_139 = k_std_set_insert_4f68949e_u(t_133, t_134, t_138);
}
_ => {
__nm_trap();
}
}
}
r_140 = r_139;
}
_ => {
__nm_trap();
}
}
}
x_141 = r_140;
t_142 = t_14.f_0.clone();
{ let __nm_s = t_142;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_161 = x_141;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_143 = __f0.clone();
t_144 = t_5.f_9.clone();
t_145 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_143, t_144);
{ let __nm_s = t_145;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_160 = x_141;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_146 = __f0.clone();
t_147 = t_14.f_1.clone();
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_153 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_148 = __f0.clone();
t_149 = t_5.f_9.clone();
t_150 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_148, t_149);
{ let __nm_s = t_150;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_152 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_151 = __f0.clone();
r_152 = k_strata_types_PrincipalId_eq_f32e258b_u(v_151, v_146.clone());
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
x_154 = r_153;
if (x_154) != 0 {
r_159 = x_141;
} else {
t_155 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_156 = t_5.f_0.clone();
t_157 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_158 = Tstrata_kernel_segments_Target { f_0: t_156, f_1: v_146, f_2: t_157 };
r_159 = k_std_set_insert_4f68949e_u(t_155, x_141, t_158);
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
t_162 = x_9.f_2.clone();
t_163 = k_std_map_entries_72674ccf(t_162);
t_164 = t_13.f_1.clone();
t_165 = t_164;
t_167 = 0u64;
t_168 = (t_163.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = t_163[__nm_ix(t_167)].clone();
t_170 = t_166.f_1.clone();
t_171 = t_170.f_0.clone();
t_172 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_171, v_29.clone());
if (t_172) != 0 {
t_176 = { let __c0 = t_170.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_173(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_177 = k_std_set_elements_78e553b6(x_127.clone());
t_178 = k_std_array_any_5fb98682_u(t_176, t_177);
if (t_178) != 0 {
t_179 = t_5.f_0.clone();
t_180 = t_5.f_2.clone();
t_181 = t_166.f_0.clone();
t_182 = v_126.f_0.clone();
t_183 = Tstrata_kernel_segments_Referencing { f_0: t_179, f_1: t_180, f_2: t_181, f_3: t_182 };
r_184 = { let mut __t = t_165; let __v = t_183; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_184 = t_165;
}
r_185 = r_184;
} else {
r_185 = t_165;
}
t_165 = r_185;
t_167 = (t_167).wrapping_add(1u64);
}
r_186 = Tstd_Tuple2_8a3fb8e3 { f_0: r_161, f_1: t_165 };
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
r_190 = r_187;
} else {
t_188 = t_13.f_0.clone();
t_189 = t_13.f_1.clone();
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: t_188, f_1: t_189 };
}
r_227 = r_190;
} else {
t_191 = t_14.f_0.clone();
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_192 = t_13.f_0.clone();
t_193 = t_13.f_1.clone();
r_226 = Tstd_Tuple2_8a3fb8e3 { f_0: t_192, f_1: t_193 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_194 = __f0.clone();
t_195 = t_14.f_1.clone();
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_196 = t_13.f_0.clone();
t_197 = t_13.f_1.clone();
r_225 = Tstd_Tuple2_8a3fb8e3 { f_0: t_196, f_1: t_197 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_198 = __f0.clone();
x_199 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_194, v_198.clone());
t_200 = t_13.f_0.clone();
t_201 = x_9.f_2.clone();
t_202 = k_std_map_entries_72674ccf(t_201);
t_203 = t_13.f_1.clone();
t_204 = t_203;
t_206 = 0u64;
t_207 = (t_202.len() as u64);
'l_L_208: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_206) >= (t_207)) as u8)) != 0 {
break 'l_L_208;
} else {
}
t_205 = t_202[__nm_ix(t_206)].clone();
t_209 = t_205.f_1.clone();
t_210 = t_209.f_0.clone();
t_211 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_210, v_29.clone());
if (t_211) != 0 {
t_215 = { let __c0 = t_209.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_212(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_216 = k_std_set_elements_78e553b6(x_199.clone());
t_217 = k_std_array_any_5fb98682_u(t_215, t_216);
if (t_217) != 0 {
t_218 = t_5.f_0.clone();
t_219 = t_5.f_2.clone();
t_220 = t_205.f_0.clone();
t_221 = v_198.f_0.clone();
t_222 = Tstrata_kernel_segments_Referencing { f_0: t_218, f_1: t_219, f_2: t_220, f_3: t_221 };
r_223 = { let mut __t = t_204; let __v = t_222; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_223 = t_204;
}
r_224 = r_223;
} else {
r_224 = t_204;
}
t_204 = r_224;
t_206 = (t_206).wrapping_add(1u64);
}
r_225 = Tstd_Tuple2_8a3fb8e3 { f_0: t_200, f_1: t_204 };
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
t_13 = r_228;
t_15 = (t_15).wrapping_add(1u64);
}
x_229 = t_13;
t_230 = x_9.f_4.clone();
if (t_230) != 0 {
t_231 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_232 = t_231;
t_234 = 0u64;
t_235 = (a2.len() as u64);
'l_L_236: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_234) >= (t_235)) as u8)) != 0 {
break 'l_L_236;
} else {
}
t_233 = a2[__nm_ix(t_234)].clone();
t_237 = t_233.f_6.clone();
{ let __nm_s = t_237;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_238 = __f0.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_239 = __f0.clone();
v_240 = __f1.clone();
v_241 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_242 = __f0.clone();
v_243 = __f1.clone();
r_264 = { let mut __t = t_232; let __v = v_242; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_244 = __f0.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_245 = __f0.clone();
v_246 = __f1.clone();
v_247 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_248 = __f0.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_252 = __f0.clone();
v_253 = __f1.clone();
v_254 = __f2.clone();
r_264 = t_232;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_255 = __f0.clone();
v_256 = __f1.clone();
v_257 = __f2.clone();
v_258 = __f3.clone();
v_259 = __f4.clone();
v_260 = __f5.clone();
v_261 = __f6.clone();
v_262 = __f7.clone();
v_263 = __f8.clone();
r_264 = t_232;
}
_ => {
__nm_trap();
}
}
}
t_232 = r_264;
t_234 = (t_234).wrapping_add(1u64);
}
t_265 = x_229.f_0.clone();
t_266 = t_265;
t_268 = 0u64;
t_269 = (t_232.len() as u64);
'l_L_270: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_268) >= (t_269)) as u8)) != 0 {
break 'l_L_270;
} else {
}
t_267 = t_232[__nm_ix(t_268)].clone();
t_274 = { let __c0 = t_267.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_u_l_271(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_275 = k_std_set_elements_c3cea6e8(t_266.clone());
t_276 = k_std_array_any_4deb9a73_u(t_274, t_275);
if (t_276) != 0 {
r_281 = t_266;
} else {
t_277 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_278 = t_5.f_0.clone();
t_279 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_280 = Tstrata_kernel_segments_Target { f_0: t_278, f_1: t_267, f_2: t_279 };
r_281 = k_std_set_insert_4f68949e_u(t_277, t_266, t_280);
}
t_266 = r_281;
t_268 = (t_268).wrapping_add(1u64);
}
r_282 = t_266;
} else {
r_282 = x_229.f_0.clone();
}
x_283 = r_282;
x_284 = k_std_set_elements_c3cea6e8(x_283);
t_285 = t_4.f_0.clone();
t_286 = k_std_array_concat_85ba4464_u(t_285, x_284);
t_287 = t_4.f_1.clone();
t_288 = x_229.f_1.clone();
t_289 = k_std_array_concat_5dae7524_u(t_287, t_288);
t_4 = Tstd_Tuple2_a9e8399a { f_0: t_286, f_1: t_289 };
t_6 = (t_6).wrapping_add(1u64);
}
t_290 = t_4.f_0.clone();
t_291 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_292 = t_4.f_1.clone();
t_293 = k_std_set_of_array_dfdbf636_u(t_291, t_292);
t_294 = k_std_set_elements_605ceef8(t_293);
return Tstrata_kernel_segments_ChangePlan { f_0: t_290, f_1: t_294 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_173(mut cp_175: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_174: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_174 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_174, cp_175, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_212(mut cp_214: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_213: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
t_213 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_213, cp_214, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_271(mut cp_273: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_272: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_272 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_272, cp_273);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_u_l_38(mut cp_39: Tstrata_types_FieldId, mut cp_42: Tstd_Set_9f8c6afd, mut cp_45: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_40: u8 = 0u8;
let mut t_41: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_43: u8 = 0u8;
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
t_40 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_43 = k_std_set_has_f402d93c_u(t_41, cp_42, a0.clone());
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_46 = k_std_map_has_8cbd1594_u(t_44, cp_45, a0);
t_47 = ((t_43) | (t_46));
return ((t_40) | (t_47));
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

pub fn k_strata_kernel_segments_preview_d431df6f_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Arc<Vec<Tstrata_types_Record>>, mut a4: u32, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: u32 = 0u32;
let mut t_8: u8 = 0u8;
let mut r_9: u32 = 0u32;
let mut r_10: u32 = 0u32;
let mut x_11: u32 = 0u32;
let mut x_12: Big = Big::default();
let mut x_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut r_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut x_19: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_21: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_22: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_23: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut v_27: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_28: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_29: u8 = 0u8;
let mut t_30: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_31: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_32: u32 = 0u32;
let mut t_33: u32 = 0u32;
let mut t_34: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_35: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_36: u32 = 0u32;
let mut x_37: u32 = 0u32;
let mut t_38: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_39: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_40: u8 = 0u8;
let mut t_41: u32 = 0u32;
let mut t_42: u32 = 0u32;
let mut t_43: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_44: u32 = 0u32;
let mut t_45: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_46: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_47: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_48: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_49: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u32 = 0u32;
let mut t_52: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_53: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_54: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_55: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_56: u32 = 0u32;
let mut t_57: u32 = 0u32;
let mut t_58: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_59: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_60: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_61: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_62: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_63: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_64: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_65: u32 = 0u32;
let mut t_66: u32 = 0u32;
let mut t_67: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Big = Big::default();
let mut t_72: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_73: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_74: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_75: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_76: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_77: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_78: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_78 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_2.clone();
x_5 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: t_4 };
t_6 = (((a4) < (1u32)) as u8);
if (t_6) != 0 {
r_10 = 1u32;
} else {
t_7 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_8 = (((t_7) < (a4)) as u8);
if (t_8) != 0 {
r_9 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_9 = a4;
}
r_10 = r_9;
}
x_11 = r_10;
x_12 = __nm_bofu(((x_11) as u128));
x_13 = __nm_bofu((((a3.len() as u64)) as u128));
t_14 = __nm_blt(x_12.clone(), x_13.clone());
if (t_14) != 0 {
r_15 = x_12.clone();
} else {
r_15 = x_13.clone();
}
x_16 = r_15;
t_17 = Big::S(0i64);
t_18 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(x_16.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_18.clone(), t_17.clone()), x_16.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_19 = __nm_arr_slice("strata.kernel.segments.preview", a3.clone(), ((__nm_btos(t_17)) as u64), ((__nm_btos(x_16)) as u64));
t_20 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
t_21 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_20)) };
t_22 = t_21;
t_24 = 0u64;
t_25 = (x_19.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = x_19[__nm_ix(t_24)].clone();
{ let __nm_s = t_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_27 = __f0.clone();
t_28 = k_strata_kernel_read_visible_in_a16c2a52_u(x_5.clone(), a1.clone(), t_23.clone(), a5.clone());
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_29 = __f0.clone();
if (v_29) != 0 {
t_30 = a2.f_9.clone();
t_31 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_23.clone(), t_30);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_32 = v_27.f_0.clone();
t_33 = v_27.f_1.clone();
t_34 = Tstd_Tuple2_135984bc { f_0: t_32, f_1: t_33 };
r_55 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_34)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_27.f_1.clone();
x_37 = (t_36).wrapping_add(1u32);
t_38 = k_strata_kernel_segments_evaluate_4531040b_u(a2.clone(), a0.clone(), t_23, v_35, a5.clone());
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_39 = __f0.clone();
t_40 = v_39.f_0.clone();
if (t_40) != 0 {
t_41 = v_27.f_0.clone();
t_42 = (t_41).wrapping_add(1u32);
t_43 = Tstd_Tuple2_135984bc { f_0: t_42, f_1: x_37 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_43)) };
} else {
t_44 = v_27.f_0.clone();
t_45 = Tstd_Tuple2_135984bc { f_0: t_44, f_1: x_37 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_45)) };
}
r_54 = r_46;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_0.clone();
t_49 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_50 = k_strata_types_ErrorKind_eq_2f326402_u(t_48, t_49);
if (t_50) != 0 {
t_51 = v_27.f_0.clone();
t_52 = Tstd_Tuple2_135984bc { f_0: t_51, f_1: x_37 };
r_53 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_52)) };
} else {
r_53 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_47)) };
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
r_59 = r_55;
} else {
t_56 = v_27.f_0.clone();
t_57 = v_27.f_1.clone();
t_58 = Tstd_Tuple2_135984bc { f_0: t_56, f_1: t_57 };
r_59 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_58)) };
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_60 = __f0.clone();
r_61 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_62 = __f0.clone();
r_63 = t_22;
}
_ => {
__nm_trap();
}
}
}
t_22 = r_63;
t_24 = (t_24).wrapping_add(1u64);
}
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_64 = __f0.clone();
t_65 = v_64.f_0.clone();
t_66 = v_64.f_1.clone();
t_67 = Tstrata_types_SegmentPreview { f_0: t_65, f_1: t_66 };
t_68 = __nm_blt(x_12.clone(), x_13);
if (t_68) != 0 {
t_69 = Big::S(1i64);
t_70 = __nm_bsub(x_12, t_69);
t_71 = __nm_bofu((((a3.len() as u64)) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (__nm_ble(t_71, t_70.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_72 = a3[__nm_ix(((__nm_btos(t_70)) as u64))].clone();
t_73 = t_72.f_0.clone();
r_74 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_73)) };
} else {
r_74 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_75 = Tstd_Tuple2_2e484fb6 { f_0: t_67, f_1: r_74 };
r_77 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_75)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_76 = __f0.clone();
r_77 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_76)) };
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
return r_78;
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

pub fn k_strata_kernel_segments_record_needs_61eed0a7_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_State, mut a2: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_9: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_10: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_14: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_15: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_17: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_1 = { let mut __t = t_0; let __v = a0.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (a2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.record_needs");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a2[__nm_ix(t_5)].clone();
t_8 = a0.f_9.clone();
t_9 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_4.clone(), t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_17 = t_3;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_10 = __f0.clone();
t_11 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_12 = a0.f_0.clone();
t_13 = t_4.f_0.clone();
t_14 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_13)) };
t_15 = Tstrata_kernel_segments_Target { f_0: t_12, f_1: v_10, f_2: t_14 };
t_16 = { let mut __t = t_11; let __v = t_15; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_17 = k_std_array_concat_85ba4464_u(t_3, t_16);
}
_ => {
__nm_trap();
}
}
}
t_3 = r_17;
t_5 = (t_5).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_1, a1, t_3);
}

pub fn k_strata_kernel_segments_remove_68458c0f_u(mut a0: Tstrata_types_TenantState, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Tstrata_types_SegmentId, mut a3: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_0: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_4: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_5: u8 = 0u8;
let mut t_6: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_7: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_15: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_16: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_17: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_18: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_22: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_25: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_26: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_37: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_38: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_39: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_40: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_41: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_0 = a3.f_1.clone();
t_1 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_2 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_3 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0, t_0, t_1, t_2);
t_4 = t_3.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_5 = __f0.clone();
t_6 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a1[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_12 = t_8.f_0.clone();
t_13 = k_strata_types_SegmentId_eq_70eafeff_u(t_12, a2.clone());
if (t_13) != 0 {
r_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_8)) };
} else {
r_14 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_15 = __f0.clone();
r_16 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_16;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_17 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_18 = a2.f_0.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(Arc::<str>::from("no segment ")), &*(t_19));
t_21 = k_strata_kernel_intent_DomainError_new_996df661_u(t_17, t_20);
r_39 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_21)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_4.clone();
t_24 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_23)) };
t_25 = k_std_map_singleton_ba3275ef_u(a2.clone(), t_24);
t_26 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_27 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_28 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_29 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_30 = { let mut __t = t_29; let __v = a2; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_31 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_32 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_33 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_34 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_35 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_36 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_37 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_38 = Tstrata_kernel_segments_SegmentWrite { f_0: t_25, f_1: t_26, f_2: t_27, f_3: t_28, f_4: t_30, f_5: t_31, f_6: t_32, f_7: t_33, f_8: t_34, f_9: t_35, f_10: t_36, f_11: t_37 };
r_39 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
return r_41;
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

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a1: Tstrata_types_TenantSchema, mut a2: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_2: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_7: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_9: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_13: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_14: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_19: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_20: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_23: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut t_27: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_28: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_32: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_38: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_46: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_48: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_49: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_50: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_51: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_54: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_55: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_56: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_57: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_58: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_59: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_60: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut v_72: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_73: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_74: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_75: u8 = 0u8;
let mut t_76: u8 = 0u8;
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut r_88: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_89: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_90: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_91: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_92: Big = Big::default();
let mut t_93: Big = Big::default();
let mut t_94: u8 = 0u8;
let mut t_95: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_97: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_98: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_99: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_100: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_101: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: u64 = 0u64;
let mut t_104: u64 = 0u64;
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut r_111: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_113: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_114: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = k_strata_kernel_segments_reads_of_21f88d02_u(a1.clone(), t_2.clone());
t_7 = t_6.f_2.clone();
t_8 = k_std_map_values_3b09f76e(t_7);
t_9 = t_6.f_0.clone();
t_10 = k_std_set_elements_78e553b6(t_9);
t_13 = { let __c0 = t_2.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_14 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_15 = 0u64;
t_16 = (t_10.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
{ let __v = (&*(t_13.clone()))(t_10[__nm_ix(t_15)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_14, __v); }
t_15 = (t_15).wrapping_add(1u64);
}
t_18 = t_2.f_2.clone();
t_19 = t_2.f_9.clone();
t_20 = Tstd_Tuple2_8f02d251 { f_0: t_18, f_1: t_19 };
t_21 = { let mut __t = t_14; let __v = t_20; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_8.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_8[__nm_ix(t_24)].clone();
t_27 = t_23.f_1.clone();
t_28 = k_std_set_elements_78e553b6(t_27);
t_31 = { let __c0 = t_23.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_29(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_32 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_33 = 0u64;
t_34 = (t_28.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
{ let __v = (&*(t_31.clone()))(t_28[__nm_ix(t_33)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_32, __v); }
t_33 = (t_33).wrapping_add(1u64);
}
t_22 = k_std_array_concat_b1c4d4b8_u(t_22, t_32);
t_24 = (t_24).wrapping_add(1u64);
}
t_36 = Arc::new(Vec::<Arc<str>>::new());
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_22.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_22[__nm_ix(t_39)].clone();
t_42 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_43 = a1.f_1.clone();
t_44 = t_38.f_0.clone();
t_45 = k_std_map_get_72d7be2b_u(t_42, t_43, t_44);
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_50 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_46 = __f0.clone();
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_48 = v_46.f_2.clone();
t_49 = t_38.f_1.clone();
r_50 = k_std_map_get_57f6cd71_u(t_47, t_48, t_49);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_50;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_90 = t_37;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_51 = __f0.clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = a2.f_1.clone();
t_54 = t_38.f_0.clone();
t_55 = k_std_map_get_72d7be2b_u(t_52, t_53, t_54);
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_60 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_56 = __f0.clone();
t_57 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_58 = v_56.f_2.clone();
t_59 = t_38.f_1.clone();
r_60 = k_std_map_get_57f6cd71_u(t_57, t_58, t_59);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_60;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_61 = t_2.f_1.clone();
t_62 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_61));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(" names ")));
t_64 = t_38.f_0.clone();
t_65 = t_64.f_0.clone();
t_66 = __nm_cat(&*(t_63), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(".")));
t_68 = t_38.f_1.clone();
t_69 = t_68.f_0.clone();
t_70 = __nm_cat(&*(t_67), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(", which the change removes (SEG-006)")));
r_89 = { let mut __t = t_37; let __v = t_71; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_72 = __f0.clone();
t_73 = v_51.f_2.clone();
t_74 = v_72.f_2.clone();
t_75 = k_strata_types_FieldType_eq_ed28b960_u(t_73, t_74);
t_76 = ((t_75) ^ (1u8));
if (t_76) != 0 {
t_77 = t_2.f_1.clone();
t_78 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_77));
t_79 = __nm_cat(&*(t_78), &*(Arc::<str>::from(" names ")));
t_80 = t_38.f_0.clone();
t_81 = t_80.f_0.clone();
t_82 = __nm_cat(&*(t_79), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(".")));
t_84 = t_38.f_1.clone();
t_85 = t_84.f_0.clone();
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(", which the change retypes (SEG-006)")));
r_88 = { let mut __t = t_37; let __v = t_87; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_88 = t_37;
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
_ => {
__nm_trap();
}
}
}
t_37 = r_90;
t_39 = (t_39).wrapping_add(1u64);
}
x_91 = t_37;
t_92 = __nm_bofu((((x_91.len() as u64)) as u128));
t_93 = Big::S(0i64);
t_94 = __nm_beq(t_92, t_93);
if (t_94) != 0 {
t_95 = t_2.f_2.clone();
t_96 = t_2.f_3.clone();
t_97 = k_strata_kernel_segments_analyze_3fa0f092_u(a2.clone(), t_95, t_96);
{ let __nm_s = t_97;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_98 = __f0.clone();
r_111 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_99 = __f0.clone();
t_100 = Arc::new(Vec::<Arc<str>>::new());
t_101 = t_100;
t_103 = 0u64;
t_104 = (v_99.len() as u64);
'l_L_105: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_103) >= (t_104)) as u8)) != 0 {
break 'l_L_105;
} else {
}
t_102 = v_99[__nm_ix(t_103)].clone();
t_106 = t_2.f_1.clone();
t_107 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_106));
t_108 = __nm_cat(&*(t_107), &*(Arc::<str>::from(": ")));
t_109 = __nm_cat(&*(t_108), &*(t_102));
t_110 = __nm_cat(&*(t_109), &*(Arc::<str>::from(" (SEG-006)")));
{ let __v = t_110; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_101, __v); }
t_103 = (t_103).wrapping_add(1u64);
}
r_111 = t_101;
}
_ => {
__nm_trap();
}
}
}
t_112 = t_2.f_2.clone();
t_113 = t_2.f_9.clone();
t_114 = k_strata_kernel_segments_principal_field_p_ce588556_u(a2.clone(), t_112, t_113);
r_115 = k_std_array_concat_2da9cacc_u(r_111, t_114);
} else {
r_115 = x_91;
}
t_1 = k_std_array_concat_2da9cacc_u(t_1, r_115);
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_11(mut cp_12: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_12, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_u_l_29(mut cp_30: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_30, f_1: a0 };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_12: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_13: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_14: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_0 = k_std_map_empty_07528fba();
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_3 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_4 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_7 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_9 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_10 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_11 = a0.f_0.clone();
t_12 = Tstd_Tuple2_34d9bee5 { f_0: t_11, f_1: a1 };
t_13 = { let mut __t = t_10; let __v = t_12; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_14 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
return Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_13, f_11: t_14 };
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

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a2: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_0: u8 = 0u8;
let mut t_1: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_14: u8 = 0u8;
let mut t_15: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_16: u8 = 0u8;
let mut r_17: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_18: u64 = 0u64;
let mut t_19: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_20: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_21: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_22: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_23: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_0 = a0.f_5.clone();
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
r_23 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_13 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_u_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_14 = k_std_array_any_a50ee0a0_u(t_13, a1);
if (x_14) != 0 {
r_22 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_15 = a0.f_0.clone();
t_16 = a0.f_6.clone();
if (t_16) != 0 {
r_17 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
} else {
r_17 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}
t_18 = a0.f_4.clone();
t_19 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_20 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
t_21 = Tstrata_kernel_segments_Batch { f_0: t_15, f_1: r_17, f_2: t_18, f_3: t_19, f_4: t_20, f_5: 0u64, f_6: a2 };
r_22 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_21)) };
}
r_23 = r_22;
}
return r_23;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_u_l_2(mut cp_4: Tstrata_types_SegmentId, mut cp_7: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_3: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: u8 = 0u8;
let mut t_6: u64 = 0u64;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_11: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_12: u8 = 0u8;
t_3 = a0.f_0.clone();
t_5 = k_strata_types_SegmentId_eq_70eafeff_u(t_3, cp_4);
t_6 = a0.f_2.clone();
t_8 = (((t_6) == (cp_7)) as u8);
t_9 = ((t_5) & (t_8));
t_10 = a0.f_1.clone();
t_11 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_12 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_10, t_11);
return ((t_9) & (t_12));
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

pub fn k_strata_kernel_segments_targets_99f1badf_u(mut a0: Tstrata_kernel_segments_ChangePlan, mut a1: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a2: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a3: Tstd_Map_3aa39e81, mut a4: u64, mut a5: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_2: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_3: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_4: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_11: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_13: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut r_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_21: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_24: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_25: u64 = 0u64;
let mut t_26: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_27: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_28: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_29: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_30: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_31: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_34: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_35: u64 = 0u64;
let mut t_36: u64 = 0u64;
let mut x_38: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_40: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_42: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_43: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_44: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_45: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut t_49: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_50: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_51: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_54: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_55: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_56: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_59: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_60: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_61: u64 = 0u64;
let mut t_62: u64 = 0u64;
let mut t_64: u8 = 0u8;
let mut t_65: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_66: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_67: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut t_71: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: u8 = 0u8;
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: u8 = 0u8;
let mut t_77: u8 = 0u8;
let mut t_78: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_79: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_80: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_83: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_84: Big = Big::default();
let mut t_85: Big = Big::default();
let mut x_86: Big = Big::default();
let mut t_87: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_88: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_89: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_91: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_92: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_93: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_94: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_95: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_96: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_97: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_98: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_100: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_101: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_102: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_103: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_104: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_105: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_106: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_107: u8 = 0u8;
let mut t_108: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_109: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_110: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_111: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_112: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_114: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_115: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_116: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_117: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_118: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_119: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_120: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_121: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_122: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_123: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_124: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_125: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_126: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_127: u8 = 0u8;
let mut t_128: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_129: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_130: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_131: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_132: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_133: u64 = 0u64;
let mut t_134: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_135: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_136: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_137: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_138: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_139: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_140: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_2 = Tstd_Tuple2_9fae6ad9 { f_0: t_0, f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
t_11 = { let __c0 = t_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_u_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_12 = a0.f_0.clone();
x_13 = k_std_array_filter_95bb7281_u(t_11, t_12);
t_14 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_15 = __nm_bofu((((x_13.len() as u64)) as u128));
x_16 = __nm_blt(t_14, t_15);
if (x_16) != 0 {
t_17 = Big::S(0i64);
t_18 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_19 = __nm_bofu((((x_13.len() as u64)) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), Big::S(0i64))) | (((__nm_blt(t_19.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_19.clone(), t_17.clone()), t_18.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_20 = __nm_arr_slice("strata.kernel.segments.targets", x_13, ((__nm_btos(t_17)) as u64), ((__nm_btos(t_18)) as u64));
} else {
r_20 = x_13;
}
x_21 = r_20;
if (x_16) != 0 {
t_22 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_23 = t_4.f_0.clone();
t_24 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_25 = t_4.f_4.clone();
t_26 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_27 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_28 = Tstrata_kernel_segments_Batch { f_0: t_23, f_1: t_24, f_2: t_25, f_3: t_26, f_4: t_27, f_5: a4, f_6: a5.clone() };
r_29 = { let mut __t = t_22; let __v = t_28; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_29 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}
x_30 = r_29;
t_31 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_u_l_32(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_34 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_35 = 0u64;
t_36 = (x_21.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
{ let __v = (&*(t_33.clone()))(x_21[__nm_ix(t_35)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_34, __v); }
t_35 = (t_35).wrapping_add(1u64);
}
x_38 = k_std_set_of_array_c128c3e2_u(t_31, t_34);
t_39 = t_3.f_0.clone();
x_40 = k_std_array_concat_85ba4464_u(t_39, x_21);
t_41 = t_3.f_1.clone();
x_42 = k_std_array_concat_27633ede_u(t_41, x_30);
x_43 = Tstd_Tuple3_ac63af33 { f_0: x_38, f_1: x_40, f_2: x_42 };
t_44 = x_43;
t_46 = 0u64;
t_47 = (a2.len() as u64);
'l_L_48: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = a2[__nm_ix(t_46)].clone();
t_49 = t_45.f_0.clone();
t_50 = t_49.f_0.clone();
t_51 = t_4.f_0.clone();
t_52 = k_strata_types_SegmentId_eq_70eafeff_u(t_50, t_51);
if (t_52) != 0 {
t_53 = t_45.f_1.clone();
t_54 = t_44.f_0.clone();
t_55 = t_44.f_1.clone();
t_56 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_57 = Big::S(0i64);
t_58 = Tstd_Tuple5_6d2c9438 { f_0: t_54, f_1: t_55, f_2: t_56, f_3: 0u8, f_4: t_57 };
t_59 = t_58;
t_61 = 0u64;
t_62 = (t_53.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = t_53[__nm_ix(t_61)].clone();
t_64 = t_59.f_3.clone();
if (t_64) != 0 {
t_65 = t_59.f_0.clone();
t_66 = t_59.f_1.clone();
t_67 = t_59.f_2.clone();
t_68 = t_59.f_3.clone();
t_69 = t_59.f_4.clone();
r_123 = Tstd_Tuple5_6d2c9438 { f_0: t_65, f_1: t_66, f_2: t_67, f_3: t_68, f_4: t_69 };
} else {
t_70 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_71 = t_59.f_0.clone();
t_72 = k_std_set_size_fe7323d7(t_71);
t_73 = __nm_ble(t_70, t_72);
t_74 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_75 = t_59.f_4.clone();
t_76 = __nm_ble(t_74, t_75);
t_77 = ((t_73) | (t_76));
if (t_77) != 0 {
t_78 = t_59.f_0.clone();
t_79 = t_59.f_1.clone();
t_80 = t_59.f_2.clone();
t_81 = t_59.f_4.clone();
r_122 = Tstd_Tuple5_6d2c9438 { f_0: t_78, f_1: t_79, f_2: t_80, f_3: 1u8, f_4: t_81 };
} else {
t_82 = t_60.f_0.clone();
x_83 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_82)) };
t_84 = t_59.f_4.clone();
t_85 = Big::S(1i64);
x_86 = __nm_badd(t_84, t_85);
t_87 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_88 = k_std_Tuple2_cmp_5f72b2af(t_87);
t_89 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_90 = (&*(t_88))(t_89);
t_91 = t_60.f_1.clone();
t_92 = t_60.f_0.clone();
t_93 = Tstd_Tuple2_da862ef4 { f_0: t_91, f_1: t_92 };
t_94 = k_std_map_get_b9492ba8_u(t_90, a3.clone(), t_93);
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_96 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_60.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_95 = __f0.clone();
r_96 = v_95;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_96;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_97 = t_59.f_0.clone();
t_98 = t_59.f_1.clone();
r_121 = Tstd_Tuple5_6d2c9438 { f_0: t_97, f_1: t_98, f_2: x_83, f_3: 0u8, f_4: x_86 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_99 = __f0.clone();
t_100 = t_4.f_9.clone();
t_101 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_99, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_102 = t_59.f_0.clone();
t_103 = t_59.f_1.clone();
r_120 = Tstd_Tuple5_6d2c9438 { f_0: t_102, f_1: t_103, f_2: x_83, f_3: 0u8, f_4: x_86 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_104 = __f0.clone();
t_105 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_106 = t_59.f_0.clone();
t_107 = k_std_set_has_f7dc0dff_u(t_105, t_106, v_104.clone());
if (t_107) != 0 {
t_108 = t_59.f_0.clone();
t_109 = t_59.f_1.clone();
r_119 = Tstd_Tuple5_6d2c9438 { f_0: t_108, f_1: t_109, f_2: x_83, f_3: 0u8, f_4: x_86 };
} else {
t_110 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_111 = t_59.f_0.clone();
t_112 = k_std_set_insert_76d61f50_u(t_110, t_111, v_104.clone());
t_113 = t_59.f_1.clone();
t_114 = t_4.f_0.clone();
t_115 = t_60.f_0.clone();
t_116 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_115)) };
t_117 = Tstrata_kernel_segments_Target { f_0: t_114, f_1: v_104, f_2: t_116 };
t_118 = { let mut __t = t_113; let __v = t_117; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_119 = Tstd_Tuple5_6d2c9438 { f_0: t_112, f_1: t_118, f_2: x_83, f_3: 0u8, f_4: x_86 };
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
r_122 = r_121;
}
r_123 = r_122;
}
t_59 = r_123;
t_61 = (t_61).wrapping_add(1u64);
}
x_124 = t_59;
t_125 = x_124.f_0.clone();
t_126 = x_124.f_1.clone();
t_127 = x_124.f_3.clone();
if (t_127) != 0 {
t_128 = t_44.f_2.clone();
t_129 = t_4.f_0.clone();
t_130 = t_49.f_2.clone();
t_131 = t_49.f_3.clone();
t_132 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_130, t_131)) };
t_133 = t_4.f_4.clone();
t_134 = x_124.f_2.clone();
t_135 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_136 = Tstrata_kernel_segments_Batch { f_0: t_129, f_1: t_132, f_2: t_133, f_3: t_134, f_4: t_135, f_5: a4, f_6: a5.clone() };
r_137 = { let mut __t = t_128; let __v = t_136; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_137 = t_44.f_2.clone();
}
r_138 = Tstd_Tuple3_ac63af33 { f_0: t_125, f_1: t_126, f_2: r_137 };
} else {
r_138 = t_44;
}
t_44 = r_138;
t_46 = (t_46).wrapping_add(1u64);
}
t_139 = t_44.f_1.clone();
t_140 = t_44.f_2.clone();
t_3 = Tstd_Tuple2_9fae6ad9 { f_0: t_139, f_1: t_140 };
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_l_32(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1.clone();
}

pub fn k_strata_kernel_segments_targets_99f1badf_u_l_8(mut cp_10: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_9 = a0.f_0.clone();
return k_strata_types_SegmentId_eq_70eafeff_u(t_9, cp_10);
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_kernel_segments_Reads, mut a4: Tstrata_types_PrincipalId, mut a5: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_0: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_1: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_2: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_4: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_5: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_8: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_9: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_10: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_11: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_12: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_20: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_21: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_24: u8 = 0u8;
let mut t_25: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_26: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_27: u8 = 0u8;
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_33: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_43: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_46: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_1 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_2 = k_strata_kernel_intent_DomainError_new_996df661_u(t_1, Arc::<str>::from("no such tenant"));
r_46 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_2)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
t_4 = a0.f_2.clone();
x_5 = Tstrata_kernel_rules_Lookup { f_0: v_3, f_1: t_4 };
t_6 = a2.f_0.clone();
t_7 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_8 = Tstrata_kernel_segments_Target { f_0: t_6, f_1: a4.clone(), f_2: t_7 };
t_9 = k_strata_kernel_segments_locate_b6f1ef24_u(a2.clone(), x_5.clone(), x_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_10 = __f0.clone();
{ let __nm_s = v_10;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_11 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_12 = a2.f_2.clone();
t_13 = t_12.f_0.clone();
t_14 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_13));
t_15 = __nm_cat(&*(t_14), &*(Arc::<str>::from(" record of ")));
t_16 = a4.f_0.clone();
t_17 = __nm_cat(&*(t_15), &*(t_16));
t_18 = __nm_cat(&*(t_17), &*(Arc::<str>::from(" that the caller may read")));
t_19 = k_strata_kernel_intent_DomainError_new_996df661_u(t_11, t_18);
r_43 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_19)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_20 = __f0.clone();
t_21 = k_strata_kernel_read_visible_in_a16c2a52_u(x_5, a1, v_20.clone(), a5.clone());
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_22 = __f0.clone();
r_24 = v_22;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_23 = __f0.clone();
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_24) != 0 {
t_25 = k_strata_kernel_segments_evaluate_4531040b_u(a2.clone(), a0, v_20, a4, a5);
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_0.clone();
t_28 = a2.f_2.clone();
t_29 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(a3, t_28);
t_30 = Tstrata_types_SegmentTestResult { f_0: t_27, f_1: t_29 };
r_32 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_30)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_31 = __f0.clone();
r_32 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_32;
} else {
t_33 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_34 = a2.f_2.clone();
t_35 = t_34.f_0.clone();
t_36 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_35));
t_37 = __nm_cat(&*(t_36), &*(Arc::<str>::from(" record of ")));
t_38 = a4.f_0.clone();
t_39 = __nm_cat(&*(t_37), &*(t_38));
t_40 = __nm_cat(&*(t_39), &*(Arc::<str>::from(" that the caller may read")));
t_41 = k_strata_kernel_intent_DomainError_new_996df661_u(t_33, t_40);
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_41)) };
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_44)) };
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
return r_46;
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

