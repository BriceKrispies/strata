#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nma_rt::*;
use nma_std::*;
use nma_std_array::*;
use nma_std_cmp::*;
use nma_std_eq::*;
use nma_std_set::*;
use nma_strata_types::*;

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

