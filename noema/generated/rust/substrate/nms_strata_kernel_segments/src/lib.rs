#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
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
pub f_1: Arc<Vec<Arc<String>>>,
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
pub f_1: Arc<String>,
pub f_2: Tstrata_types_ObjectTypeId,
pub f_3: Tstrata_types_Expr,
pub f_4: Tstd_Option_e029f5cd,
pub f_5: Tstrata_types_FieldId,
pub f_6: u8,
}

impl Tstrata_kernel_segments_Definition {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Definition { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Arc::new(String::new()), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_5: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_6: 0u8 } }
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
pub f_1: Arc<String>,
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
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Segment { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Arc::new(String::new()), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: 0u64, f_5: 0u8, f_6: 0u8, f_7: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_8: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) }, f_9: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_10: 0u8, f_11: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_12: 0u64, f_13: Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_SegmentEvent {
pub f_0: Tstrata_types_TenantId,
pub f_1: Tstrata_types_Timestamp,
pub f_2: Tstrata_types_Principal,
pub f_3: Arc<String>,
pub f_4: Tstrata_types_SegmentMembershipEvent,
}

impl Tstrata_kernel_segments_SegmentEvent {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_SegmentEvent { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Tstrata_types_Timestamp { f_0: 0i64 }, f_2: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_3: Arc::new(String::new()), f_4: Tstrata_types_SegmentMembershipEvent { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_2: Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) }, f_3: Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) }, f_4: 0u64, f_5: Tstrata_types_StateRevision { f_0: 0u64 }, f_6: 0u64 } } }
}

#[derive(Clone)]
pub struct Tstrata_kernel_segments_Target {
pub f_0: Tstrata_types_SegmentId,
pub f_1: Tstrata_types_PrincipalId,
pub f_2: Tstrata_kernel_segments_Locate,
}

