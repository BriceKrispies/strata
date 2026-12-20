#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char::*;
use nmk_std_cmp::*;
use nmk_std_crypto::*;
use nmk_std_eq::*;
use nmk_std_int::*;
use nmk_std_set::*;
use nmk_std_str_cyc_1::*;
use nmk_std_str_cyc_2::*;
use nmk_std_str_cyc_3::*;
use nmk_std_str_cyc_4::*;
use nmk_std_utf8::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_expr_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_schema::*;
use nmk_strata_kernel_scoped::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;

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
pub struct Tstd_Tuple2_624422cf {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_kernel_segments_Segment,
}

impl Tstd_Tuple2_624422cf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_624422cf { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_Segment { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::<str>::from("") }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: 0u64, f_5: 0u8, f_6: 0u8, f_7: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_8: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_9: Tstrata_types_FieldId { f_0: Arc::<str>::from("") }, f_10: 0u8, f_11: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_12: 0u64, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } } }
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
pub struct Tstd_Tuple2_ad799d75 {
pub f_0: Arc<Vec<Tstrata_kernel_segments_Target>>,
pub f_1: Tstrata_kernel_segments_BatchChange,
}

impl Tstd_Tuple2_ad799d75 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_ad799d75 { f_0: Arc::new(Vec::new()), f_1: Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(Tstrata_kernel_segments_Batch { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::<str>::from("") } }, f_1: Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) }, f_2: 0u64, f_3: Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) }, f_4: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_5: 0u64, f_6: Tstrata_types_Timestamp { f_0: 0i64 } })) } } }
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

pub fn k_std_fst_dbe8a887(mut a0: Tstd_Tuple2_1bd63e95) -> Tstd_Tuple2_c10e9fdf {
return a0.f_0.clone();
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

pub fn k_strata_kernel_segments_Referencing_need_ca28391b(mut a0: Tstrata_kernel_segments_Referencing) -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = a0.f_1.clone();
t_1 = a0.f_2.clone();
t_2 = a0.f_3.clone();
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(t_2)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_0, t_1, t_3)) };
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-define");
}

pub fn k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-read-own");
}

