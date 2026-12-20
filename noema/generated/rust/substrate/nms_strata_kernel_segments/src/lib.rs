#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_char_cyc_5::*;
use nms_std_cmp::*;
use nms_std_crypto::*;
use nms_std_eq::*;
use nms_std_int::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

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
pub struct Tstrata_kernel_segments_Analysis {
pub f_0: Tstrata_kernel_segments_Reads,
pub f_1: u8,
}

impl Tstrata_kernel_segments_Analysis {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Analysis { f_0: Tstrata_kernel_segments_Reads { f_0: Tstd_Set_9f8c6afd { f_0: Arc::new(Vec::new()) }, f_1: 0u8, f_2: Tstd_Map_2a33b0c7 { f_0: Arc::new(Vec::new()) }, f_3: 0u8, f_4: 0u8, f_5: Big::default() }, f_1: 0u8 } }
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

pub fn k_strata_kernel_segments_MAX_HOPS_e209aa89(mut a0: u8) -> Big {
return Big::S(2i64);
}

pub fn k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(mut a0: u8) -> Big {
return Big::S(200i64);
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

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-define");
}

pub fn k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("segments-read");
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