impl Tstrata_kernel_segments_Target {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_kernel_segments_Target { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Tstrata_types_PrincipalId { f_0: Arc::new(String::new()) }, f_2: Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(Tstrata_types_RecordId { f_0: 0u64 })) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_971ee488 {
C0(Tstrata_kernel_segments_Analysis),
C1(Arc<Vec<Arc<String>>>),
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
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c4b92de2 { pub v: Arc<__nm_Tstrata_types_Result_c4b92de2> }

impl Tstrata_types_Result_c4b92de2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(Tstrata_kernel_segments_Definition { f_0: Tstrata_types_SegmentId { f_0: Tstrata_types_Uuid { f_0: Arc::new(String::new()) } }, f_1: Arc::new(String::new()), f_2: Tstrata_types_ObjectTypeId { f_0: Arc::new(String::new()) }, f_3: Tstrata_types_Expr { v: Arc::new(__nm_Tstrata_types_Expr::C0(Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C0) })) }, f_4: Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) }, f_5: Tstrata_types_FieldId { f_0: Arc::new(String::new()) }, f_6: 0u8 })) } }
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
let mut t_3: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId> = (Arc::new(|_p0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>);
let mut t_6: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9();
t_2 = { let mut __t = t_1; let __v = a1; __nm_push("strata.kernel.segments.Reads.objects", &mut __t, __v); __t };
t_3 = k_std_map_values_3b09f76e(a0.f_2);
t_5 = { (Arc::new(move |_a0: Tstd_Tuple2_b29f2922| -> Tstrata_types_ObjectTypeId { k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_l_4(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>) };
t_6 = Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.Reads.objects");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(t_3[__nm_ix(t_7)].clone()); __nm_push("strata.kernel.segments.Reads.objects", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
t_10 = k_std_array_concat_a4672ecc_u(t_2, t_6);
return k_std_set_of_array_d9fc5f50_u(t_0, t_10);
}

fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9__nm_init() -> Arc<Vec<Tstrata_types_ObjectTypeId>> {
return Arc::new(Vec::<Tstrata_types_ObjectTypeId>::new());
}

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9() -> Arc<Vec<Tstrata_types_ObjectTypeId>> { __nm_konst(12058312600115881753u64, "k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9", k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9__nm_init) }

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_l_4(mut a0: Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId {
return a0.f_0;
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<String> {
return k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b();
}

fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b__nm_init() -> Arc<String> {
return Arc::new(String::from("segments-define"));
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b() -> Arc<String> { __nm_konst(1834742089638710807u64, "k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b", k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8_k0744676b__nm_init) }

pub fn k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(mut a0: u8) -> Arc<String> {
return k_strata_kernel_segments_SEGMENTS_READ_2dac7d45_k50b06be4();
}

fn k_strata_kernel_segments_SEGMENTS_READ_2dac7d45_k50b06be4__nm_init() -> Arc<String> {
return Arc::new(String::from("segments-read"));
}

pub fn k_strata_kernel_segments_SEGMENTS_READ_2dac7d45_k50b06be4() -> Arc<String> { __nm_konst(17895552094151370857u64, "k_strata_kernel_segments_SEGMENTS_READ_2dac7d45_k50b06be4", k_strata_kernel_segments_SEGMENTS_READ_2dac7d45_k50b06be4__nm_init) }

pub fn k_strata_kernel_segments_affine_73531a67(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_55 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_10 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_11 = __f0;
v_12 = __f1;
v_13 = __f2;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_14 = __f0;
v_15 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_16 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_17 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_18 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_19 = __f0;
v_20 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_21 = __f0;
v_22 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_23 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_24 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_25 = __f0;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_26 = __f0;
v_27 = __f1;
v_28 = __f2;
v_29 = __f3;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_30 = __f0;
v_31 = __f1;
v_32 = __f2;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
{ let __nm_s = v_33;
match Arc::unwrap_or_clone(__nm_s.v) {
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
v_48 = __f0;
v_49 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_50 = __f0;
v_51 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_52 = __f0;
v_53 = __f1;
r_55 = 0u8;
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_54 = __f0;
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
let mut x_1: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_6: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_7: Big = Big::default();
let mut x_8: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Big = Big::default();
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut r_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_23: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_24: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut x_25: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_26: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_27: Tstrata_kernel_expr_TypeEnv = Tstrata_kernel_expr_TypeEnv::__nm_zero();
let mut t_28: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv = Tstrata_kernel_model_core_tenant_rule_language_TypeEnv::__nm_zero();
let mut t_29: Tstrata_types_Result_5281cd8e = Tstrata_types_Result_5281cd8e::__nm_zero();
let mut v_30: Tstrata_types_Shape = Tstrata_types_Shape::__nm_zero();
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
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<String> = Arc::new(String::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut r_56: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut r_60: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_61: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_62: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_63: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut x_64: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut x_65: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_66: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_67: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_68: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_69: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_70: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut t_75: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_76: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_80: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_87: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut v_88: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_89: Arc<String> = Arc::new(String::new());
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_95: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut x_96: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut x_97: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_98: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_99: Arc<Vec<Tstd_Tuple2_d023be05>> = Arc::new(Vec::new());
let mut t_100: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_101: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut t_102: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut t_103: Tstd_Tuple2_d023be05 = Tstd_Tuple2_d023be05::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: u64 = 0u64;
let mut t_107: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_108: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_109: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_110: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_111: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_112: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_113: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut v_114: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut v_115: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_116: u64 = 0u64;
let mut v_117: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_118: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_119: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_120: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Arc<String> = Arc::new(String::new());
let mut t_123: Arc<String> = Arc::new(String::new());
let mut t_124: Arc<String> = Arc::new(String::new());
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_127: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_128: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_129: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Arc<String> = Arc::new(String::new());
let mut t_132: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_133: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_134: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_135: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_136: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_137: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: u64 = 0u64;
let mut t_140: u64 = 0u64;
let mut t_142: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_143: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_144: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_145: u8 = 0u8;
let mut t_146: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_147: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Arc<String> = Arc::new(String::new());
let mut t_152: Arc<String> = Arc::new(String::new());
let mut t_153: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_154: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut v_155: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_162: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut x_163: Tstd_Tuple2_bf336508 = Tstd_Tuple2_bf336508::__nm_zero();
let mut t_164: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_165: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_166: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut r_167: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut r_168: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut v_169: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_170: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut x_171: Tstd_Tuple2_7237f1b6 = Tstd_Tuple2_7237f1b6::__nm_zero();
let mut t_172: Big = Big::default();
let mut t_173: Big = Big::default();
let mut t_174: u8 = 0u8;
let mut r_175: Big = Big::default();
let mut x_176: Big = Big::default();
let mut t_177: Big = Big::default();
let mut t_178: u8 = 0u8;
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Arc<String> = Arc::new(String::new());
let mut t_181: Arc<String> = Arc::new(String::new());
let mut t_182: Arc<String> = Arc::new(String::new());
let mut t_183: Arc<String> = Arc::new(String::new());
let mut t_184: Big = Big::default();
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut r_189: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_190: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_191: Big = Big::default();
let mut t_192: Big = Big::default();
let mut t_193: u8 = 0u8;
let mut t_194: u8 = 0u8;
let mut t_195: u8 = 0u8;
let mut t_196: u8 = 0u8;
let mut t_197: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_198: u8 = 0u8;
let mut t_199: u8 = 0u8;
let mut t_200: u8 = 0u8;
let mut t_201: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut r_202: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut r_203: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_2 = k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c();
t_3 = k_strata_kernel_segments_analyze_3fa0f092_u_kb83311d6();
t_4 = __nm_cat(t_3, &*{a1.f_0});
t_5 = { let mut __t = t_2; let __v = t_4; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_203 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C1(t_5)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_6 = __f0;
x_7 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a2.clone());
x_8 = k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c();
t_9 = k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(0u8);
t_10 = __nm_blt(t_9, x_7.clone());
if (t_10) != 0 {
t_11 = k_strata_kernel_segments_analyze_3fa0f092_u_k9eb3bc70();
t_12 = __nm_bdec(x_7.clone());
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = k_strata_kernel_segments_analyze_3fa0f092_u_k4e8cdb7e();
t_15 = __nm_cat(t_13, &*{t_14});
t_16 = k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(0u8);
t_17 = __nm_bdec(t_16);
t_18 = __nm_cat(t_15, &*{t_17});
t_19 = k_strata_kernel_segments_analyze_3fa0f092_u_k77b5387d();
t_20 = __nm_cat(t_18, &*{t_19});
r_21 = { let mut __t = x_8; let __v = t_20; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
} else {
r_21 = x_8;
}
x_22 = r_21;
t_23 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_24 = k_std_map_keys_ba6a3fde(a0.f_2);
x_25 = k_std_set_of_array_d69bd383_u(t_23, t_24);
t_26 = k_std_set_empty_f00da84b();
x_27 = Tstrata_kernel_expr_TypeEnv { f_0: v_6.f_2.clone(), f_1: t_26, f_2: x_25, f_3: a0.f_1.clone() };
t_28 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_27);
t_29 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2.clone(), t_28);
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
v_30 = __f0;
{ let __nm_s = v_30.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_56 = x_22;
}
__nm_Tstrata_types_Shape::C1 => {
t_31 = k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6();
t_32 = k_strata_kernel_debug_types_Shape_d236c0b5(v_30);
t_33 = __nm_cat(t_31, &*{t_32});
t_34 = k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca();
t_35 = __nm_cat(t_33, &*{t_34});
r_56 = { let mut __t = x_22; let __v = t_35; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C2 => {
t_36 = k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6();
t_37 = k_strata_kernel_debug_types_Shape_d236c0b5(v_30);
t_38 = __nm_cat(t_36, &*{t_37});
t_39 = k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca();
t_40 = __nm_cat(t_38, &*{t_39});
r_56 = { let mut __t = x_22; let __v = t_40; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C3 => {
t_41 = k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6();
t_42 = k_strata_kernel_debug_types_Shape_d236c0b5(v_30);
t_43 = __nm_cat(t_41, &*{t_42});
t_44 = k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca();
t_45 = __nm_cat(t_43, &*{t_44});
r_56 = { let mut __t = x_22; let __v = t_45; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C4 => {
t_46 = k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6();
t_47 = k_strata_kernel_debug_types_Shape_d236c0b5(v_30);
t_48 = __nm_cat(t_46, &*{t_47});
t_49 = k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca();
t_50 = __nm_cat(t_48, &*{t_49});
r_56 = { let mut __t = x_22; let __v = t_50; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C5 => {
t_51 = k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6();
t_52 = k_strata_kernel_debug_types_Shape_d236c0b5(v_30);
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca();
t_55 = __nm_cat(t_53, &*{t_54});
r_56 = { let mut __t = x_22; let __v = t_55; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
__nm_Tstrata_types_Shape::C6 => {
r_56 = x_22;
}
_ => {
__nm_trap();
}
}
}
r_60 = r_56;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
v_57 = __f0;
t_58 = k_strata_kernel_segments_analyze_3fa0f092_u_k5d9a1c78();
t_59 = __nm_cat(t_58, &*{v_57});
r_60 = { let mut __t = x_22; let __v = t_59; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_61 = r_60;
t_62 = k_std_set_empty_f00da84b();
t_63 = k_std_map_empty_a0bc9526();
x_64 = Tstrata_kernel_segments_Raw { f_0: t_62, f_1: 0u8, f_2: t_63, f_3: 0u8, f_4: 0u8 };
x_65 = k_strata_kernel_segments_walk_10df1aa9_u(a2.clone(), x_64, x_61);
t_66 = x_65.f_0.f_0.clone();
t_67 = k_std_set_elements_d9bfcab4(t_66);
t_68 = k_std_set_empty_2e508217();
t_69 = Tstd_Tuple2_bf336508 { f_0: t_68, f_1: x_65.f_1 };
t_70 = t_69;
t_72 = 0u64;
t_73 = (t_67.len() as u64);
'l_L_74: loop {
__nm_tick("strata.kernel.segments.analyze");
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = t_67[__nm_ix(t_72)].clone();
t_75 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_71.clone());
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_76 = __f0;
t_77 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_78 = k_std_map_has_e02d1ba1_u(t_77, v_6.f_2.clone(), v_76.clone());
if (t_78) != 0 {
t_79 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_80 = k_std_set_insert_7629e770_u(t_79, t_70.f_0, v_76);
r_87 = Tstd_Tuple2_bf336508 { f_0: t_80, f_1: t_70.f_1 };
} else {
t_81 = k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612();
t_82 = __nm_cat(t_81, &*{a1.f_0.clone()});
t_83 = k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04();
t_84 = __nm_cat(t_82, &*{t_83});
t_85 = __nm_cat(t_84, &*{t_71});
t_86 = { let mut __t = t_70.f_1; let __v = t_85; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_87 = Tstd_Tuple2_bf336508 { f_0: t_70.f_0, f_1: t_86 };
}
r_95 = r_87;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_88 = __f0;
t_89 = k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612();
t_90 = __nm_cat(t_89, &*{a1.f_0.clone()});
t_91 = k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04();
t_92 = __nm_cat(t_90, &*{t_91});
t_93 = __nm_cat(t_92, &*{t_71});
t_94 = { let mut __t = t_70.f_1; let __v = t_93; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_95 = Tstd_Tuple2_bf336508 { f_0: t_70.f_0, f_1: t_94 };
}
_ => {
__nm_trap();
}
}
}
t_70 = r_95;
t_72 = (t_72).wrapping_add(1u64);
}
x_96 = t_70;
x_97 = x_96.f_1;
t_98 = x_65.f_0.f_2.clone();
t_99 = k_std_map_entries_ba35008f(t_98);
t_100 = k_std_map_empty_c321d8e6();
t_101 = Tstd_Tuple2_7237f1b6 { f_0: t_100, f_1: x_97 };
t_102 = t_101;
t_104 = 0u64;
t_105 = (t_99.len() as u64);
'l_L_106: loop {
__nm_tick("strata.kernel.segments.analyze");
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_99[__nm_ix(t_104)].clone();
t_107 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_103.f_0.clone());
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_108 = __f0;
t_109 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_110 = k_std_map_get_57f6cd71_u(t_109, v_6.f_2.clone(), v_108.clone());
{ let __nm_s = t_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_119 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_111 = __f0;
{ let __nm_s = v_111.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstrata_types_FieldType::C1 => {
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstrata_types_FieldType::C2 => {
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstrata_types_FieldType::C3 => {
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_112 = __f0;
v_113 = __f1;
r_118 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_112)) };
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_114 = __f0;
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_115 = __f0;
v_116 = __f1;
v_117 = __f2;
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
}
__nm_Tstrata_types_FieldType::C7 => {
r_118 = k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e();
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_121 = k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04();
t_122 = __nm_cat(a1.f_0.clone(), &*{t_121});
t_123 = __nm_cat(t_122, &*{t_103.f_0});
t_124 = k_strata_kernel_segments_analyze_3fa0f092_u_ka4240255();
t_125 = __nm_cat(t_123, &*{t_124});
t_126 = { let mut __t = t_102.f_1; let __v = t_125; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_168 = Tstd_Tuple2_7237f1b6 { f_0: t_102.f_0, f_1: t_126 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_127 = __f0;
t_128 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_129 = k_std_map_get_72d7be2b_u(t_128, a0.f_1.clone(), v_127.clone());
{ let __nm_s = x_129;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
t_130 = k_strata_kernel_segments_analyze_3fa0f092_u_kac650ba3();
t_131 = __nm_cat(t_130, &*{v_127.f_0});
t_132 = { let mut __t = t_102.f_1; let __v = t_131; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_167 = Tstd_Tuple2_7237f1b6 { f_0: t_102.f_0, f_1: t_132 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_133 = __f0;
t_134 = k_std_set_elements_d9bfcab4(t_103.f_1);
t_135 = k_std_set_empty_2e508217();
t_136 = Tstd_Tuple2_bf336508 { f_0: t_135, f_1: t_102.f_1 };
t_137 = t_136;
t_139 = 0u64;
t_140 = (t_134.len() as u64);
'l_L_141: loop {
__nm_tick("strata.kernel.segments.analyze");
if ((((t_139) >= (t_140)) as u8)) != 0 {
break 'l_L_141;
} else {
}
t_138 = t_134[__nm_ix(t_139)].clone();
t_142 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_138.clone());
{ let __nm_s = t_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_143 = __f0;
t_144 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_145 = k_std_map_has_e02d1ba1_u(t_144, v_133.f_2.clone(), v_143.clone());
if (t_145) != 0 {
t_146 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_147 = k_std_set_insert_7629e770_u(t_146, t_137.f_0, v_143);
r_154 = Tstd_Tuple2_bf336508 { f_0: t_147, f_1: t_137.f_1 };
} else {
t_148 = k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612();
t_149 = __nm_cat(t_148, &*{v_127.f_0.clone()});
t_150 = k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04();
t_151 = __nm_cat(t_149, &*{t_150});
t_152 = __nm_cat(t_151, &*{t_138});
t_153 = { let mut __t = t_137.f_1; let __v = t_152; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_154 = Tstd_Tuple2_bf336508 { f_0: t_137.f_0, f_1: t_153 };
}
r_162 = r_154;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_155 = __f0;
t_156 = k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612();
t_157 = __nm_cat(t_156, &*{v_127.f_0.clone()});
t_158 = k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04();
t_159 = __nm_cat(t_157, &*{t_158});
t_160 = __nm_cat(t_159, &*{t_138});
t_161 = { let mut __t = t_137.f_1; let __v = t_160; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_162 = Tstd_Tuple2_bf336508 { f_0: t_137.f_0, f_1: t_161 };
}
_ => {
__nm_trap();
}
}
}
t_137 = r_162;
t_139 = (t_139).wrapping_add(1u64);
}
x_163 = t_137;
t_164 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_165 = Tstd_Tuple2_b29f2922 { f_0: v_127, f_1: x_163.f_0 };
t_166 = k_std_map_insert_3faa3e4d_u(t_164, t_102.f_0, v_108, t_165);
r_167 = Tstd_Tuple2_7237f1b6 { f_0: t_166, f_1: x_163.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_168 = r_167;
}
_ => {
__nm_trap();
}
}
}
r_170 = r_168;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_169 = __f0;
r_170 = Tstd_Tuple2_7237f1b6 { f_0: t_102.f_0, f_1: t_102.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_102 = r_170;
t_104 = (t_104).wrapping_add(1u64);
}
x_171 = t_102;
t_172 = k_std_map_size_65c2ccaf(x_171.f_0.clone());
t_173 = Big::S(0i64);
t_174 = __nm_beq(t_172, t_173);
if (t_174) != 0 {
r_175 = Big::S(0i64);
} else {
r_175 = Big::S(1i64);
}
x_176 = r_175;
t_177 = k_strata_kernel_segments_MAX_HOPS_e209aa89(0u8);
t_178 = __nm_blt(t_177, x_176.clone());
if (t_178) != 0 {
t_179 = k_strata_kernel_segments_analyze_3fa0f092_u_k428541c0();
t_180 = __nm_bdec(x_176);
t_181 = __nm_cat(t_179, &*{t_180});
t_182 = k_strata_kernel_segments_analyze_3fa0f092_u_kf6cfd7ff();
t_183 = __nm_cat(t_181, &*{t_182});
t_184 = k_strata_kernel_segments_MAX_HOPS_e209aa89(0u8);
t_185 = __nm_bdec(t_184);
t_186 = __nm_cat(t_183, &*{t_185});
t_187 = k_strata_kernel_segments_analyze_3fa0f092_u_k77b5387d();
t_188 = __nm_cat(t_186, &*{t_187});
r_189 = { let mut __t = x_171.f_1; let __v = t_188; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
} else {
r_189 = x_171.f_1;
}
x_190 = r_189;
t_191 = __nm_bofu((((x_190.len() as u64)) as u128));
t_192 = Big::S(0i64);
t_193 = __nm_beq(t_191, t_192);
if (t_193) != 0 {
t_194 = x_65.f_0.f_1.clone();
t_195 = x_65.f_0.f_3.clone();
t_196 = x_65.f_0.f_4.clone();
t_197 = Tstrata_kernel_segments_Reads { f_0: x_96.f_0, f_1: t_194, f_2: x_171.f_0, f_3: t_195, f_4: t_196, f_5: x_7 };
t_198 = x_65.f_0.f_3;
t_199 = k_strata_kernel_segments_indexable_a5e848cd(a2);
t_200 = ((t_198) & (t_199));
t_201 = Tstrata_kernel_segments_Analysis { f_0: t_197, f_1: t_200 };
r_202 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C0(t_201)) };
} else {
r_202 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C1(x_190)) };
}
r_203 = r_202;
}
_ => {
__nm_trap();
}
}
}
return r_203;
}

fn k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c() -> Arc<Vec<Arc<String>>> { __nm_konst(5217628158130538923u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c", k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04() -> Arc<String> { __nm_konst(10411743557305289881u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04", k_strata_kernel_segments_analyze_3fa0f092_u_k3e034a04__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k428541c0__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate reaches "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k428541c0() -> Arc<String> { __nm_konst(13089774146260476803u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k428541c0", k_strata_kernel_segments_analyze_3fa0f092_u_k428541c0__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k4e8cdb7e__nm_init() -> Arc<String> {
return Arc::new(String::from(" nodes, more than the maximum of "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k4e8cdb7e() -> Arc<String> { __nm_konst(10602214491200352329u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k4e8cdb7e", k_strata_kernel_segments_analyze_3fa0f092_u_k4e8cdb7e__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k5d9a1c78__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate: "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k5d9a1c78() -> Arc<String> { __nm_konst(18209784544807142924u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k5d9a1c78", k_strata_kernel_segments_analyze_3fa0f092_u_k5d9a1c78__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca__nm_init() -> Arc<String> {
return Arc::new(String::from(", not a truth value"));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca() -> Arc<String> { __nm_konst(7375397162042743706u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca", k_strata_kernel_segments_analyze_3fa0f092_u_k61f062ca__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k77b5387d__nm_init() -> Arc<String> {
return Arc::new(String::from(" (SEG-004)"));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k77b5387d() -> Arc<String> { __nm_konst(6720726213199019712u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k77b5387d", k_strata_kernel_segments_analyze_3fa0f092_u_k77b5387d__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate is "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6() -> Arc<String> { __nm_konst(11983761150481721090u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6", k_strata_kernel_segments_analyze_3fa0f092_u_k782699a6__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612() -> Arc<String> { __nm_konst(13445452508635344554u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612", k_strata_kernel_segments_analyze_3fa0f092_u_k97e30612__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e() -> Tstd_Option_e247e6e2 { __nm_konst(15706125264698008670u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e", k_strata_kernel_segments_analyze_3fa0f092_u_k99aa725e__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_k9eb3bc70__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate has "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k9eb3bc70() -> Arc<String> { __nm_konst(5758021305205269378u64, "k_strata_kernel_segments_analyze_3fa0f092_u_k9eb3bc70", k_strata_kernel_segments_analyze_3fa0f092_u_k9eb3bc70__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_ka4240255__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a reference to one record (SEG-002)"));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_ka4240255() -> Arc<String> { __nm_konst(6819235308132276679u64, "k_strata_kernel_segments_analyze_3fa0f092_u_ka4240255", k_strata_kernel_segments_analyze_3fa0f092_u_ka4240255__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_kac650ba3__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown object type "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_kac650ba3() -> Arc<String> { __nm_konst(3814339613036358482u64, "k_strata_kernel_segments_analyze_3fa0f092_u_kac650ba3", k_strata_kernel_segments_analyze_3fa0f092_u_kac650ba3__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_kb83311d6__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown subject object type "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_kb83311d6() -> Arc<String> { __nm_konst(3450407616609398722u64, "k_strata_kernel_segments_analyze_3fa0f092_u_kb83311d6", k_strata_kernel_segments_analyze_3fa0f092_u_kb83311d6__nm_init) }

fn k_strata_kernel_segments_analyze_3fa0f092_u_kf6cfd7ff__nm_init() -> Arc<String> {
return Arc::new(String::from(" references from the subject record, more than "));
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_kf6cfd7ff() -> Arc<String> { __nm_konst(10386575671670141730u64, "k_strata_kernel_segments_analyze_3fa0f092_u_kf6cfd7ff", k_strata_kernel_segments_analyze_3fa0f092_u_kf6cfd7ff__nm_init) }

pub fn k_strata_kernel_segments_definer_problems_777608ef_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId, mut a4: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_5: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_10: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_12: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_20: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_33: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut r_40: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_48: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_49: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_52: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_53: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
let mut r_56: u8 = 0u8;
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<String> = Arc::new(String::new());
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut r_64: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
t_0 = k_std_map_values_3b09f76e(a4.f_2.clone());
t_1 = k_std_set_elements_78e553b6(a4.f_0.clone());
t_4 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_5 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_6 = 0u64;
t_7 = (t_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
{ let __v = (&*(t_4.clone()))(t_1[__nm_ix(t_6)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_5, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
t_9 = Tstd_Tuple2_8f02d251 { f_0: a2.clone(), f_1: a3 };
t_10 = { let mut __t = t_5; let __v = t_9; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
t_11 = t_10;
t_13 = 0u64;
t_14 = (t_0.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_0[__nm_ix(t_13)].clone();
t_16 = k_std_set_elements_78e553b6(t_12.f_1);
t_19 = { let __c0 = t_12.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_u_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_20 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_21 = 0u64;
t_22 = (t_16.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(t_16[__nm_ix(t_21)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
t_11 = k_std_array_concat_b1c4d4b8_u(t_11, t_20);
t_13 = (t_13).wrapping_add(1u64);
}
t_24 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(a4, a2);
t_25 = k_std_set_elements_f0e6db89(t_24);
t_26 = k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
t_32 = k_strata_kernel_segments_definer_problems_777608ef_u_kad528972();
t_33 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_28.clone())) };
t_34 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.clone(), a1.clone(), t_32, t_33);
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
t_36 = k_strata_kernel_segments_definer_problems_777608ef_u_k4b1edef6();
t_37 = __nm_cat(t_36, &*{t_28.f_0});
t_38 = k_strata_kernel_segments_definer_problems_777608ef_u_k6e377c29();
t_39 = __nm_cat(t_37, &*{t_38});
r_40 = { let mut __t = t_27; let __v = t_39; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_40 = t_27;
}
t_27 = r_40;
t_29 = (t_29).wrapping_add(1u64);
}
t_41 = t_27;
t_43 = 0u64;
t_44 = (t_11.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_11[__nm_ix(t_43)].clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_47 = a0.f_5.f_1.clone();
t_48 = k_std_map_get_72d7be2b_u(t_46, t_47, t_42.f_0.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_49 = __f0;
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = k_std_map_get_57f6cd71_u(t_50, v_49.f_2, t_42.f_1.clone());
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_55 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_52 = __f0;
{ let __nm_s = v_52.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_54 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_53 = __f0;
r_54 = 1u8;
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
if (r_56) != 0 {
t_57 = t_42.f_0.f_0;
t_58 = k_strata_kernel_segments_definer_problems_777608ef_u_k754cc9da();
t_59 = __nm_cat(t_57, &*{t_58});
t_60 = t_42.f_1.f_0;
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = k_strata_kernel_segments_definer_problems_777608ef_u_k8e701b0b();
t_63 = __nm_cat(t_61, &*{t_62});
r_64 = { let mut __t = t_41; let __v = t_63; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_64 = t_41;
}
t_41 = r_64;
t_43 = (t_43).wrapping_add(1u64);
}
return t_41;
}

fn k_strata_kernel_segments_definer_problems_777608ef_u_k4b1edef6__nm_init() -> Arc<String> {
return Arc::new(String::from("the definer may not read every record of "));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_k4b1edef6() -> Arc<String> { __nm_konst(15329895574829301008u64, "k_strata_kernel_segments_definer_problems_777608ef_u_k4b1edef6", k_strata_kernel_segments_definer_problems_777608ef_u_k4b1edef6__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_u_k6e377c29__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the predicate reads (SEG-005)"));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_k6e377c29() -> Arc<String> { __nm_konst(884081808849122714u64, "k_strata_kernel_segments_definer_problems_777608ef_u_k6e377c29", k_strata_kernel_segments_definer_problems_777608ef_u_k6e377c29__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_u_k754cc9da__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_k754cc9da() -> Arc<String> { __nm_konst(13059367983064346840u64, "k_strata_kernel_segments_definer_problems_777608ef_u_k754cc9da", k_strata_kernel_segments_definer_problems_777608ef_u_k754cc9da__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_u_k8e701b0b__nm_init() -> Arc<String> {
return Arc::new(String::from(" has a read rule, so who may see it depends on the reader; a segment may not name it (SEG-005)"));
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_k8e701b0b() -> Arc<String> { __nm_konst(7623151321615813217u64, "k_strata_kernel_segments_definer_problems_777608ef_u_k8e701b0b", k_strata_kernel_segments_definer_problems_777608ef_u_k8e701b0b__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_u_kad528972__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_kad528972() -> Tstrata_types_Action { __nm_konst(12537678697827339704u64, "k_strata_kernel_segments_definer_problems_777608ef_u_kad528972", k_strata_kernel_segments_definer_problems_777608ef_u_kad528972__nm_init) }

fn k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4() -> Arc<Vec<Arc<String>>> { __nm_konst(7349324373256904065u64, "k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4", k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4__nm_init) }

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_l_17(mut cp_18: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_18, f_1: a0 };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_l_2(mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_3, f_1: a0 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut x_8: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_22: Arc<dyn Fn(Big) -> u8> = (Arc::new(|_p0: Big| -> u8 { __nm_trap() }) as Arc<dyn Fn(Big) -> u8>);
let mut x_23: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_24: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_26: u8 = 0u8;
let mut t_27: u64 = 0u64;
let mut t_28: u64 = 0u64;
let mut t_30: Big = Big::default();
let mut t_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut x_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut x_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut r_40: Big = Big::default();
let mut x_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: u8 = 0u8;
let mut t_44: Big = Big::default();
let mut t_45: Big = Big::default();
let mut r_46: Big = Big::default();
let mut x_47: Big = Big::default();
let mut t_48: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_49: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut x_50: Arc<String> = Arc::new(String::new());
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: u64 = 0u64;
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Big = Big::default();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u64 = 0u64;
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Big = Big::default();
let mut t_67: Big = Big::default();
let mut t_68: Big = Big::default();
let mut t_69: u64 = 0u64;
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Big = Big::default();
let mut t_75: Big = Big::default();
let mut t_76: Big = Big::default();
let mut t_77: u64 = 0u64;
let mut t_78: Arc<String> = Arc::new(String::new());
let mut t_79: Arc<String> = Arc::new(String::new());
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Big = Big::default();
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u64 = 0u64;
let mut t_86: Arc<String> = Arc::new(String::new());
let mut x_87: Arc<String> = Arc::new(String::new());
let mut t_88: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
t_0 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7();
x_1 = k_std_unicode_encode_7dd1ca56(t_0);
t_2 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1();
t_3 = __nm_cat(t_2, &*{x_1.clone()});
t_4 = __nm_cat(t_3, &*{a0.f_0});
t_5 = __nm_cat(t_4, &*{x_1});
t_6 = __nm_cat(t_5, &*{a1.f_0});
t_7 = k_std_str_bytes_33c0a508(t_6);
x_8 = k_std_crypto_sha256_49443120(t_7);
t_9 = Big::S(16i64);
t_22 = { let __c0 = x_8; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_23 = k_std_array_tabulate_bd59c5d5_u(t_9, t_22);
t_24 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5();
t_25 = t_24;
t_27 = 0u64;
t_28 = (x_23.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
t_26 = x_23[__nm_ix(t_27)].clone();
t_30 = Big::S(4i64);
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("u8 out of range"))});
} else {
}
t_31 = ((__nm_btos(t_30)) as u8);
if ((((t_31) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("shift amount out of range"))});
} else {
}
t_32 = (t_26).wrapping_shr((t_31) as u32);
x_33 = __nm_bofu(((t_32) as u128));
t_34 = ((t_26) & (15u8));
x_35 = __nm_bofu(((t_34) as u128));
t_36 = Big::S(10i64);
t_37 = __nm_blt(x_33.clone(), t_36);
if (t_37) != 0 {
t_38 = Big::S(48i64);
r_40 = __nm_badd(x_33, t_38);
} else {
t_39 = Big::S(87i64);
r_40 = __nm_badd(x_33, t_39);
}
x_41 = r_40;
t_42 = Big::S(10i64);
t_43 = __nm_blt(x_35.clone(), t_42);
if (t_43) != 0 {
t_44 = Big::S(48i64);
r_46 = __nm_badd(x_35, t_44);
} else {
t_45 = Big::S(87i64);
r_46 = __nm_badd(x_35, t_45);
}
x_47 = r_46;
t_48 = { let mut __t = t_25; let __v = x_41; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_25 = { let mut __t = t_48; let __v = x_47; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_27 = (t_27).wrapping_add(1u64);
}
x_49 = t_25;
x_50 = k_std_unicode_encode_7dd1ca56(x_49);
t_51 = Big::S(0i64);
t_52 = Big::S(8i64);
t_53 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), t_51.clone())) | (__nm_blt(__nm_bsub(t_53.clone(), t_51.clone()), t_52.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_54 = (((__nm_btos(t_51.clone())) as u64)).wrapping_add(((__nm_btos(t_52.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_51.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_54)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_55 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_51)) as u64), ((__nm_btos(t_52)) as u64));
t_56 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_57 = __nm_cat(t_55, &*{t_56});
t_58 = Big::S(8i64);
t_59 = Big::S(4i64);
t_60 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), t_58.clone())) | (__nm_blt(__nm_bsub(t_60.clone(), t_58.clone()), t_59.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_61 = (((__nm_btos(t_58.clone())) as u64)).wrapping_add(((__nm_btos(t_59.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_58.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_61)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_62 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_58)) as u64), ((__nm_btos(t_59)) as u64));
t_63 = __nm_cat(t_57, &*{t_62});
t_64 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = Big::S(12i64);
t_67 = Big::S(4i64);
t_68 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_66.clone(), Big::S(0i64))) | (((__nm_blt(t_67.clone(), Big::S(0i64))) | (((__nm_blt(t_68.clone(), t_66.clone())) | (__nm_blt(__nm_bsub(t_68.clone(), t_66.clone()), t_67.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_69 = (((__nm_btos(t_66.clone())) as u64)).wrapping_add(((__nm_btos(t_67.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_66.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_69)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_70 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_66)) as u64), ((__nm_btos(t_67)) as u64));
t_71 = __nm_cat(t_65, &*{t_70});
t_72 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = Big::S(16i64);
t_75 = Big::S(4i64);
t_76 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_74.clone(), Big::S(0i64))) | (((__nm_blt(t_75.clone(), Big::S(0i64))) | (((__nm_blt(t_76.clone(), t_74.clone())) | (__nm_blt(__nm_bsub(t_76.clone(), t_74.clone()), t_75.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_77 = (((__nm_btos(t_74.clone())) as u64)).wrapping_add(((__nm_btos(t_75.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_74.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_77)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_78 = __nm_sslice(&*{x_50.clone()}, ((__nm_btos(t_74)) as u64), ((__nm_btos(t_75)) as u64));
t_79 = __nm_cat(t_73, &*{t_78});
t_80 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813();
t_81 = __nm_cat(t_79, &*{t_80});
t_82 = Big::S(20i64);
t_83 = Big::S(12i64);
t_84 = __nm_bofu(((__nm_sblen(&*{x_50.clone()})) as u128));
if (((__nm_blt(t_82.clone(), Big::S(0i64))) | (((__nm_blt(t_83.clone(), Big::S(0i64))) | (((__nm_blt(t_84.clone(), t_82.clone())) | (__nm_blt(__nm_bsub(t_84.clone(), t_82.clone()), t_83.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_85 = (((__nm_btos(t_82.clone())) as u64)).wrapping_add(((__nm_btos(t_83.clone())) as u64));
if ((((((__nm_sbound(&*{x_50.clone()}, ((__nm_btos(t_82.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_50.clone()}, t_85)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_86 = __nm_sslice(&*{x_50}, ((__nm_btos(t_82)) as u64), ((__nm_btos(t_83)) as u64));
x_87 = __nm_cat(t_81, &*{t_86});
t_88 = Tstrata_types_Uuid { f_0: x_87 };
return Tstrata_types_SegmentId { f_0: t_88 };
}

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5() -> Arc<Vec<Big>> { __nm_konst(12034231223227334228u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5", k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7() -> Arc<Vec<Big>> { __nm_konst(1844158088374338995u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7", k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813__nm_init() -> Arc<String> {
return Arc::new(String::from("-"));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813() -> Arc<String> { __nm_konst(8917416489068499226u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813", k_strata_kernel_segments_derive_segment_id_5a47b808_u_k9073b813__nm_init) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1__nm_init() -> Arc<String> {
return Arc::new(String::from("strata-segment"));
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1() -> Arc<String> { __nm_konst(5009972354155808085u64, "k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1", k_strata_kernel_segments_derive_segment_id_5a47b808_u_keb7a34b1__nm_init) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_10(mut cp_11: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_12: Big = Big::default();
let mut x_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
t_12 = __nm_bofu((((cp_11.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_12, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_13 = {cp_11}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_14 = Big::S(6i64);
t_15 = __nm_beq(a0.clone(), t_14);
if (t_15) != 0 {
t_16 = ((x_13) & (15u8));
r_21 = ((t_16) | (128u8));
} else {
t_17 = Big::S(8i64);
t_18 = __nm_beq(a0, t_17);
if (t_18) != 0 {
t_19 = ((x_13) & (63u8));
r_20 = ((t_19) | (128u8));
} else {
r_20 = x_13;
}
r_21 = r_20;
}
return r_21;
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey, mut a2: Tstrata_types_SegmentDecl, mut a3: Tstd_Option_e67dac91, mut a4: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstrata_types_Result_51e0da99 = Tstrata_types_Result_51e0da99::__nm_zero();
let mut v_2: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut v_4: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_5: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut x_6: Tstrata_types_Result_b389dc1d = Tstrata_types_Result_b389dc1d::__nm_zero();
let mut v_7: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut v_10: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut r_12: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut r_14: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
t_0 = a2.f_2.f_0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
v_2 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
t_3 = k_strata_kernel_segments_from_decl_aa20516d_u_k01c5b563();
r_5 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_3);
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_4 = __f0;
r_5 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_4)) };
}
_ => {
__nm_trap();
}
}
}
x_6 = r_5;
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
v_7 = __f0;
t_8 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(a0, a1);
t_9 = Tstrata_kernel_segments_Definition { f_0: t_8, f_1: a2.f_0, f_2: a2.f_1, f_3: v_2, f_4: a2.f_3, f_5: v_7, f_6: a4 };
r_12 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_9)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
v_10 = __f0;
t_11 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_10);
r_12 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
r_14 = r_12;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
v_13 = __f0;
r_14 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

fn k_strata_kernel_segments_from_decl_aa20516d_u_k01c5b563__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_u_k01c5b563() -> Arc<String> { __nm_konst(2315036160608121817u64, "k_strata_kernel_segments_from_decl_aa20516d_u_k01c5b563", k_strata_kernel_segments_from_decl_aa20516d_u_k01c5b563__nm_init) }

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_1: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_segments_indexable_a5e848cd(mut a0: Tstrata_types_Expr) -> u8 {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_73 = 0u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_73 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
tcp_a0 = v_8;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_indexable_a5e848cd(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_73 = k_std_array_all_67116d46_u(t_10, v_9);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_indexable_a5e848cd(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_73 = k_std_array_all_67116d46_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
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
v_28 = __f0;
v_29 = __f1;
t_30 = k_strata_kernel_segments_indexable_a5e848cd(v_28);
t_31 = k_strata_kernel_segments_indexable_a5e848cd(v_29);
r_73 = ((t_30) & (t_31));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_32 = __f0;
tcp_a0 = v_32;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_33 = __f0;
tcp_a0 = v_33;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_34 = __f0;
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_35 = __f0;
v_36 = __f1;
t_37 = k_strata_kernel_segments_indexable_a5e848cd(v_35);
t_38 = k_strata_kernel_segments_indexable_a5e848cd(v_36);
r_73 = ((t_37) & (t_38));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_39 = __f0;
v_40 = __f1;
t_41 = k_strata_kernel_segments_indexable_a5e848cd(v_39);
t_42 = k_strata_kernel_segments_indexable_a5e848cd(v_40);
r_73 = ((t_41) & (t_42));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_43 = __f0;
tcp_a0 = v_43;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_44 = __f0;
tcp_a0 = v_44;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_45 = __f0;
tcp_a0 = v_45;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
v_49 = __f3;
r_73 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_50 = __f0;
v_51 = __f1;
v_52 = __f2;
t_53 = k_strata_kernel_segments_indexable_a5e848cd(v_50);
t_54 = k_strata_kernel_segments_indexable_a5e848cd(v_51);
t_55 = k_strata_kernel_segments_indexable_a5e848cd(v_52);
t_56 = ((t_54) & (t_55));
r_73 = ((t_53) & (t_56));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_57 = __f0;
v_58 = __f1;
v_59 = __f2;
t_60 = k_strata_kernel_segments_indexable_a5e848cd(v_58);
t_61 = k_strata_kernel_segments_indexable_a5e848cd(v_59);
r_73 = ((t_60) & (t_61));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_62 = __f0;
v_63 = __f1;
t_64 = k_strata_kernel_segments_indexable_a5e848cd(v_62);
t_65 = k_strata_kernel_segments_indexable_a5e848cd(v_63);
r_73 = ((t_64) & (t_65));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_66 = __f0;
v_67 = __f1;
tcp_a0 = v_67;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_68 = __f0;
v_69 = __f1;
t_70 = k_strata_kernel_segments_indexable_a5e848cd(v_68);
t_71 = k_strata_kernel_segments_indexable_a5e848cd(v_69);
r_73 = ((t_70) & (t_71));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_72 = __f0;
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
let mut v_0: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_1: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_2: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_3: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_5: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_6: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_7: u8 = 0u8;
let mut r_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_9: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_11: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_14: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_15: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_16: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_18: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut v_22: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_26: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_27: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_28: u8 = 0u8;
let mut r_29: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_30: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_31: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_32: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut r_33: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_0 = __f0;
t_1 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a1, a0.f_2, v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_9 = k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_5 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_3.clone(), a0.f_9);
t_6 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a2.f_1)) };
t_7 = k_std_Option_eq_07407058_u(t_4, t_5, t_6);
if (t_7) != 0 {
r_8 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_3)) };
} else {
r_8 = k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae();
}
r_9 = r_8;
}
_ => {
__nm_trap();
}
}
}
r_11 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_9)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_10 = __f0;
r_11 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_11;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_12 = a2.f_1.f_0.clone();
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_12)) };
t_14 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1, a0.f_2, a0.f_9.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_15 = __f0;
t_16 = k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae();
t_17 = t_16;
t_19 = 0u64;
t_20 = (v_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.locate");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = v_15[__nm_ix(t_19)].clone();
{ let __nm_s = t_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_23 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_18)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_22 = __f0.clone();
r_23 = t_17;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_23;
t_19 = (t_19).wrapping_add(1u64);
}
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_30 = k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_26 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_24.clone(), a0.f_9);
t_27 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a2.f_1)) };
t_28 = k_std_Option_eq_07407058_u(t_25, t_26, t_27);
if (t_28) != 0 {
r_29 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_24)) };
} else {
r_29 = k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae();
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
r_32 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_30)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_31 = __f0;
r_32 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_33 = k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862();
}
_ => {
__nm_trap();
}
}
}
return r_33;
}

fn k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae() -> Tstd_Option_f8e46209 { __nm_konst(9617240025722710848u64, "k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae", k_strata_kernel_segments_locate_b6f1ef24_u_kdd3f67ae__nm_init) }

fn k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
t_0 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862() -> Tstrata_types_Result_0fb4ac60 { __nm_konst(3782787778549478325u64, "k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862", k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862__nm_init) }

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_2: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut x_16: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_17: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_18: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_19: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_20: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_25: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut r_28: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_30: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_35: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_53: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_55: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
t_0 = k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(0u8);
t_1 = k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79();
x_2 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0.clone(), a1.clone(), t_0, t_1);
{ let __nm_s = x_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_3 = __f0;
t_4 = k_strata_kernel_segments_suspended_c659b527_u(a0.clone(), a2.clone());
if (t_4) != 0 {
t_5 = k_strata_kernel_segments_may_read_members_0d65a689_u_k64026a40();
t_6 = k_strata_kernel_segments_may_read_members_0d65a689_u_kade6c2e2();
t_7 = __nm_cat(t_6, &*{a2.f_1});
t_8 = k_strata_kernel_segments_may_read_members_0d65a689_u_k0eb931fb();
t_9 = __nm_cat(t_7, &*{t_8});
t_10 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_9);
t_11 = k_strata_kernel_segments_may_read_members_0d65a689_u_k7c3918a0();
t_12 = k_strata_kernel_segments_may_read_members_0d65a689_u_k8c633570();
t_13 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_11, t_12);
t_14 = { let mut __t = x_2.f_1; let __v = t_13; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_15 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_10, t_14);
r_53 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_15)) };
} else {
x_16 = k_strata_kernel_segments_reads_of_21f88d02_u(a0.f_5.clone(), a2.clone());
t_17 = k_std_map_values_3b09f76e(x_16.f_2);
t_18 = k_strata_kernel_segments_may_read_members_0d65a689_u_k8f9ebc78();
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.may_read_members");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
{ let __nm_s = t_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_24 = k_strata_kernel_segments_may_read_members_0d65a689_u_kbd3cb42d();
t_25 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_20.f_0.clone())) };
t_26 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.clone(), a1.clone(), t_24, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
r_28 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_20.f_0)) };
} else {
r_28 = k_strata_kernel_segments_may_read_members_0d65a689_u_k8f9ebc78();
}
r_30 = r_28;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_29 = __f0.clone();
r_30 = t_19;
}
_ => {
__nm_trap();
}
}
}
t_19 = r_30;
t_21 = (t_21).wrapping_add(1u64);
}
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
t_31 = k_strata_kernel_segments_may_read_members_0d65a689_u_k5a0a5a50();
t_32 = k_strata_kernel_segments_may_read_members_0d65a689_u_kd8a4fbce();
t_33 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_31, t_32);
t_34 = { let mut __t = x_2.f_1; let __v = t_33; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
r_52 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_34)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_35 = __f0;
x_36 = v_35.f_0;
t_37 = k_strata_kernel_segments_may_read_members_0d65a689_u_k64026a40();
t_38 = k_strata_kernel_segments_may_read_members_0d65a689_u_ka9b04fd8();
t_39 = __nm_cat(t_38, &*{a2.f_1});
t_40 = k_strata_kernel_segments_may_read_members_0d65a689_u_k8dd3883a();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = __nm_cat(t_41, &*{x_36.clone()});
t_43 = k_strata_kernel_segments_may_read_members_0d65a689_u_k9377e411();
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_intent_DomainError_new_996df661_u(t_37, t_44);
t_46 = k_strata_kernel_segments_may_read_members_0d65a689_u_k32c9a482();
t_47 = k_strata_kernel_segments_may_read_members_0d65a689_u_k09532026();
t_48 = __nm_cat(t_47, &*{x_36});
t_49 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_46, t_48);
t_50 = { let mut __t = x_2.f_1; let __v = t_49; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_51 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_45, t_50);
r_52 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_51)) };
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_54 = __f0;
r_55 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
return r_55;
}

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k09532026__nm_init() -> Arc<String> {
return Arc::new(String::from("may not read every record of "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k09532026() -> Arc<String> { __nm_konst(8857433651830816153u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k09532026", k_strata_kernel_segments_may_read_members_0d65a689_u_k09532026__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k0eb931fb__nm_init() -> Arc<String> {
return Arc::new(String::from(" is suspended: its definer may no longer read what it names (D-5028)"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k0eb931fb() -> Arc<String> { __nm_konst(1628133874793569182u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k0eb931fb", k_strata_kernel_segments_may_read_members_0d65a689_u_k0eb931fb__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k32c9a482__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:reach"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k32c9a482() -> Arc<String> { __nm_konst(12330725267907989910u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k32c9a482", k_strata_kernel_segments_may_read_members_0d65a689_u_k32c9a482__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k5a0a5a50__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:read"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k5a0a5a50() -> Arc<String> { __nm_konst(18229014523537774134u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k5a0a5a50", k_strata_kernel_segments_may_read_members_0d65a689_u_k5a0a5a50__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k64026a40__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k64026a40() -> Tstrata_types_ErrorKind { __nm_konst(12600512201537288406u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k64026a40", k_strata_kernel_segments_may_read_members_0d65a689_u_k64026a40__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k7c3918a0__nm_init() -> Arc<String> {
return Arc::new(String::from("segment:suspended"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k7c3918a0() -> Arc<String> { __nm_konst(2197458054754723629u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k7c3918a0", k_strata_kernel_segments_may_read_members_0d65a689_u_k7c3918a0__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79() -> Arc<Vec<Tstrata_types_Check>> { __nm_konst(965175728938093708u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79", k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k8c633570__nm_init() -> Arc<String> {
return Arc::new(String::from("the definer may no longer define this segment"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k8c633570() -> Arc<String> { __nm_konst(17329304235119041295u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k8c633570", k_strata_kernel_segments_may_read_members_0d65a689_u_k8c633570__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k8dd3883a__nm_init() -> Arc<String> {
return Arc::new(String::from(" show what its predicate reads of "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k8dd3883a() -> Arc<String> { __nm_konst(5093937202307803440u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k8dd3883a", k_strata_kernel_segments_may_read_members_0d65a689_u_k8dd3883a__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k8f9ebc78__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k8f9ebc78() -> Tstd_Option_e247e6e2 { __nm_konst(11141725126253298054u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k8f9ebc78", k_strata_kernel_segments_may_read_members_0d65a689_u_k8f9ebc78__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k9377e411__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the reader may not read in full"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k9377e411() -> Arc<String> { __nm_konst(10290915587359611228u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_k9377e411", k_strata_kernel_segments_may_read_members_0d65a689_u_k9377e411__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_ka9b04fd8__nm_init() -> Arc<String> {
return Arc::new(String::from("the members of "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_ka9b04fd8() -> Arc<String> { __nm_konst(450551110922125395u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_ka9b04fd8", k_strata_kernel_segments_may_read_members_0d65a689_u_ka9b04fd8__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_kade6c2e2__nm_init() -> Arc<String> {
return Arc::new(String::from("segment "));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_kade6c2e2() -> Arc<String> { __nm_konst(2946544490488338075u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_kade6c2e2", k_strata_kernel_segments_may_read_members_0d65a689_u_kade6c2e2__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_kbd3cb42d__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_kbd3cb42d() -> Tstrata_types_Action { __nm_konst(2280540411127705119u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_kbd3cb42d", k_strata_kernel_segments_may_read_members_0d65a689_u_kbd3cb42d__nm_init) }

fn k_strata_kernel_segments_may_read_members_0d65a689_u_kd8a4fbce__nm_init() -> Arc<String> {
return Arc::new(String::from("may read the members"));
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_kd8a4fbce() -> Arc<String> { __nm_konst(3014302592200924357u64, "k_strata_kernel_segments_may_read_members_0d65a689_u_kd8a4fbce", k_strata_kernel_segments_may_read_members_0d65a689_u_kd8a4fbce__nm_init) }

pub fn k_strata_kernel_segments_member_visible_1e130fae_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_types_Record, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_3: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_22: u8 = 0u8;
let mut t_23: u8 = 0u8;
let mut r_24: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_25: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_26: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_0 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_1 = __f0;
if (v_1) != 0 {
t_2 = a0.f_0.f_5.clone();
x_3 = k_strata_kernel_segments_reads_of_21f88d02_u(t_2, a2.clone());
t_4 = k_std_set_elements_78e553b6(x_3.f_0);
t_5 = k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1();
t_6 = { let mut __t = t_5; let __v = a2.f_9; __nm_push("strata.kernel.segments.member_visible", &mut __t, __v); __t };
x_7 = k_std_array_concat_02eb6597_u(t_4, t_6);
t_21 = { let __c0 = a0.f_0.f_5; let __c1 = a2.f_2; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_member_visible_1e130fae_u_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_22 = k_std_array_any_5fb98682_u(t_21, x_7);
t_23 = ((t_22) ^ (1u8));
r_24 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_23)) };
} else {
r_24 = k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6();
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_25 = __f0;
r_26 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_25)) };
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1() -> Arc<Vec<Tstrata_types_FieldId>> { __nm_konst(9042658704612379127u64, "k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1", k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1__nm_init) }

fn k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6() -> Tstrata_types_Result_c4a3b3f7 { __nm_konst(4041664845937589311u64, "k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6", k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6__nm_init) }

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_l_8(mut cp_9: Tstrata_types_TenantSchema, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_15: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_16: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut v_17: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_18: u8 = 0u8;
let mut r_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_72d7be2b_u(t_10, cp_9.f_1, cp_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_13.f_2, a0);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_16 = __f0;
{ let __nm_s = v_16.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_18 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_17 = __f0;
r_18 = 1u8;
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
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_u(mut a0: Tstrata_types_Record, mut a1: Tstrata_types_FieldId) -> Tstd_Option_1e1b3699 {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: u8 = 0u8;
let mut v_2: i64 = 0i64;
let mut v_3: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C0 => {
r_36 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
__nm_Tstrata_types_Value::C1(__f0) => {
v_1 = __f0;
r_36 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
__nm_Tstrata_types_Value::C2(__f0) => {
v_2 = __f0;
r_36 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
__nm_Tstrata_types_Value::C3(__f0) => {
v_3 = __f0;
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
r_32 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
r_36 = r_32;
}
__nm_Tstrata_types_Value::C4(__f0) => {
v_33 = __f0;
r_36 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
__nm_Tstrata_types_Value::C5(__f0) => {
v_34 = __f0;
r_36 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
__nm_Tstrata_types_Value::C6(__f0) => {
v_35 = __f0;
r_36 = k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d();
}
_ => {
__nm_trap();
}
}
}
return r_36;
}

fn k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d__nm_init() -> Tstd_Option_1e1b3699 {
return Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d() -> Tstd_Option_1e1b3699 { __nm_konst(1905530140503121431u64, "k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d", k_strata_kernel_segments_person_of_a0ed6d69_u_kb2299a3d__nm_init) }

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
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_4: Arc<String> = Arc::new(String::new());
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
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
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_3 = __f0;
v_4 = __f1;
v_5 = __f2;
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_6 = __f0;
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C4 => {
r_69 = 1u8;
}
__nm_Tstrata_types_Expr::C5 => {
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_7 = __f0;
r_69 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_8 = __f0;
tcp_a0 = v_8;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_reads_now_fa44504a(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_69 = k_std_array_any_69022441_u(t_10, v_9);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_reads_now_fa44504a(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_69 = k_std_array_any_69022441_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_13 = __f0;
v_14 = __f1;
v_15 = __f2;
t_16 = k_strata_kernel_segments_reads_now_fa44504a(v_14);
t_17 = k_strata_kernel_segments_reads_now_fa44504a(v_15);
r_69 = ((t_16) | (t_17));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_18 = __f0;
v_19 = __f1;
t_20 = k_strata_kernel_segments_reads_now_fa44504a(v_18);
t_21 = k_strata_kernel_segments_reads_now_fa44504a(v_19);
r_69 = ((t_20) | (t_21));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_22 = __f0;
tcp_a0 = v_22;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_23 = __f0;
tcp_a0 = v_23;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_24 = __f0;
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_25 = __f0;
v_26 = __f1;
t_27 = k_strata_kernel_segments_reads_now_fa44504a(v_25);
t_28 = k_strata_kernel_segments_reads_now_fa44504a(v_26);
r_69 = ((t_27) | (t_28));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_29 = __f0;
v_30 = __f1;
t_31 = k_strata_kernel_segments_reads_now_fa44504a(v_29);
t_32 = k_strata_kernel_segments_reads_now_fa44504a(v_30);
r_69 = ((t_31) | (t_32));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_33 = __f0;
tcp_a0 = v_33;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_34 = __f0;
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_35 = __f0;
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_36 = __f0;
v_37 = __f1;
v_38 = __f2;
v_39 = __f3;
t_40 = k_strata_kernel_segments_reads_now_fa44504a(v_36);
t_41 = k_strata_kernel_segments_reads_now_fa44504a(v_37);
t_42 = k_strata_kernel_segments_reads_now_fa44504a(v_38);
t_43 = k_strata_kernel_segments_reads_now_fa44504a(v_39);
t_44 = ((t_42) | (t_43));
t_45 = ((t_41) | (t_44));
r_69 = ((t_40) | (t_45));
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_46 = __f0;
v_47 = __f1;
v_48 = __f2;
t_49 = k_strata_kernel_segments_reads_now_fa44504a(v_46);
t_50 = k_strata_kernel_segments_reads_now_fa44504a(v_47);
t_51 = k_strata_kernel_segments_reads_now_fa44504a(v_48);
t_52 = ((t_50) | (t_51));
r_69 = ((t_49) | (t_52));
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_53 = __f0;
v_54 = __f1;
v_55 = __f2;
t_56 = k_strata_kernel_segments_reads_now_fa44504a(v_54);
t_57 = k_strata_kernel_segments_reads_now_fa44504a(v_55);
r_69 = ((t_56) | (t_57));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_58 = __f0;
v_59 = __f1;
t_60 = k_strata_kernel_segments_reads_now_fa44504a(v_58);
t_61 = k_strata_kernel_segments_reads_now_fa44504a(v_59);
r_69 = ((t_60) | (t_61));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_62 = __f0;
v_63 = __f1;
tcp_a0 = v_63;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_64 = __f0;
v_65 = __f1;
t_66 = k_strata_kernel_segments_reads_now_fa44504a(v_64);
t_67 = k_strata_kernel_segments_reads_now_fa44504a(v_65);
r_69 = ((t_66) | (t_67));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_68 = __f0;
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
let mut t_0: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_1: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_4: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_5: Big = Big::default();
let mut r_6: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
t_0 = k_strata_kernel_segments_analyze_3fa0f092_u(a0, a1.f_2, a1.f_3);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_1 = __f0;
r_6 = v_1.f_0;
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_2 = __f0;
t_3 = k_std_set_empty_2e508217();
t_4 = k_std_map_empty_c321d8e6();
t_5 = Big::S(0i64);
r_6 = Tstrata_kernel_segments_Reads { f_0: t_3, f_1: 0u8, f_2: t_4, f_3: 0u8, f_4: 0u8, f_5: t_5 };
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>, mut a3: Arc<Vec<Tstrata_types_Check>>) -> Tstd_Tuple2_4e3a805f {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut r_26: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
t_0 = k_strata_kernel_segments_holds_capability_2de2fb15_u(a0, a1, a2.clone());
if (t_0) != 0 {
t_1 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b();
t_2 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff();
t_3 = __nm_cat(t_2, &*{a2.clone()});
t_4 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k67247c29();
t_5 = __nm_cat(t_4, &*{a2});
t_6 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_3, t_5);
t_7 = { let mut __t = a3; let __v = t_6; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
r_26 = Tstd_Tuple2_4e3a805f { f_0: t_1, f_1: t_7 };
} else {
t_8 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4811fe39();
t_9 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k021a6f64();
t_10 = __nm_cat(t_9, &*{a2.clone()});
t_11 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, t_10);
t_12 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff();
t_13 = __nm_cat(t_12, &*{a2.clone()});
t_14 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k5ccd1fb5();
t_15 = __nm_cat(t_14, &*{a2.clone()});
t_16 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_13, t_15);
t_17 = { let mut __t = a3.clone(); let __v = t_16; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
t_18 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_11, t_17);
t_19 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_18)) };
t_20 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff();
t_21 = __nm_cat(t_20, &*{a2.clone()});
t_22 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k5ccd1fb5();
t_23 = __nm_cat(t_22, &*{a2});
t_24 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_21, t_23);
t_25 = { let mut __t = a3; let __v = t_24; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
r_26 = Tstd_Tuple2_4e3a805f { f_0: t_19, f_1: t_25 };
}
return r_26;
}

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k021a6f64__nm_init() -> Arc<String> {
return Arc::new(String::from("this needs the capability "));
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k021a6f64() -> Arc<String> { __nm_konst(15713368323579217493u64, "k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k021a6f64", k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k021a6f64__nm_init) }

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4811fe39__nm_init() -> Tstrata_types_ErrorKind {
return Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4811fe39() -> Tstrata_types_ErrorKind { __nm_konst(9871906996742446298u64, "k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4811fe39", k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4811fe39__nm_init) }

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff__nm_init() -> Arc<String> {
return Arc::new(String::from("permission:capability:"));
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff() -> Arc<String> { __nm_konst(14473360340195648537u64, "k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff", k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k4ab351ff__nm_init) }

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k5ccd1fb5__nm_init() -> Arc<String> {
return Arc::new(String::from("does not hold "));
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k5ccd1fb5() -> Arc<String> { __nm_konst(4609610604839075947u64, "k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k5ccd1fb5", k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k5ccd1fb5__nm_init) }

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k67247c29__nm_init() -> Arc<String> {
return Arc::new(String::from("holds "));
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k67247c29() -> Arc<String> { __nm_konst(11486799474274354698u64, "k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k67247c29", k_strata_kernel_segments_require_capabilit_8ed3c02f_u_k67247c29__nm_init) }

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b() -> Tstrata_types_Result_bf6b37d9 { __nm_konst(14542937166117092326u64, "k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b", k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b__nm_init) }

pub fn k_strata_kernel_segments_suspended_c659b527_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_segments_Segment) -> u8 {
let mut v_0: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_1: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_2: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_12 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_0 = __f0.clone();
x_1 = k_strata_kernel_segments_reads_of_21f88d02_u(a0.f_5.clone(), a1.clone());
t_2 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_0.clone())) };
t_3 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_4 = k_strata_kernel_segments_holds_capability_2de2fb15_u(a0.clone(), t_2, t_3);
t_5 = ((t_4) ^ (1u8));
t_6 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_0)) };
t_7 = k_strata_kernel_segments_definer_problems_777608ef_u(a0, t_6, a1.f_2, a1.f_9, x_1);
t_8 = __nm_bofu(((({t_7}.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_beq(t_8, t_9);
t_11 = ((t_10) ^ (1u8));
r_12 = ((t_5) | (t_11));
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u(mut a0: Tstrata_types_Expr, mut a1: Tstrata_kernel_segments_Raw, mut a2: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_929602ba {
let mut v_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut v_1: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_2: Arc<String> = Arc::new(String::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: u8 = 0u8;
let mut t_5: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_7: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut r_9: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_28: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_29: Tstrata_types_Scope = Tstrata_types_Scope::__nm_zero();
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_33: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_40: Tstd_Map_3c33daee = Tstd_Map_3c33daee::__nm_zero();
let mut t_41: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_51: Arc<String> = Arc::new(String::new());
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Arc<String> = Arc::new(String::new());
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut r_60: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_67: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut t_68: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut v_69: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_70: Tstrata_kernel_segments_Raw = Tstrata_kernel_segments_Raw::__nm_zero();
let mut v_71: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_72: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_73: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_74: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_75: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_76: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut v_80: Arc<Vec<Tstrata_types_Expr>> = Arc::new(Vec::new());
let mut t_81: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_82: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_83: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_84: u64 = 0u64;
let mut t_85: u64 = 0u64;
let mut v_87: Tstrata_types_CmpOp = Tstrata_types_CmpOp::__nm_zero();
let mut v_88: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_89: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_90: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_91: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_92: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_95: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_96: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_97: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_98: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_99: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_102: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_103: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_104: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_105: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_106: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_107: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_108: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_109: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_110: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_111: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_112: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_113: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_114: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_115: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_116: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_117: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_118: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_119: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_120: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_121: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_122: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_123: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_124: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_125: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_126: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_127: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_128: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_129: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_130: Tstrata_types_ArithOp = Tstrata_types_ArithOp::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_132: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_133: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_134: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_135: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_136: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_137: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_138: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_139: Tstrata_types_DurationUnit = Tstrata_types_DurationUnit::__nm_zero();
let mut v_140: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_141: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_142: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_143: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_144: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut t_145: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut v_146: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_147: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
let mut r_148: Tstd_Tuple2_929602ba = Tstd_Tuple2_929602ba::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
v_0 = __f0;
r_148 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
{ let __nm_s = v_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
t_3 = k_strata_kernel_segments_walk_10df1aa9_u_kf64d5e1f();
t_4 = k_std_str_starts_with_27c40306_u(v_2.clone(), t_3);
if (t_4) != 0 {
t_5 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: 1u8, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_9 = Tstd_Tuple2_929602ba { f_0: t_5, f_1: a2 };
} else {
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_7 = k_std_set_insert_9d1a40e7_u(t_6, a1.f_0, v_2);
t_8 = Tstrata_kernel_segments_Raw { f_0: t_7, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_9 = Tstd_Tuple2_929602ba { f_0: t_8, f_1: a2 };
}
r_28 = r_9;
}
__nm_Tstrata_types_Scope::C1 => {
t_10 = k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9();
t_11 = k_strata_kernel_debug_types_Scope_973fbf08(v_1);
t_12 = __nm_cat(t_10, &*{t_11});
t_13 = k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae();
t_14 = __nm_cat(t_12, &*{t_13});
t_15 = __nm_cat(t_14, &*{v_2});
t_16 = k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377();
t_17 = __nm_cat(t_15, &*{t_16});
t_18 = { let mut __t = a2; let __v = t_17; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_28 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_18 };
}
__nm_Tstrata_types_Scope::C2 => {
t_19 = k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9();
t_20 = k_strata_kernel_debug_types_Scope_973fbf08(v_1);
t_21 = __nm_cat(t_19, &*{t_20});
t_22 = k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae();
t_23 = __nm_cat(t_21, &*{t_22});
t_24 = __nm_cat(t_23, &*{v_2});
t_25 = k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377();
t_26 = __nm_cat(t_24, &*{t_25});
t_27 = { let mut __t = a2; let __v = t_26; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_28 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_27 };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_28;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
v_29 = __f0;
v_30 = __f1;
v_31 = __f2;
{ let __nm_s = v_29.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_33 = k_std_set_insert_9d1a40e7_u(t_32, a1.f_0, v_30.clone());
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_set_empty_f00da84b();
x_36 = k_std_map_get_or_690a5eff_u(t_34, a1.f_2.clone(), v_30.clone(), t_35);
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_std_set_insert_9d1a40e7_u(t_38, x_36, v_31);
x_40 = k_std_map_insert_055606eb_u(t_37, a1.f_2, v_30, t_39);
t_41 = Tstrata_kernel_segments_Raw { f_0: x_33, f_1: a1.f_1, f_2: x_40, f_3: a1.f_3, f_4: a1.f_4 };
r_60 = Tstd_Tuple2_929602ba { f_0: t_41, f_1: a2 };
}
__nm_Tstrata_types_Scope::C1 => {
t_42 = k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9();
t_43 = k_strata_kernel_debug_types_Scope_973fbf08(v_29);
t_44 = __nm_cat(t_42, &*{t_43});
t_45 = k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae();
t_46 = __nm_cat(t_44, &*{t_45});
t_47 = __nm_cat(t_46, &*{v_30});
t_48 = k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377();
t_49 = __nm_cat(t_47, &*{t_48});
t_50 = { let mut __t = a2; let __v = t_49; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_60 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_50 };
}
__nm_Tstrata_types_Scope::C2 => {
t_51 = k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9();
t_52 = k_strata_kernel_debug_types_Scope_973fbf08(v_29);
t_53 = __nm_cat(t_51, &*{t_52});
t_54 = k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae();
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = __nm_cat(t_55, &*{v_30});
t_57 = k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377();
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = { let mut __t = a2; let __v = t_58; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_60 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_59 };
}
_ => {
__nm_trap();
}
}
}
r_148 = r_60;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
v_61 = __f0;
t_62 = k_strata_kernel_segments_walk_10df1aa9_u_k8bbb41d3();
t_63 = __nm_cat(t_62, &*{v_61});
t_64 = k_strata_kernel_segments_walk_10df1aa9_u_kd898d108();
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = { let mut __t = a2; let __v = t_65; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_148 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_66 };
}
__nm_Tstrata_types_Expr::C4 => {
t_67 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: 1u8, f_4: a1.f_4 };
r_148 = Tstd_Tuple2_929602ba { f_0: t_67, f_1: a2 };
}
__nm_Tstrata_types_Expr::C5 => {
t_68 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: 1u8 };
r_148 = Tstd_Tuple2_929602ba { f_0: t_68, f_1: a2 };
}
__nm_Tstrata_types_Expr::C6(__f0) => {
v_69 = __f0;
t_70 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: 1u8 };
r_148 = Tstd_Tuple2_929602ba { f_0: t_70, f_1: a2 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
v_71 = __f0;
t_72 = k_strata_kernel_segments_walk_10df1aa9_u(v_71, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_72.f_0, f_1: t_72.f_1 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
v_73 = __f0;
t_74 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
t_75 = t_74;
t_77 = 0u64;
t_78 = (v_73.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.segments.walk");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = v_73[__nm_ix(t_77)].clone();
t_75 = k_strata_kernel_segments_walk_10df1aa9_u(t_76, t_75.f_0, t_75.f_1);
t_77 = (t_77).wrapping_add(1u64);
}
r_148 = t_75;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
v_80 = __f0;
t_81 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
t_82 = t_81;
t_84 = 0u64;
t_85 = (v_80.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.segments.walk");
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = v_80[__nm_ix(t_84)].clone();
t_82 = k_strata_kernel_segments_walk_10df1aa9_u(t_83, t_82.f_0, t_82.f_1);
t_84 = (t_84).wrapping_add(1u64);
}
r_148 = t_82;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
v_87 = __f0;
v_88 = __f1;
v_89 = __f2;
t_90 = k_strata_kernel_segments_walk_10df1aa9_u(v_88, a1, a2);
t_91 = k_strata_kernel_segments_walk_10df1aa9_u(v_89, t_90.f_0, t_90.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_91.f_0, f_1: t_91.f_1 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
v_92 = __f0;
v_93 = __f1;
t_94 = k_strata_kernel_segments_walk_10df1aa9_u(v_92, a1, a2);
t_95 = k_strata_kernel_segments_walk_10df1aa9_u(v_93, t_94.f_0, t_94.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_95.f_0, f_1: t_95.f_1 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
v_96 = __f0;
t_97 = k_strata_kernel_segments_walk_10df1aa9_u(v_96, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_97.f_0, f_1: t_97.f_1 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
v_98 = __f0;
t_99 = k_strata_kernel_segments_walk_10df1aa9_u(v_98, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_99.f_0, f_1: t_99.f_1 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
v_100 = __f0;
t_101 = k_strata_kernel_segments_walk_10df1aa9_u(v_100, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_101.f_0, f_1: t_101.f_1 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
v_102 = __f0;
v_103 = __f1;
t_104 = k_strata_kernel_segments_walk_10df1aa9_u(v_102, a1, a2);
t_105 = k_strata_kernel_segments_walk_10df1aa9_u(v_103, t_104.f_0, t_104.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_105.f_0, f_1: t_105.f_1 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
v_106 = __f0;
v_107 = __f1;
t_108 = k_strata_kernel_segments_walk_10df1aa9_u(v_106, a1, a2);
t_109 = k_strata_kernel_segments_walk_10df1aa9_u(v_107, t_108.f_0, t_108.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_109.f_0, f_1: t_109.f_1 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
v_110 = __f0;
t_111 = k_strata_kernel_segments_walk_10df1aa9_u(v_110, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_111.f_0, f_1: t_111.f_1 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
v_112 = __f0;
t_113 = k_strata_kernel_segments_walk_10df1aa9_u(v_112, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_113.f_0, f_1: t_113.f_1 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
v_114 = __f0;
t_115 = k_strata_kernel_segments_walk_10df1aa9_u(v_114, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_115.f_0, f_1: t_115.f_1 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
v_116 = __f0;
v_117 = __f1;
v_118 = __f2;
v_119 = __f3;
t_120 = k_strata_kernel_segments_walk_10df1aa9_u(v_116, a1, a2);
t_121 = k_strata_kernel_segments_walk_10df1aa9_u(v_117, t_120.f_0, t_120.f_1);
t_122 = k_strata_kernel_segments_walk_10df1aa9_u(v_118, t_121.f_0, t_121.f_1);
t_123 = k_strata_kernel_segments_walk_10df1aa9_u(v_119, t_122.f_0, t_122.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_123.f_0, f_1: t_123.f_1 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
v_124 = __f0;
v_125 = __f1;
v_126 = __f2;
t_127 = k_strata_kernel_segments_walk_10df1aa9_u(v_124, a1, a2);
t_128 = k_strata_kernel_segments_walk_10df1aa9_u(v_125, t_127.f_0, t_127.f_1);
t_129 = k_strata_kernel_segments_walk_10df1aa9_u(v_126, t_128.f_0, t_128.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_129.f_0, f_1: t_129.f_1 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
v_130 = __f0;
v_131 = __f1;
v_132 = __f2;
t_133 = k_strata_kernel_segments_walk_10df1aa9_u(v_131, a1, a2);
t_134 = k_strata_kernel_segments_walk_10df1aa9_u(v_132, t_133.f_0, t_133.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_134.f_0, f_1: t_134.f_1 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
v_135 = __f0;
v_136 = __f1;
t_137 = k_strata_kernel_segments_walk_10df1aa9_u(v_135, a1, a2);
t_138 = k_strata_kernel_segments_walk_10df1aa9_u(v_136, t_137.f_0, t_137.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_138.f_0, f_1: t_138.f_1 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
v_139 = __f0;
v_140 = __f1;
t_141 = k_strata_kernel_segments_walk_10df1aa9_u(v_140, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_141.f_0, f_1: t_141.f_1 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
v_142 = __f0;
v_143 = __f1;
t_144 = k_strata_kernel_segments_walk_10df1aa9_u(v_142, a1, a2);
t_145 = k_strata_kernel_segments_walk_10df1aa9_u(v_143, t_144.f_0, t_144.f_1);
r_148 = Tstd_Tuple2_929602ba { f_0: t_145.f_0, f_1: t_145.f_1 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
v_146 = __f0;
t_147 = k_strata_kernel_segments_walk_10df1aa9_u(v_146, a1, a2);
r_148 = Tstd_Tuple2_929602ba { f_0: t_147.f_0, f_1: t_147.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_148;
}

fn k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae() -> Arc<String> { __nm_konst(16418674329869739131u64, "k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae", k_strata_kernel_segments_walk_10df1aa9_u_k3d749dae__nm_init) }

fn k_strata_kernel_segments_walk_10df1aa9_u_k8bbb41d3__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate reads param."));
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u_k8bbb41d3() -> Arc<String> { __nm_konst(13185242278245962688u64, "k_strata_kernel_segments_walk_10df1aa9_u_k8bbb41d3", k_strata_kernel_segments_walk_10df1aa9_u_k8bbb41d3__nm_init) }

fn k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377__nm_init() -> Arc<String> {
return Arc::new(String::from("; a segment predicate reads the record of the person, not old or new (SEG-002)"));
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377() -> Arc<String> { __nm_konst(16362327162362511896u64, "k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377", k_strata_kernel_segments_walk_10df1aa9_u_k8d3ae377__nm_init) }

fn k_strata_kernel_segments_walk_10df1aa9_u_kd898d108__nm_init() -> Arc<String> {
return Arc::new(String::from("; a segment predicate has no parameters (SEG-002)"));
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u_kd898d108() -> Arc<String> { __nm_konst(10056812835358799260u64, "k_strata_kernel_segments_walk_10df1aa9_u_kd898d108", k_strata_kernel_segments_walk_10df1aa9_u_kd898d108__nm_init) }

fn k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9__nm_init() -> Arc<String> {
return Arc::new(String::from("the predicate reads "));
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9() -> Arc<String> { __nm_konst(5787625247993030789u64, "k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9", k_strata_kernel_segments_walk_10df1aa9_u_kf2cbf2b9__nm_init) }

fn k_strata_kernel_segments_walk_10df1aa9_u_kf64d5e1f__nm_init() -> Arc<String> {
return Arc::new(String::from("$"));
}

pub fn k_strata_kernel_segments_walk_10df1aa9_u_kf64d5e1f() -> Arc<String> { __nm_konst(11248921692164280063u64, "k_strata_kernel_segments_walk_10df1aa9_u_kf64d5e1f", k_strata_kernel_segments_walk_10df1aa9_u_kf64d5e1f__nm_init) }