pub fn k_strata_kernel_segments_SegmentTables_cat_670e44e8(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
let mut t_0: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
t_0 = a0.f_0.clone();
return k_std_map_values_488a60e1(t_0);
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_0(mut cp_47: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>> {
return { let __c0 = cp_47; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_1(mut cp_45: Tstrata_kernel_segments_SegmentTables, mut cp_46: Tstrata_types_SegmentId, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>> {
return { let __c0 = cp_45; let __c1 = cp_46; let __c2 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstrata_kernel_segments_Wake>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_2(mut cp_3: Tstrata_kernel_segments_SegmentTables, mut cp_18: Tstrata_types_SegmentId, mut cp_21: Tstrata_types_Timestamp, mut a0: Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>);
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>>);
let mut t_6: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c10e9fdf| -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>);
let mut t_8: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_9: Arc<Vec<Tstd_Tuple2_c7fbaf3f>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_c7fbaf3f = Tstd_Tuple2_c7fbaf3f::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_22: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_27: Tstd_Tuple2_c10e9fdf = Tstd_Tuple2_c10e9fdf::__nm_zero();
let mut t_28: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_30: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_31: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_32: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
let mut r_33: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_34: Tstd_Map_ea03e5d9 = Tstd_Map_ea03e5d9::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_38: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_39: u64 = 0u64;
let mut t_40: u64 = 0u64;
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut r_44: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
t_4 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering> { k_strata_types_Timestamp_cmp_e930263a(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>) };
t_5 = k_std_Tuple2_cmp_96cdc9bb(t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_7 = (&*(t_5))(t_6);
t_8 = cp_3.f_2.clone();
t_9 = k_std_map_entries_3d9ce219(t_8);
t_10 = Arc::new(Vec::<Tstd_Tuple2_1bd63e95>::new());
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_9.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_9[__nm_ix(t_13)].clone();
t_16 = t_12.f_0.clone();
t_17 = t_16.f_0.clone();
t_19 = k_strata_types_SegmentId_eq_70eafeff_u(t_17, cp_18.clone());
t_20 = t_12.f_1.clone();
t_22 = k_strata_types_Timestamp_cmp_e930263a_u(t_20, cp_21.clone());
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_23 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_23 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_23 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_24 = ((t_19) & (r_23));
if (t_24) != 0 {
t_25 = t_12.f_1.clone();
t_26 = t_16.f_1.clone();
t_27 = Tstd_Tuple2_c10e9fdf { f_0: t_25, f_1: t_26 };
t_28 = t_16.f_0.clone();
t_29 = t_16.f_1.clone();
t_30 = t_12.f_1.clone();
t_31 = Tstrata_kernel_segments_Wake { f_0: t_28, f_1: t_29, f_2: t_30 };
t_32 = Tstd_Tuple2_1bd63e95 { f_0: t_27, f_1: t_31 };
r_33 = { let mut __t = t_11; let __v = t_32; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_33 = t_11;
}
t_11 = r_33;
t_13 = (t_13).wrapping_add(1u64);
}
t_34 = k_std_map_of_entries_25392e16_u(t_7, t_11);
t_35 = k_std_map_values_e28ff545(t_34);
t_36 = Arc::new(Vec::<Tstrata_kernel_segments_Wake>::new());
t_37 = t_36;
t_39 = 0u64;
t_40 = (t_35.len() as u64);
'l_L_41: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = t_35[__nm_ix(t_39)].clone();
t_42 = __nm_bofu((((t_37.len() as u64)) as u128));
t_43 = __nm_blt(t_42, a0.clone());
if (t_43) != 0 {
r_44 = { let mut __t = t_37; let __v = t_38; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_44 = t_37;
}
t_37 = r_44;
t_39 = (t_39).wrapping_add(1u64);
}
return t_37;
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_SegmentId, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>);
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>>);
let mut t_2: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_c10e9fdf| -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_5: Arc<Vec<Tstd_Tuple2_c7fbaf3f>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_8: Tstd_Tuple2_c7fbaf3f = Tstd_Tuple2_c7fbaf3f::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_16: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_21: Tstd_Tuple2_c10e9fdf = Tstd_Tuple2_c10e9fdf::__nm_zero();
let mut t_22: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_24: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_25: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_26: Tstd_Tuple2_1bd63e95 = Tstd_Tuple2_1bd63e95::__nm_zero();
let mut r_27: Arc<Vec<Tstd_Tuple2_1bd63e95>> = Arc::new(Vec::new());
let mut t_28: Tstd_Map_ea03e5d9 = Tstd_Map_ea03e5d9::__nm_zero();
let mut t_29: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
let mut t_32: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut r_38: Arc<Vec<Tstrata_kernel_segments_Wake>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering> { k_strata_types_Timestamp_cmp_e930263a(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_96cdc9bb(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = a0.f_2.clone();
t_5 = k_std_map_entries_3d9ce219(t_4);
t_6 = Arc::new(Vec::<Tstd_Tuple2_1bd63e95>::new());
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = t_8.f_0.clone();
t_13 = t_12.f_0.clone();
t_14 = k_strata_types_SegmentId_eq_70eafeff_u(t_13, a1.clone());
t_15 = t_8.f_1.clone();
t_16 = k_strata_types_Timestamp_cmp_e930263a_u(t_15, a2.clone());
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_17 = 1u8;
}
__nm_Tstd_Ordering::C1 => {
r_17 = 1u8;
}
__nm_Tstd_Ordering::C2 => {
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_18 = ((t_14) & (r_17));
if (t_18) != 0 {
t_19 = t_8.f_1.clone();
t_20 = t_12.f_1.clone();
t_21 = Tstd_Tuple2_c10e9fdf { f_0: t_19, f_1: t_20 };
t_22 = t_12.f_0.clone();
t_23 = t_12.f_1.clone();
t_24 = t_8.f_1.clone();
t_25 = Tstrata_kernel_segments_Wake { f_0: t_22, f_1: t_23, f_2: t_24 };
t_26 = Tstd_Tuple2_1bd63e95 { f_0: t_21, f_1: t_25 };
r_27 = { let mut __t = t_7; let __v = t_26; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_27 = t_7;
}
t_7 = r_27;
t_9 = (t_9).wrapping_add(1u64);
}
t_28 = k_std_map_of_entries_25392e16_u(t_3, t_7);
t_29 = k_std_map_values_e28ff545(t_28);
t_30 = Arc::new(Vec::<Tstrata_kernel_segments_Wake>::new());
t_31 = t_30;
t_33 = 0u64;
t_34 = (t_29.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_29[__nm_ix(t_33)].clone();
t_36 = __nm_bofu((((t_31.len() as u64)) as u128));
t_37 = __nm_blt(t_36, a3.clone());
if (t_37) != 0 {
r_38 = { let mut __t = t_31; let __v = t_32; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_38 = t_31;
}
t_31 = r_38;
t_33 = (t_33).wrapping_add(1u64);
}
return t_31;
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<Vec<Tstrata_kernel_segments_Membership>> { k_strata_kernel_segments_SegmentTables_mem_74f366df_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_5: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut t_6: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
t_5 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_SegmentTables_mem_74f366df_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_6 = cp_1.f_1.clone();
t_7 = k_std_map_values_6e76d91f(t_6);
return k_std_array_filter_3cda37ee_u(t_5, t_7);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_l_2(mut cp_4: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_3: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_3 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_3, cp_4);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_3: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>);
let mut t_4: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_SegmentTables_mem_74f366df_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_4 = a0.f_1.clone();
t_5 = k_std_map_values_6e76d91f(t_4);
return k_std_array_filter_3cda37ee_u(t_3, t_5);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_u_l_0(mut cp_2: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
let mut t_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
t_1 = a0.f_1.clone();
return k_strata_types_PrincipalId_eq_f32e258b_u(t_1, cp_2);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_0(mut cp_30: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>> {
return { let __c0 = cp_30; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_1e1b3699| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_1(mut cp_28: Tstrata_kernel_segments_SegmentTables, mut cp_29: Tstrata_types_SegmentId, mut a0: Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> {
return { let __c0 = cp_28; let __c1 = cp_29; let __c2 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstrata_kernel_segments_Membership>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_2(mut cp_3: Tstrata_kernel_segments_SegmentTables, mut cp_14: Tstrata_types_SegmentId, mut cp_16: Tstd_Option_1e1b3699, mut a0: Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_4: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_5: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_8: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: u8 = 0u8;
let mut v_17: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_18: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_19: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_27: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
t_4 = cp_3.f_1.clone();
t_5 = k_std_map_entries_b132876b(t_4);
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.SegmentTables.members_after");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = t_8.f_0.clone();
t_13 = t_12.f_0.clone();
t_15 = k_strata_types_SegmentId_eq_70eafeff_u(t_13, cp_14.clone());
{ let __nm_s = cp_16.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_21 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_17 = __f0.clone();
t_18 = t_12.f_1.clone();
t_19 = k_strata_types_PrincipalId_cmp_9022100c_u(t_18, v_17);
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
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
t_22 = __nm_bofu((((t_7.len() as u64)) as u128));
t_23 = __nm_blt(t_22, a0.clone());
t_24 = ((r_21) & (t_23));
t_25 = ((t_15) & (t_24));
if (t_25) != 0 {
t_26 = t_8.f_1.clone();
r_27 = { let mut __t = t_7; let __v = t_26; __nm_push("strata.kernel.segments.SegmentTables.members_after", &mut __t, __v); __t };
} else {
r_27 = t_7;
}
t_7 = r_27;
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_SegmentId, mut a2: Tstd_Option_1e1b3699, mut a3: Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_0: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_e9b0dce8 = Tstd_Tuple2_e9b0dce8::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_10: u8 = 0u8;
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_12: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_13: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut t_20: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_21: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
t_0 = a0.f_1.clone();
t_1 = k_std_map_entries_b132876b(t_0);
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.SegmentTables.members_after");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = t_4.f_0.clone();
t_9 = t_8.f_0.clone();
t_10 = k_strata_types_SegmentId_eq_70eafeff_u(t_9, a1.clone());
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_15 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_11 = __f0.clone();
t_12 = t_8.f_1.clone();
t_13 = k_strata_types_PrincipalId_cmp_9022100c_u(t_12, v_11);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Ordering::C1 => {
r_14 = 0u8;
}
__nm_Tstd_Ordering::C2 => {
r_14 = 1u8;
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
t_16 = __nm_bofu((((t_3.len() as u64)) as u128));
t_17 = __nm_blt(t_16, a3.clone());
t_18 = ((r_15) & (t_17));
t_19 = ((t_10) & (t_18));
if (t_19) != 0 {
t_20 = t_4.f_1.clone();
r_21 = { let mut __t = t_3; let __v = t_20; __nm_push("strata.kernel.segments.SegmentTables.members_after", &mut __t, __v); __t };
} else {
r_21 = t_3;
}
t_3 = r_21;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_kernel_segments_SegmentWrite_is_e_7d350312(mut a0: Tstrata_kernel_segments_SegmentWrite) -> u8 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: u8 = 0u8;
let mut t_8: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: u8 = 0u8;
let mut t_28: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u8 = 0u8;
let mut t_36: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_40: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut v_41: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: u8 = 0u8;
let mut t_51: u8 = 0u8;
t_0 = a0.f_1.clone();
t_1 = __nm_bofu((((t_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
t_4 = a0.f_2.clone();
t_5 = __nm_bofu((((t_4.len() as u64)) as u128));
t_6 = Big::S(0i64);
t_7 = __nm_beq(t_5, t_6);
t_8 = a0.f_3.clone();
t_9 = __nm_bofu((((t_8.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
t_12 = a0.f_4.clone();
t_13 = __nm_bofu((((t_12.len() as u64)) as u128));
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
t_16 = a0.f_5.clone();
t_17 = __nm_bofu((((t_16.len() as u64)) as u128));
t_18 = Big::S(0i64);
t_19 = __nm_beq(t_17, t_18);
t_20 = a0.f_6.clone();
t_21 = __nm_bofu((((t_20.len() as u64)) as u128));
t_22 = Big::S(0i64);
t_23 = __nm_beq(t_21, t_22);
t_24 = a0.f_7.clone();
t_25 = __nm_bofu((((t_24.len() as u64)) as u128));
t_26 = Big::S(0i64);
t_27 = __nm_beq(t_25, t_26);
t_28 = a0.f_8.clone();
t_29 = __nm_bofu((((t_28.len() as u64)) as u128));
t_30 = Big::S(0i64);
t_31 = __nm_beq(t_29, t_30);
t_32 = a0.f_9.clone();
t_33 = __nm_bofu((((t_32.len() as u64)) as u128));
t_34 = Big::S(0i64);
t_35 = __nm_beq(t_33, t_34);
t_36 = a0.f_10.clone();
t_37 = __nm_bofu((((t_36.len() as u64)) as u128));
t_38 = Big::S(0i64);
t_39 = __nm_beq(t_37, t_38);
t_40 = a0.f_11.clone();
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_42 = 1u8;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_41 = __f0.clone();
r_42 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_43 = ((t_39) & (r_42));
t_44 = ((t_35) & (t_43));
t_45 = ((t_31) & (t_44));
t_46 = ((t_27) & (t_45));
t_47 = ((t_23) & (t_46));
t_48 = ((t_19) & (t_47));
t_49 = ((t_15) & (t_48));
t_50 = ((t_11) & (t_49));
t_51 = ((t_7) & (t_50));
return ((t_3) & (t_51));
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4(mut a0: Tstrata_kernel_segments_SegmentWrite) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite>) };
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_l_0(mut cp_1: Tstrata_kernel_segments_SegmentWrite, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_2: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_c648422f>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_5: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_6: Tstd_Tuple2_c648422f = Tstd_Tuple2_c648422f::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_11: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_14: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_16: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_46: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_47: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut v_48: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_49: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_2 = a0.f_0.clone();
t_3 = k_std_map_entries_3845c0df(t_2);
t_4 = cp_1.f_0.clone();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.SegmentWrite.merge");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_11 = t_6.f_0.clone();
t_12 = k_std_map_has_44c3bb35_u(t_10, t_5.clone(), t_11);
if (t_12) != 0 {
r_16 = t_5;
} else {
t_13 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_14 = t_6.f_0.clone();
t_15 = t_6.f_1.clone();
r_16 = k_std_map_insert_7ddb8aa8_u(t_13, t_5, t_14, t_15);
}
t_5 = r_16;
t_7 = (t_7).wrapping_add(1u64);
}
t_17 = cp_1.f_1.clone();
t_18 = a0.f_1.clone();
t_19 = k_std_array_concat_214f5834_u(t_17, t_18);
t_20 = cp_1.f_2.clone();
t_21 = a0.f_2.clone();
t_22 = k_std_array_concat_7cbc7642_u(t_20, t_21);
t_23 = cp_1.f_3.clone();
t_24 = a0.f_3.clone();
t_25 = k_std_array_concat_3b74f0db_u(t_23, t_24);
t_26 = cp_1.f_4.clone();
t_27 = a0.f_4.clone();
t_28 = k_std_array_concat_9449527d_u(t_26, t_27);
t_29 = cp_1.f_5.clone();
t_30 = a0.f_5.clone();
t_31 = k_std_array_concat_128e5b09_u(t_29, t_30);
t_32 = cp_1.f_6.clone();
t_33 = a0.f_6.clone();
t_34 = k_std_array_concat_ecc93a56_u(t_32, t_33);
t_35 = cp_1.f_7.clone();
t_36 = a0.f_7.clone();
t_37 = k_std_array_concat_9449527d_u(t_35, t_36);
t_38 = cp_1.f_8.clone();
t_39 = a0.f_8.clone();
t_40 = k_std_array_concat_61b16e83_u(t_38, t_39);
t_41 = cp_1.f_9.clone();
t_42 = a0.f_9.clone();
t_43 = k_std_array_concat_14a561e9_u(t_41, t_42);
t_44 = cp_1.f_10.clone();
t_45 = a0.f_10.clone();
t_46 = k_std_array_concat_3298c26e_u(t_44, t_45);
t_47 = a0.f_11.clone();
{ let __nm_s = t_47;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_49 = cp_1.f_11.clone();
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_48 = __f0.clone();
r_49 = a0.f_11.clone();
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_segments_SegmentWrite { f_0: t_5, f_1: t_19, f_2: t_22, f_3: t_25, f_4: t_28, f_5: t_31, f_6: t_34, f_7: t_37, f_8: t_40, f_9: t_43, f_10: t_46, f_11: r_49 };
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_u(mut a0: Tstrata_kernel_segments_SegmentWrite, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_c648422f>> = Arc::new(Vec::new());
let mut t_2: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_3: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_4: Tstd_Tuple2_c648422f = Tstd_Tuple2_c648422f::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_9: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut r_14: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_20: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_21: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_22: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_43: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_45: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut v_46: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_47: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = k_std_map_entries_3845c0df(t_0);
t_2 = a0.f_0.clone();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.SegmentWrite.merge");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_9 = t_4.f_0.clone();
t_10 = k_std_map_has_44c3bb35_u(t_8, t_3.clone(), t_9);
if (t_10) != 0 {
r_14 = t_3;
} else {
t_11 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_12 = t_4.f_0.clone();
t_13 = t_4.f_1.clone();
r_14 = k_std_map_insert_7ddb8aa8_u(t_11, t_3, t_12, t_13);
}
t_3 = r_14;
t_5 = (t_5).wrapping_add(1u64);
}
t_15 = a0.f_1.clone();
t_16 = a1.f_1.clone();
t_17 = k_std_array_concat_214f5834_u(t_15, t_16);
t_18 = a0.f_2.clone();
t_19 = a1.f_2.clone();
t_20 = k_std_array_concat_7cbc7642_u(t_18, t_19);
t_21 = a0.f_3.clone();
t_22 = a1.f_3.clone();
t_23 = k_std_array_concat_3b74f0db_u(t_21, t_22);
t_24 = a0.f_4.clone();
t_25 = a1.f_4.clone();
t_26 = k_std_array_concat_9449527d_u(t_24, t_25);
t_27 = a0.f_5.clone();
t_28 = a1.f_5.clone();
t_29 = k_std_array_concat_128e5b09_u(t_27, t_28);
t_30 = a0.f_6.clone();
t_31 = a1.f_6.clone();
t_32 = k_std_array_concat_ecc93a56_u(t_30, t_31);
t_33 = a0.f_7.clone();
t_34 = a1.f_7.clone();
t_35 = k_std_array_concat_9449527d_u(t_33, t_34);
t_36 = a0.f_8.clone();
t_37 = a1.f_8.clone();
t_38 = k_std_array_concat_61b16e83_u(t_36, t_37);
t_39 = a0.f_9.clone();
t_40 = a1.f_9.clone();
t_41 = k_std_array_concat_14a561e9_u(t_39, t_40);
t_42 = a0.f_10.clone();
t_43 = a1.f_10.clone();
t_44 = k_std_array_concat_3298c26e_u(t_42, t_43);
t_45 = a1.f_11.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_47 = a0.f_11.clone();
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_46 = __f0.clone();
r_47 = a1.f_11.clone();
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_segments_SegmentWrite { f_0: t_3, f_1: t_17, f_2: t_20, f_3: t_23, f_4: t_26, f_5: t_29, f_6: t_32, f_7: t_35, f_8: t_38, f_9: t_41, f_10: t_44, f_11: r_47 };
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

pub fn k_strata_kernel_segments_remove_68458c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> { k_strata_kernel_segments_remove_68458c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_0(mut cp_50: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> {
return { let __c0 = cp_50; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> { k_strata_kernel_segments_remove_68458c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_1(mut cp_48: Tstrata_types_TenantState, mut cp_49: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> {
return { let __c0 = cp_48; let __c1 = cp_49; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_f114a8ef { k_strata_kernel_segments_remove_68458c0f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_10: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_18: Tstrata_types_SegmentId, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_4: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_8: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_9: u8 = 0u8;
let mut t_11: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_12: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_13: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_14: u64 = 0u64;
let mut t_15: u64 = 0u64;
let mut t_17: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_19: u8 = 0u8;
let mut r_20: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_21: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_22: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut t_23: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_24: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_31: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_43: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_44: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut r_45: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
let mut v_46: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_47: Tstrata_types_Result_f114a8ef = Tstrata_types_Result_f114a8ef::__nm_zero();
t_4 = a0.f_1.clone();
t_5 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_6 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_7 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3, t_4, t_5, t_6);
t_8 = t_7.f_0.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_9 = __f0.clone();
t_11 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
t_12 = t_11;
t_14 = 0u64;
t_15 = (cp_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.segments.remove");
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = cp_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_17 = t_13.f_0.clone();
t_19 = k_strata_types_SegmentId_eq_70eafeff_u(t_17, cp_18.clone());
if (t_19) != 0 {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_13)) };
} else {
r_20 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) };
}
r_22 = r_20;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_21 = __f0.clone();
r_22 = t_12;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_22;
t_14 = (t_14).wrapping_add(1u64);
}
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
t_23 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_24 = cp_18.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = __nm_cat(&*(Arc::<str>::from("no segment ")), &*(t_25));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_23, t_26);
r_45 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_27)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_4.clone();
t_30 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_29)) };
t_31 = k_std_map_singleton_ba3275ef_u(cp_18.clone(), t_30);
t_32 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_33 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_34 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_35 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_36 = { let mut __t = t_35; let __v = cp_18; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_37 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_38 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_39 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_40 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_41 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_42 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_43 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_44 = Tstrata_kernel_segments_SegmentWrite { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: t_36, f_5: t_37, f_6: t_38, f_7: t_39, f_8: t_40, f_9: t_41, f_10: t_42, f_11: t_43 };
r_45 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_46 = __f0.clone();
r_47 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_46)) };
}
_ => {
__nm_trap();
}
}
}
return r_47;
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

pub fn k_strata_kernel_segments_skip_refresh_01351cbc(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_skip_refresh_01351cbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite>) };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_2: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_14: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_15: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_2 = k_std_map_empty_07528fba();
t_3 = Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
t_4 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_6 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_9 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_10 = Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
t_11 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_12 = Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
t_13 = cp_1.f_0.clone();
t_14 = Tstd_Tuple2_34d9bee5 { f_0: t_13, f_1: a0 };
t_15 = { let mut __t = t_12; let __v = t_14; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_16 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
return Tstrata_kernel_segments_SegmentWrite { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_15, f_11: t_16 };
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

pub fn k_strata_kernel_segments_start_refresh_5da8e833(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Batch>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> { k_strata_kernel_segments_start_refresh_5da8e833_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_0(mut cp_28: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> {
return { let __c0 = cp_28; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_c96297e8 { k_strata_kernel_segments_start_refresh_5da8e833_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_17: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Batch| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>);
let mut x_18: u8 = 0u8;
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: u8 = 0u8;
let mut r_21: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_22: u64 = 0u64;
let mut t_23: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_24: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_25: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_26: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
let mut r_27: Tstd_Option_c96297e8 = Tstd_Option_c96297e8::__nm_zero();
t_3 = cp_2.f_5.clone();
t_4 = ((t_3) ^ (1u8));
if (t_4) != 0 {
r_27 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_16 = { let __c0 = cp_2.f_0.clone(); let __c1 = cp_2.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_l_5(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_18 = k_std_array_any_a50ee0a0_u(t_16, cp_17);
if (x_18) != 0 {
r_26 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) };
} else {
t_19 = cp_2.f_0.clone();
t_20 = cp_2.f_6.clone();
if (t_20) != 0 {
r_21 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) };
} else {
r_21 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}
t_22 = cp_2.f_4.clone();
t_23 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_24 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) };
t_25 = Tstrata_kernel_segments_Batch { f_0: t_19, f_1: r_21, f_2: t_22, f_3: t_23, f_4: t_24, f_5: 0u64, f_6: a0 };
r_26 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_25)) };
}
r_27 = r_26;
}
return r_27;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_5(mut cp_7: Tstrata_types_SegmentId, mut cp_10: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_8: u8 = 0u8;
let mut t_9: u64 = 0u64;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_14: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_15: u8 = 0u8;
t_6 = a0.f_0.clone();
t_8 = k_strata_types_SegmentId_eq_70eafeff_u(t_6, cp_7);
t_9 = a0.f_2.clone();
t_11 = (((t_9) == (cp_10)) as u8);
t_12 = ((t_8) & (t_11));
t_13 = a0.f_1.clone();
t_14 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_15 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(t_13, t_14);
return ((t_12) & (t_15));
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

