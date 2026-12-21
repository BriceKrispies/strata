#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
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
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_2: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_3: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_5: Arc<dyn Fn(Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId>;
let mut t_6: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_7: u64;
let mut t_8: u64;
let mut t_10: Arc<Vec<Tstrata_types_ObjectTypeId>>;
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

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9() -> Arc<Vec<Tstrata_types_ObjectTypeId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9, k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9__nm_init)) }

pub fn k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_l_4(mut a0: Tstd_Tuple2_b29f2922) -> Tstrata_types_ObjectTypeId {
return a0.f_0;
}

pub fn k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(mut a0: u8) -> Arc<String> {
return __nm_tae585d326d10e59e();
}

pub fn k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(mut a0: u8) -> Arc<String> {
return __nm_t583d41e4c0547470();
}

pub fn k_strata_kernel_segments_affine_73531a67(mut a0: Tstrata_types_Expr) -> u8 {
let mut r_55: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C4 => {
r_55 = 1u8;
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_33: Tstrata_types_ArithOp;
let mut v_34: Tstrata_types_Expr;
let mut v_35: Tstrata_types_Expr;
let mut r_47: u8;
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
{ let __nm_s = v_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_ArithOp::C0 => {
let mut t_36: u8;
let mut t_37: u8;
let mut t_38: u8;
let mut t_39: u8;
let mut t_40: u8;
let mut t_41: u8;
let mut t_42: u8;
let mut t_43: u8;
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
let mut t_44: u8;
let mut t_45: u8;
let mut t_46: u8;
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
_ => {
r_55 = 0u8;
}
}
}
return r_55;
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_types_Expr) -> Tstrata_types_Result_971ee488 {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_c840c1c2;
let mut r_174: Tstrata_types_Result_971ee488;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_72d7be2b_u(t_0, a0.f_1.clone(), a1.clone());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<String>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_2 = k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c();
t_3 = __nm_cat(__nm_tfb432ed515d34abe(), &*{a1.f_0});
t_4 = { let mut __t = t_2; let __v = t_3; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_174 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C1(t_4)) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_5: Tstrata_types_ObjectTypeDef;
v_5 = __f0;
r_174 = k_strata_kernel_segments_analyze_3fa0f092_u_o0(a2, a0, v_5, a1);
}
_ => {
__nm_trap();
}
}
}
return r_174;
}

fn k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c, k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c__nm_init)) }

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_o0(mut a2: Tstrata_types_Expr, mut a0: Tstrata_types_TenantSchema, mut v_5: Tstrata_types_ObjectTypeDef, mut a1: Tstrata_types_ObjectTypeId) -> Tstrata_types_Result_971ee488 {
let mut x_6: Big;
let mut x_7: Arc<Vec<Arc<String>>>;
let mut t_8: Big;
let mut t_9: u8;
let mut r_17: Arc<Vec<Arc<String>>>;
let mut x_18: Arc<Vec<Arc<String>>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_20: Arc<Vec<Tstrata_types_RoleId>>;
let mut x_21: Tstd_Set_a4e5261e;
let mut t_22: Tstd_Set_284063f7;
let mut x_23: Tstrata_kernel_expr_TypeEnv;
let mut t_24: Tstrata_kernel_model_core_tenant_rule_language_TypeEnv;
let mut t_25: Tstrata_types_Result_5281cd8e;
let mut r_45: Arc<Vec<Arc<String>>>;
let mut x_46: Arc<Vec<Arc<String>>>;
let mut t_47: Tstd_Set_284063f7;
let mut t_48: Tstd_Map_3c33daee;
let mut x_49: Tstrata_kernel_segments_Raw;
let mut x_50: Tstd_Tuple2_929602ba;
let mut t_51: Tstd_Set_284063f7;
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_53: Tstd_Set_9f8c6afd;
let mut t_54: Tstd_Tuple2_bf336508;
let mut t_55: Tstd_Tuple2_bf336508;
let mut t_57: u64;
let mut t_58: u64;
let mut x_77: Tstd_Tuple2_bf336508;
let mut x_78: Arc<Vec<Arc<String>>>;
let mut t_79: Tstd_Map_3c33daee;
let mut t_80: Arc<Vec<Tstd_Tuple2_d023be05>>;
let mut t_81: Tstd_Map_2a33b0c7;
let mut t_82: Tstd_Tuple2_7237f1b6;
let mut t_83: Tstd_Tuple2_7237f1b6;
let mut t_85: u64;
let mut t_86: u64;
let mut x_145: Tstd_Tuple2_7237f1b6;
let mut t_146: Big;
let mut t_147: Big;
let mut t_148: u8;
let mut r_149: Big;
let mut x_150: Big;
let mut t_151: Big;
let mut t_152: u8;
let mut r_160: Arc<Vec<Arc<String>>>;
let mut x_161: Arc<Vec<Arc<String>>>;
let mut t_162: Big;
let mut t_163: Big;
let mut t_164: u8;
let mut r_173: Tstrata_types_Result_971ee488;
let mut r_174: Tstrata_types_Result_971ee488;
x_6 = k_strata_kernel_definitions_expr_nodes_9ca76adc(a2.clone());
x_7 = k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c();
t_8 = k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(0u8);
t_9 = __nm_blt(t_8, x_6.clone());
if (t_9) != 0 {
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Big;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
t_10 = __nm_bdec(x_6.clone());
t_11 = __nm_cat(__nm_t3b27867f31bb5622(), &*{t_10});
t_12 = __nm_cat(t_11, &*{" nodes, more than the maximum of "});
t_13 = k_strata_kernel_segments_MAX_PREDICATE_NOD_552f482f(0u8);
t_14 = __nm_bdec(t_13);
t_15 = __nm_cat(t_12, &*{t_14});
t_16 = __nm_cat(t_15, &*{" (SEG-004)"});
r_17 = { let mut __t = x_7; let __v = t_16; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
} else {
r_17 = x_7;
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_20 = k_std_map_keys_ba6a3fde(a0.f_2.clone());
x_21 = k_std_set_of_array_d69bd383_u(t_19, t_20);
t_22 = k_std_set_empty_f00da84b();
x_23 = Tstrata_kernel_expr_TypeEnv { f_0: v_5.f_2.clone(), f_1: t_22, f_2: x_21, f_3: a0.f_1.clone() };
t_24 = k_strata_kernel_expr_TypeEnv_as_type_env_e88174e3(x_23);
t_25 = k_strata_kernel_model_core_tenant_rule_lan_d4d3f9de_u(a2.clone(), t_24);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5281cd8e::C0(__f0) => {
let mut v_26: Tstrata_types_Shape;
let mut r_42: Arc<Vec<Arc<String>>>;
v_26 = __f0;
{ let __nm_s = v_26.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Shape::C0 => {
r_42 = x_18;
}
__nm_Tstrata_types_Shape::C6 => {
r_42 = x_18;
}
_ => {
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
t_27 = k_strata_kernel_debug_types_Shape_d236c0b5(v_26);
t_28 = __nm_cat(__nm_t0c8621faaa6c3ba8(), &*{t_27});
t_29 = __nm_cat(t_28, &*{", not a truth value"});
r_42 = { let mut __t = x_18; let __v = t_29; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
}
}
r_45 = r_42;
}
__nm_Tstrata_types_Result_5281cd8e::C1(__f0) => {
let mut v_43: Arc<String>;
let mut t_44: Arc<String>;
v_43 = __f0;
t_44 = __nm_cat(__nm_t9230112b95c27e13(), &*{v_43});
r_45 = { let mut __t = x_18; let __v = t_44; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = k_std_set_empty_f00da84b();
t_48 = k_std_map_empty_a0bc9526();
x_49 = Tstrata_kernel_segments_Raw { f_0: t_47, f_1: 0u8, f_2: t_48, f_3: 0u8, f_4: 0u8 };
x_50 = k_strata_kernel_segments_walk_10df1aa9_u(a2.clone(), x_49, x_46);
t_51 = x_50.f_0.f_0.clone();
t_52 = k_std_set_elements_d9bfcab4(t_51);
t_53 = k_std_set_empty_2e508217();
t_54 = Tstd_Tuple2_bf336508 { f_0: t_53, f_1: x_50.f_1 };
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_52.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.segments.analyze");
let mut t_56: Arc<String>;
let mut t_60: Tstrata_types_Result_b389dc1d;
let mut r_76: Tstd_Tuple2_bf336508;
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_52[__nm_ix(t_57)].clone();
t_60 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_56.clone());
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_61: Tstrata_types_FieldId;
v_61 = __f0;
r_76 = k_strata_kernel_segments_analyze_3fa0f092_u_o1(v_5.clone(), v_61, t_55, a1.clone(), t_56);
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<Vec<Arc<String>>>;
t_72 = __nm_cat(__nm_t65e27d27df0983a1(), &*{a1.f_0.as_str()});
t_73 = __nm_cat(t_72, &*{"."});
t_74 = __nm_cat(t_73, &*{t_56});
t_75 = { let mut __t = t_55.f_1; let __v = t_74; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_76 = Tstd_Tuple2_bf336508 { f_0: t_55.f_0, f_1: t_75 };
}
_ => {
__nm_trap();
}
}
}
t_55 = r_76;
t_57 = (t_57).wrapping_add(1u64);
}
x_77 = t_55;
x_78 = x_77.f_1;
t_79 = x_50.f_0.f_2.clone();
t_80 = k_std_map_entries_ba35008f(t_79);
t_81 = k_std_map_empty_c321d8e6();
t_82 = Tstd_Tuple2_7237f1b6 { f_0: t_81, f_1: x_78 };
t_83 = t_82;
t_85 = 0u64;
t_86 = (t_80.len() as u64);
'l_L_87: loop {
__nm_tick("strata.kernel.segments.analyze");
let mut t_84: Tstd_Tuple2_d023be05;
let mut t_88: Tstrata_types_Result_b389dc1d;
let mut r_144: Tstd_Tuple2_7237f1b6;
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = t_80[__nm_ix(t_85)].clone();
t_88 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_84.f_0.clone());
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_89: Tstrata_types_FieldId;
v_89 = __f0;
r_144 = k_strata_kernel_segments_analyze_3fa0f092_u_o2(v_5.clone(), v_89, a1.clone(), t_84, t_83, a0.clone());
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
r_144 = Tstd_Tuple2_7237f1b6 { f_0: t_83.f_0, f_1: t_83.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_83 = r_144;
t_85 = (t_85).wrapping_add(1u64);
}
x_145 = t_83;
t_146 = k_std_map_size_65c2ccaf(x_145.f_0.clone());
t_147 = Big::S(0i64);
t_148 = __nm_beq(t_146, t_147);
if (t_148) != 0 {
r_149 = Big::S(0i64);
} else {
r_149 = Big::S(1i64);
}
x_150 = r_149;
t_151 = k_strata_kernel_segments_MAX_HOPS_e209aa89(0u8);
t_152 = __nm_blt(t_151, x_150.clone());
if (t_152) != 0 {
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Arc<String>;
let mut t_156: Big;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
t_153 = __nm_bdec(x_150);
t_154 = __nm_cat(__nm_t18959fcf9a6e37bc(), &*{t_153});
t_155 = __nm_cat(t_154, &*{" references from the subject record, more than "});
t_156 = k_strata_kernel_segments_MAX_HOPS_e209aa89(0u8);
t_157 = __nm_bdec(t_156);
t_158 = __nm_cat(t_155, &*{t_157});
t_159 = __nm_cat(t_158, &*{" (SEG-004)"});
r_160 = { let mut __t = x_145.f_1; let __v = t_159; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
} else {
r_160 = x_145.f_1;
}
x_161 = r_160;
t_162 = __nm_bofu((((x_161.len() as u64)) as u128));
t_163 = Big::S(0i64);
t_164 = __nm_beq(t_162, t_163);
if (t_164) != 0 {
let mut t_165: u8;
let mut t_166: u8;
let mut t_167: u8;
let mut t_168: Tstrata_kernel_segments_Reads;
let mut t_169: u8;
let mut t_170: u8;
let mut t_171: u8;
let mut t_172: Tstrata_kernel_segments_Analysis;
t_165 = x_50.f_0.f_1.clone();
t_166 = x_50.f_0.f_3.clone();
t_167 = x_50.f_0.f_4.clone();
t_168 = Tstrata_kernel_segments_Reads { f_0: x_77.f_0, f_1: t_165, f_2: x_145.f_0, f_3: t_166, f_4: t_167, f_5: x_6 };
t_169 = x_50.f_0.f_3;
t_170 = k_strata_kernel_segments_indexable_a5e848cd(a2);
t_171 = ((t_169) & (t_170));
t_172 = Tstrata_kernel_segments_Analysis { f_0: t_168, f_1: t_171 };
r_173 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C0(t_172)) };
} else {
r_173 = Tstrata_types_Result_971ee488 { v: Arc::new(__nm_Tstrata_types_Result_971ee488::C1(x_161)) };
}
r_174 = r_173;
return r_174;
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_o1(mut v_5: Tstrata_types_ObjectTypeDef, mut v_61: Tstrata_types_FieldId, mut t_55: Tstd_Tuple2_bf336508, mut a1: Tstrata_types_ObjectTypeId, mut t_56: Arc<String>) -> Tstd_Tuple2_bf336508 {
let mut t_62: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_63: u8;
let mut r_70: Tstd_Tuple2_bf336508;
let mut r_76: Tstd_Tuple2_bf336508;
t_62 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_63 = k_std_map_has_e02d1ba1_u(t_62, v_5.f_2, v_61.clone());
if (t_63) != 0 {
let mut t_64: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_65: Tstd_Set_9f8c6afd;
t_64 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_65 = k_std_set_insert_7629e770_u(t_64, t_55.f_0, v_61);
r_70 = Tstd_Tuple2_bf336508 { f_0: t_65, f_1: t_55.f_1 };
} else {
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<Vec<Arc<String>>>;
t_66 = __nm_cat(__nm_t65e27d27df0983a1(), &*{a1.f_0});
t_67 = __nm_cat(t_66, &*{"."});
t_68 = __nm_cat(t_67, &*{t_56});
t_69 = { let mut __t = t_55.f_1; let __v = t_68; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_70 = Tstd_Tuple2_bf336508 { f_0: t_55.f_0, f_1: t_69 };
}
r_76 = r_70;
return r_76;
}

pub fn k_strata_kernel_segments_analyze_3fa0f092_u_o2(mut v_5: Tstrata_types_ObjectTypeDef, mut v_89: Tstrata_types_FieldId, mut a1: Tstrata_types_ObjectTypeId, mut t_84: Tstd_Tuple2_d023be05, mut t_83: Tstd_Tuple2_7237f1b6, mut a0: Tstrata_types_TenantSchema) -> Tstd_Tuple2_7237f1b6 {
let mut t_90: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_91: Tstd_Option_0e9265c3;
let mut r_100: Tstd_Option_e247e6e2;
let mut x_101: Tstd_Option_e247e6e2;
let mut r_142: Tstd_Tuple2_7237f1b6;
let mut r_144: Tstd_Tuple2_7237f1b6;
t_90 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_91 = k_std_map_get_57f6cd71_u(t_90, v_5.f_2, v_89.clone());
{ let __nm_s = t_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_100 = __nm_c6a9e8e51cbb18f01();
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_92: Tstrata_types_FieldDef;
let mut r_99: Tstd_Option_e247e6e2;
v_92 = __f0;
{ let __nm_s = v_92.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_93: Tstrata_types_ObjectTypeId;
v_93 = __f0;
r_99 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_93)) };
}
_ => {
r_99 = __nm_c6a9e8e51cbb18f01();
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
x_101 = r_100;
{ let __nm_s = x_101;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Arc<Vec<Arc<String>>>;
t_102 = __nm_cat(a1.f_0, &*{"."});
t_103 = __nm_cat(t_102, &*{t_84.f_0});
t_104 = __nm_cat(t_103, &*{" is not a reference to one record (SEG-002)"});
t_105 = { let mut __t = t_83.f_1; let __v = t_104; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_142 = Tstd_Tuple2_7237f1b6 { f_0: t_83.f_0, f_1: t_105 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_106: Tstrata_types_ObjectTypeId;
let mut t_107: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_108: Tstd_Option_c840c1c2;
let mut r_141: Tstd_Tuple2_7237f1b6;
v_106 = __f0;
t_107 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_108 = k_std_map_get_72d7be2b_u(t_107, a0.f_1, v_106.clone());
{ let __nm_s = x_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_109: Arc<String>;
let mut t_110: Arc<Vec<Arc<String>>>;
t_109 = __nm_cat(__nm_t28c996166ebda0a9(), &*{v_106.f_0});
t_110 = { let mut __t = t_83.f_1; let __v = t_109; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_141 = Tstd_Tuple2_7237f1b6 { f_0: t_83.f_0, f_1: t_110 };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_111: Tstrata_types_ObjectTypeDef;
let mut t_112: Arc<Vec<Arc<String>>>;
let mut t_113: Tstd_Set_9f8c6afd;
let mut t_114: Tstd_Tuple2_bf336508;
let mut t_115: Tstd_Tuple2_bf336508;
let mut t_117: u64;
let mut t_118: u64;
let mut x_137: Tstd_Tuple2_bf336508;
let mut t_138: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_139: Tstd_Tuple2_b29f2922;
let mut t_140: Tstd_Map_2a33b0c7;
v_111 = __f0;
t_112 = k_std_set_elements_d9bfcab4(t_84.f_1);
t_113 = k_std_set_empty_2e508217();
t_114 = Tstd_Tuple2_bf336508 { f_0: t_113, f_1: t_83.f_1 };
t_115 = t_114;
t_117 = 0u64;
t_118 = (t_112.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.segments.analyze");
let mut t_116: Arc<String>;
let mut t_120: Tstrata_types_Result_b389dc1d;
let mut r_136: Tstd_Tuple2_bf336508;
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = t_112[__nm_ix(t_117)].clone();
t_120 = k_strata_kernel_model_FieldId_new_e8fb91f0(t_116.clone());
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_121: Tstrata_types_FieldId;
let mut t_122: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_123: u8;
let mut r_130: Tstd_Tuple2_bf336508;
v_121 = __f0;
t_122 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_123 = k_std_map_has_e02d1ba1_u(t_122, v_111.f_2.clone(), v_121.clone());
if (t_123) != 0 {
let mut t_124: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_125: Tstd_Set_9f8c6afd;
t_124 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_125 = k_std_set_insert_7629e770_u(t_124, t_115.f_0, v_121);
r_130 = Tstd_Tuple2_bf336508 { f_0: t_125, f_1: t_115.f_1 };
} else {
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<Vec<Arc<String>>>;
t_126 = __nm_cat(__nm_t65e27d27df0983a1(), &*{v_106.f_0.as_str()});
t_127 = __nm_cat(t_126, &*{"."});
t_128 = __nm_cat(t_127, &*{t_116});
t_129 = { let mut __t = t_115.f_1; let __v = t_128; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_130 = Tstd_Tuple2_bf336508 { f_0: t_115.f_0, f_1: t_129 };
}
r_136 = r_130;
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut t_132: Arc<String>;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<Vec<Arc<String>>>;
t_132 = __nm_cat(__nm_t65e27d27df0983a1(), &*{v_106.f_0.as_str()});
t_133 = __nm_cat(t_132, &*{"."});
t_134 = __nm_cat(t_133, &*{t_116});
t_135 = { let mut __t = t_115.f_1; let __v = t_134; __nm_push("strata.kernel.segments.analyze", &mut __t, __v); __t };
r_136 = Tstd_Tuple2_bf336508 { f_0: t_115.f_0, f_1: t_135 };
}
_ => {
__nm_trap();
}
}
}
t_115 = r_136;
t_117 = (t_117).wrapping_add(1u64);
}
x_137 = t_115;
t_138 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_139 = Tstd_Tuple2_b29f2922 { f_0: v_106, f_1: x_137.f_0 };
t_140 = k_std_map_insert_3faa3e4d_u(t_138, t_83.f_0, v_89, t_139);
r_141 = Tstd_Tuple2_7237f1b6 { f_0: t_140, f_1: x_137.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_142 = r_141;
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
return r_144;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_types_ObjectTypeId, mut a3: Tstrata_types_FieldId, mut a4: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_1: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_4: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>;
let mut t_5: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_6: u64;
let mut t_7: u64;
let mut t_9: Tstd_Tuple2_8f02d251;
let mut t_10: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_11: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_13: u64;
let mut t_14: u64;
let mut t_24: Tstd_Set_ea0251ef;
let mut t_25: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_26: Arc<Vec<Arc<String>>>;
let mut t_27: Arc<Vec<Arc<String>>>;
let mut t_29: u64;
let mut t_30: u64;
let mut t_39: Arc<Vec<Arc<String>>>;
let mut t_41: u64;
let mut t_42: u64;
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
let mut t_12: Tstd_Tuple2_b29f2922;
let mut t_16: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>;
let mut t_20: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_21: u64;
let mut t_22: u64;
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
let mut t_28: Tstrata_types_ObjectTypeId;
let mut t_32: Tstrata_types_Action;
let mut t_33: Tstrata_types_Resource;
let mut t_34: u8;
let mut t_35: u8;
let mut r_38: Arc<Vec<Arc<String>>>;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
t_32 = __nm_cd8553772cad69445();
t_33 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_28.clone())) };
t_34 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.clone(), a1.clone(), t_32, t_33);
t_35 = ((t_34) ^ (1u8));
if (t_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
t_36 = __nm_cat(__nm_tecbb2ffbf6e98783(), &*{t_28.f_0});
t_37 = __nm_cat(t_36, &*{", which the predicate reads (SEG-005)"});
r_38 = { let mut __t = t_27; let __v = t_37; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_38 = t_27;
}
t_27 = r_38;
t_29 = (t_29).wrapping_add(1u64);
}
t_39 = t_27;
t_41 = 0u64;
t_42 = (t_11.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.segments.definer_problems");
let mut t_40: Tstd_Tuple2_8f02d251;
let mut t_44: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_45: Tstd_Map_8000f1a8;
let mut t_46: Tstd_Option_c840c1c2;
let mut r_54: u8;
let mut r_60: Arc<Vec<Arc<String>>>;
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_11[__nm_ix(t_41)].clone();
t_44 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_45 = a0.f_5.f_1.clone();
t_46 = k_std_map_get_72d7be2b_u(t_44, t_45, t_40.f_0.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_54 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_47: Tstrata_types_ObjectTypeDef;
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_49: Tstd_Option_0e9265c3;
let mut r_53: u8;
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_49 = k_std_map_get_57f6cd71_u(t_48, v_47.f_2, t_40.f_1.clone());
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_53 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_50: Tstrata_types_FieldDef;
let mut r_52: u8;
v_50 = __f0;
{ let __nm_s = v_50.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_52 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_52 = 1u8;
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
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
if (r_54) != 0 {
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
t_55 = t_40.f_0.f_0;
t_56 = __nm_cat(t_55, &*{"."});
t_57 = t_40.f_1.f_0;
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{" has a read rule, so who may see it depends on the reader; a segment may not name it (SEG-005)"});
r_60 = { let mut __t = t_39; let __v = t_59; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_60 = t_39;
}
t_39 = r_60;
t_41 = (t_41).wrapping_add(1u64);
}
return t_39;
}

fn k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4, k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4__nm_init)) }

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_l_17(mut cp_18: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_18, f_1: a0 };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_u_l_2(mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_3, f_1: a0 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_0: Arc<Vec<Big>>;
let mut x_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<Vec<u8>>;
let mut x_7: Arc<Vec<u8>>;
let mut t_8: Big;
let mut t_21: Arc<dyn Fn(Big) -> u8>;
let mut x_22: Arc<Vec<u8>>;
let mut t_23: Arc<Vec<Big>>;
let mut t_24: Arc<Vec<Big>>;
let mut t_26: u64;
let mut t_27: u64;
let mut x_48: Arc<Vec<Big>>;
let mut x_49: Arc<String>;
let mut t_50: Big;
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: u64;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: Big;
let mut t_59: u64;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: u64;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: u64;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Big;
let mut t_78: Big;
let mut t_79: Big;
let mut t_80: u64;
let mut t_81: Arc<String>;
let mut x_82: Arc<String>;
let mut t_83: Tstrata_types_Uuid;
t_0 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7();
x_1 = k_std_unicode_encode_7dd1ca56(t_0);
t_2 = __nm_cat(__nm_tf04213134e2030ff(), &*{x_1.as_str()});
t_3 = __nm_cat(t_2, &*{a0.f_0});
t_4 = __nm_cat(t_3, &*{x_1});
t_5 = __nm_cat(t_4, &*{a1.f_0});
t_6 = k_std_str_bytes_33c0a508(t_5);
x_7 = k_std_crypto_sha256_49443120(t_6);
t_8 = Big::S(16i64);
t_21 = { let __c0 = x_7; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_22 = k_std_array_tabulate_bd59c5d5_u(t_8, t_21);
t_23 = k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5();
t_24 = t_23;
t_26 = 0u64;
t_27 = (x_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
let mut t_25: u8;
let mut t_29: Big;
let mut t_30: u8;
let mut t_31: u8;
let mut x_32: Big;
let mut t_33: u8;
let mut x_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_39: Big;
let mut x_40: Big;
let mut t_41: Big;
let mut t_42: u8;
let mut r_45: Big;
let mut x_46: Big;
let mut t_47: Arc<Vec<Big>>;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = x_22[__nm_ix(t_26)].clone();
t_29 = Big::S(4i64);
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_29.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"u8 out of range"});
} else {
}
t_30 = ((__nm_btos(t_29)) as u8);
if ((((t_30) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"shift amount out of range"});
} else {
}
t_31 = (t_25).wrapping_shr((t_30) as u32);
x_32 = __nm_bofu(((t_31) as u128));
t_33 = ((t_25) & (15u8));
x_34 = __nm_bofu(((t_33) as u128));
t_35 = Big::S(10i64);
t_36 = __nm_blt(x_32.clone(), t_35);
if (t_36) != 0 {
let mut t_37: Big;
t_37 = Big::S(48i64);
r_39 = __nm_badd(x_32, t_37);
} else {
let mut t_38: Big;
t_38 = Big::S(87i64);
r_39 = __nm_badd(x_32, t_38);
}
x_40 = r_39;
t_41 = Big::S(10i64);
t_42 = __nm_blt(x_34.clone(), t_41);
if (t_42) != 0 {
let mut t_43: Big;
t_43 = Big::S(48i64);
r_45 = __nm_badd(x_34, t_43);
} else {
let mut t_44: Big;
t_44 = Big::S(87i64);
r_45 = __nm_badd(x_34, t_44);
}
x_46 = r_45;
t_47 = { let mut __t = t_24; let __v = x_40; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_24 = { let mut __t = t_47; let __v = x_46; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_26 = (t_26).wrapping_add(1u64);
}
x_48 = t_24;
x_49 = k_std_unicode_encode_7dd1ca56(x_48);
t_50 = Big::S(0i64);
t_51 = Big::S(8i64);
t_52 = __nm_bofu(((__nm_sblen(&*{x_49.as_str()})) as u128));
if (((__nm_blt(t_50.clone(), Big::S(0i64))) | (((__nm_blt(t_51.clone(), Big::S(0i64))) | (((__nm_blt(t_52.clone(), t_50.clone())) | (__nm_blt(__nm_bsub(t_52.clone(), t_50.clone()), t_51.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_53 = (((__nm_btos(t_50.clone())) as u64)).wrapping_add(((__nm_btos(t_51.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.as_str()}, ((__nm_btos(t_50.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.as_str()}, t_53)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_54 = __nm_sslice(&*{x_49.as_str()}, ((__nm_btos(t_50)) as u64), ((__nm_btos(t_51)) as u64));
t_55 = __nm_cat(t_54, &*{"-"});
t_56 = Big::S(8i64);
t_57 = Big::S(4i64);
t_58 = __nm_bofu(((__nm_sblen(&*{x_49.as_str()})) as u128));
if (((__nm_blt(t_56.clone(), Big::S(0i64))) | (((__nm_blt(t_57.clone(), Big::S(0i64))) | (((__nm_blt(t_58.clone(), t_56.clone())) | (__nm_blt(__nm_bsub(t_58.clone(), t_56.clone()), t_57.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_59 = (((__nm_btos(t_56.clone())) as u64)).wrapping_add(((__nm_btos(t_57.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.as_str()}, ((__nm_btos(t_56.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.as_str()}, t_59)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_60 = __nm_sslice(&*{x_49.as_str()}, ((__nm_btos(t_56)) as u64), ((__nm_btos(t_57)) as u64));
t_61 = __nm_cat(t_55, &*{t_60});
t_62 = __nm_cat(t_61, &*{"-"});
t_63 = Big::S(12i64);
t_64 = Big::S(4i64);
t_65 = __nm_bofu(((__nm_sblen(&*{x_49.as_str()})) as u128));
if (((__nm_blt(t_63.clone(), Big::S(0i64))) | (((__nm_blt(t_64.clone(), Big::S(0i64))) | (((__nm_blt(t_65.clone(), t_63.clone())) | (__nm_blt(__nm_bsub(t_65.clone(), t_63.clone()), t_64.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_66 = (((__nm_btos(t_63.clone())) as u64)).wrapping_add(((__nm_btos(t_64.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.as_str()}, ((__nm_btos(t_63.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.as_str()}, t_66)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_67 = __nm_sslice(&*{x_49.as_str()}, ((__nm_btos(t_63)) as u64), ((__nm_btos(t_64)) as u64));
t_68 = __nm_cat(t_62, &*{t_67});
t_69 = __nm_cat(t_68, &*{"-"});
t_70 = Big::S(16i64);
t_71 = Big::S(4i64);
t_72 = __nm_bofu(((__nm_sblen(&*{x_49.as_str()})) as u128));
if (((__nm_blt(t_70.clone(), Big::S(0i64))) | (((__nm_blt(t_71.clone(), Big::S(0i64))) | (((__nm_blt(t_72.clone(), t_70.clone())) | (__nm_blt(__nm_bsub(t_72.clone(), t_70.clone()), t_71.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_73 = (((__nm_btos(t_70.clone())) as u64)).wrapping_add(((__nm_btos(t_71.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.as_str()}, ((__nm_btos(t_70.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.as_str()}, t_73)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_74 = __nm_sslice(&*{x_49.as_str()}, ((__nm_btos(t_70)) as u64), ((__nm_btos(t_71)) as u64));
t_75 = __nm_cat(t_69, &*{t_74});
t_76 = __nm_cat(t_75, &*{"-"});
t_77 = Big::S(20i64);
t_78 = Big::S(12i64);
t_79 = __nm_bofu(((__nm_sblen(&*{x_49.as_str()})) as u128));
if (((__nm_blt(t_77.clone(), Big::S(0i64))) | (((__nm_blt(t_78.clone(), Big::S(0i64))) | (((__nm_blt(t_79.clone(), t_77.clone())) | (__nm_blt(__nm_bsub(t_79.clone(), t_77.clone()), t_78.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_80 = (((__nm_btos(t_77.clone())) as u64)).wrapping_add(((__nm_btos(t_78.clone())) as u64));
if ((((((__nm_sbound(&*{x_49.as_str()}, ((__nm_btos(t_77.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_49.as_str()}, t_80)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_81 = __nm_sslice(&*{x_49}, ((__nm_btos(t_77)) as u64), ((__nm_btos(t_78)) as u64));
x_82 = __nm_cat(t_76, &*{t_81});
t_83 = Tstrata_types_Uuid { f_0: x_82 };
return Tstrata_types_SegmentId { f_0: t_83 };
}

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5, k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5__nm_init)) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7, k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7__nm_init)) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_u_l_9(mut cp_10: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_11: Big;
let mut x_12: u8;
let mut t_13: Big;
let mut t_14: u8;
let mut r_20: u8;
t_11 = __nm_bofu((((cp_10.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_11, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"array: out of bounds"});
} else {
}
x_12 = {cp_10}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_13 = Big::S(6i64);
t_14 = __nm_beq(a0.clone(), t_13);
if (t_14) != 0 {
let mut t_15: u8;
t_15 = ((x_12) & (15u8));
r_20 = ((t_15) | (128u8));
} else {
let mut t_16: Big;
let mut t_17: u8;
let mut r_19: u8;
t_16 = Big::S(8i64);
t_17 = __nm_beq(a0, t_16);
if (t_17) != 0 {
let mut t_18: u8;
t_18 = ((x_12) & (63u8));
r_19 = ((t_18) | (128u8));
} else {
r_19 = x_12;
}
r_20 = r_19;
}
return r_20;
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_u(mut a0: Tstrata_types_TenantId, mut a1: Tstrata_types_SegmentKey, mut a2: Tstrata_types_SegmentDecl, mut a3: Tstd_Option_e67dac91, mut a4: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_0: Arc<String>;
let mut t_1: Tstrata_types_Result_51e0da99;
let mut r_13: Tstrata_types_Result_c4b92de2;
t_0 = a2.f_2.f_0;
t_1 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_2: Tstrata_types_Expr;
let mut r_4: Tstrata_types_Result_b389dc1d;
let mut x_5: Tstrata_types_Result_b389dc1d;
let mut r_11: Tstrata_types_Result_c4b92de2;
v_2 = __f0;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_4 = k_strata_kernel_model_FieldId_new_e8fb91f0(__nm_tc53076276e0c0460());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_3: Tstrata_types_FieldId;
v_3 = __f0;
r_4 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_3)) };
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_6: Tstrata_types_FieldId;
let mut t_7: Tstrata_types_SegmentId;
let mut t_8: Tstrata_kernel_segments_Definition;
v_6 = __f0;
t_7 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(a0, a1);
t_8 = Tstrata_kernel_segments_Definition { f_0: t_7, f_1: a2.f_0, f_2: a2.f_1, f_3: v_2, f_4: a2.f_3, f_5: v_6, f_6: a4 };
r_11 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_8)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_9: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_10: Arc<String>;
v_9 = __f0;
t_10 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_9);
r_11 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_10)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_11;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_12: Arc<String>;
v_12 = __f0;
r_13 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_Grant;
let mut t_1: Tstd_Set_1aa56dfa;
t_0 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a2)) };
t_1 = k_std_set_singleton_448112f6(t_0);
return k_strata_kernel_rules_holds_any_eacfda35_u(a0, a1, t_1);
}

pub fn k_strata_kernel_segments_indexable_a5e848cd(mut a0: Tstrata_types_Expr) -> u8 {
'l_tail: loop {
__nm_tick("strata.kernel.segments.indexable");
let mut r_73: u8;
let mut tcp_a0: Tstrata_types_Expr;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C4 => {
r_73 = 0u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_8: Tstrata_types_Expr;
v_8 = __f0;
tcp_a0 = v_8;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_9: Arc<Vec<Tstrata_types_Expr>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_indexable_a5e848cd(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_73 = k_std_array_all_67116d46_u(t_10, v_9);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Expr>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_indexable_a5e848cd(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_73 = k_std_array_all_67116d46_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_14: Tstrata_types_Expr;
let mut v_15: Tstrata_types_Expr;
let mut t_16: u8;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut t_20: u8;
let mut t_21: u8;
let mut t_22: u8;
let mut t_23: u8;
let mut t_24: u8;
let mut t_25: u8;
let mut t_26: u8;
let mut t_27: u8;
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
let mut v_28: Tstrata_types_Expr;
let mut v_29: Tstrata_types_Expr;
let mut t_30: u8;
let mut t_31: u8;
v_28 = __f0;
v_29 = __f1;
t_30 = k_strata_kernel_segments_indexable_a5e848cd(v_28);
t_31 = k_strata_kernel_segments_indexable_a5e848cd(v_29);
r_73 = ((t_30) & (t_31));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_32: Tstrata_types_Expr;
v_32 = __f0;
tcp_a0 = v_32;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_33: Tstrata_types_Expr;
v_33 = __f0;
tcp_a0 = v_33;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_34: Tstrata_types_Expr;
v_34 = __f0;
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_35: Tstrata_types_Expr;
let mut v_36: Tstrata_types_Expr;
let mut t_37: u8;
let mut t_38: u8;
v_35 = __f0;
v_36 = __f1;
t_37 = k_strata_kernel_segments_indexable_a5e848cd(v_35);
t_38 = k_strata_kernel_segments_indexable_a5e848cd(v_36);
r_73 = ((t_37) & (t_38));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_39: Tstrata_types_Expr;
let mut v_40: Tstrata_types_Expr;
let mut t_41: u8;
let mut t_42: u8;
v_39 = __f0;
v_40 = __f1;
t_41 = k_strata_kernel_segments_indexable_a5e848cd(v_39);
t_42 = k_strata_kernel_segments_indexable_a5e848cd(v_40);
r_73 = ((t_41) & (t_42));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_43: Tstrata_types_Expr;
v_43 = __f0;
tcp_a0 = v_43;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_44: Tstrata_types_Expr;
v_44 = __f0;
tcp_a0 = v_44;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_45: Tstrata_types_Expr;
v_45 = __f0;
tcp_a0 = v_45;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
r_73 = 0u8;
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_50: Tstrata_types_Expr;
let mut v_51: Tstrata_types_Expr;
let mut v_52: Tstrata_types_Expr;
let mut t_53: u8;
let mut t_54: u8;
let mut t_55: u8;
let mut t_56: u8;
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
let mut v_58: Tstrata_types_Expr;
let mut v_59: Tstrata_types_Expr;
let mut t_60: u8;
let mut t_61: u8;
v_58 = __f1;
v_59 = __f2;
t_60 = k_strata_kernel_segments_indexable_a5e848cd(v_58);
t_61 = k_strata_kernel_segments_indexable_a5e848cd(v_59);
r_73 = ((t_60) & (t_61));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_62: Tstrata_types_Expr;
let mut v_63: Tstrata_types_Expr;
let mut t_64: u8;
let mut t_65: u8;
v_62 = __f0;
v_63 = __f1;
t_64 = k_strata_kernel_segments_indexable_a5e848cd(v_62);
t_65 = k_strata_kernel_segments_indexable_a5e848cd(v_63);
r_73 = ((t_64) & (t_65));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_67: Tstrata_types_Expr;
v_67 = __f1;
tcp_a0 = v_67;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_68: Tstrata_types_Expr;
let mut v_69: Tstrata_types_Expr;
let mut t_70: u8;
let mut t_71: u8;
v_68 = __f0;
v_69 = __f1;
t_70 = k_strata_kernel_segments_indexable_a5e848cd(v_68);
t_71 = k_strata_kernel_segments_indexable_a5e848cd(v_69);
r_73 = ((t_70) & (t_71));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_72: Tstrata_types_Expr;
v_72 = __f0;
tcp_a0 = v_72;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
r_73 = 1u8;
}
}
}
return r_73;
}
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_kernel_rules_Lookup, mut a2: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
let mut r_33: Tstrata_types_Result_0fb4ac60;
{ let __nm_s = a2.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
let mut v_0: Tstrata_types_RecordId;
let mut t_1: Tstrata_types_Result_0fb4ac60;
let mut r_11: Tstrata_types_Result_0fb4ac60;
v_0 = __f0;
t_1 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(a1, a0.f_2, v_0);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_2: Tstd_Option_f8e46209;
let mut r_9: Tstd_Option_f8e46209;
v_2 = __f0;
{ let __nm_s = v_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_9 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_3: Tstrata_types_Record;
let mut t_4: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>;
let mut t_5: Tstd_Option_1e1b3699;
let mut t_6: Tstd_Option_1e1b3699;
let mut t_7: u8;
let mut r_8: Tstd_Option_f8e46209;
v_3 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_5 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_3.clone(), a0.f_9);
t_6 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a2.f_1)) };
t_7 = k_std_Option_eq_07407058_u(t_4, t_5, t_6);
if (t_7) != 0 {
r_8 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_3)) };
} else {
r_8 = __nm_c2ad431bdd3230290();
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
let mut v_10: Tstrata_types_DomainError;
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
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Value;
let mut t_14: Tstrata_types_Result_ead41353;
let mut r_32: Tstrata_types_Result_0fb4ac60;
t_12 = a2.f_1.f_0.clone();
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_12)) };
t_14 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(a1, a0.f_2, a0.f_9.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_15: Arc<Vec<Tstrata_types_Record>>;
let mut t_16: Tstd_Option_f8e46209;
let mut t_17: Tstd_Option_f8e46209;
let mut t_19: u64;
let mut t_20: u64;
let mut r_30: Tstd_Option_f8e46209;
v_15 = __f0;
t_16 = __nm_c2ad431bdd3230290();
t_17 = t_16;
t_19 = 0u64;
t_20 = (v_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.locate");
let mut t_18: Tstrata_types_Record;
let mut r_23: Tstd_Option_f8e46209;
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
r_30 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_24: Tstrata_types_Record;
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>;
let mut t_26: Tstd_Option_1e1b3699;
let mut t_27: Tstd_Option_1e1b3699;
let mut t_28: u8;
let mut r_29: Tstd_Option_f8e46209;
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_26 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_24.clone(), a0.f_9);
t_27 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a2.f_1)) };
t_28 = k_std_Option_eq_07407058_u(t_25, t_26, t_27);
if (t_28) != 0 {
r_29 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_24)) };
} else {
r_29 = __nm_c2ad431bdd3230290();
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
let mut v_31: Tstrata_types_DomainError;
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

fn k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209;
t_0 = __nm_c2ad431bdd3230290();
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862() -> Tstrata_types_Result_0fb4ac60 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862, k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862__nm_init)) }

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
let mut t_0: Arc<String>;
let mut t_1: Arc<Vec<Tstrata_types_Check>>;
let mut x_2: Tstd_Tuple2_4e3a805f;
let mut r_44: Tstrata_types_Result_c7820ccb;
t_0 = k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(0u8);
t_1 = k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79();
x_2 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(a0.clone(), a1.clone(), t_0, t_1);
{ let __nm_s = x_2.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_4: u8;
let mut r_42: Tstrata_types_Result_c7820ccb;
t_4 = k_strata_kernel_segments_suspended_c659b527_u(a0.clone(), a2.clone());
if (t_4) != 0 {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
let mut t_9: Tstrata_types_Check;
let mut t_10: Arc<Vec<Tstrata_types_Check>>;
let mut t_11: Tstrata_types_DomainError;
t_5 = __nm_c947d714529e2378c();
t_6 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{a2.f_1});
t_7 = __nm_cat(t_6, &*{" is suspended: its definer may no longer read what it names (D-5028)"});
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, t_7);
t_9 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_ta18ea8011c6605d2(), __nm_tfc5f0700e635ef07());
t_10 = { let mut __t = x_2.f_1; let __v = t_9; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_11 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_8, t_10);
r_42 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_11)) };
} else {
let mut x_12: Tstrata_kernel_segments_Reads;
let mut t_13: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_14: Tstd_Option_e247e6e2;
let mut t_15: Tstd_Option_e247e6e2;
let mut t_17: u64;
let mut t_18: u64;
let mut r_41: Tstrata_types_Result_c7820ccb;
x_12 = k_strata_kernel_segments_reads_of_21f88d02_u(a0.f_5.clone(), a2.clone());
t_13 = k_std_map_values_3b09f76e(x_12.f_2);
t_14 = __nm_c6a9e8e51cbb18f01();
t_15 = t_14;
t_17 = 0u64;
t_18 = (t_13.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.may_read_members");
let mut t_16: Tstd_Tuple2_b29f2922;
let mut r_26: Tstd_Option_e247e6e2;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = t_13[__nm_ix(t_17)].clone();
{ let __nm_s = t_15.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_20: Tstrata_types_Action;
let mut t_21: Tstrata_types_Resource;
let mut t_22: u8;
let mut t_23: u8;
let mut r_24: Tstd_Option_e247e6e2;
t_20 = __nm_cd8553772cad69445();
t_21 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_16.f_0.clone())) };
t_22 = k_strata_kernel_rules_holds_power_ba340abd_u(a0.clone(), a1.clone(), t_20, t_21);
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_16.f_0)) };
} else {
r_24 = __nm_c6a9e8e51cbb18f01();
}
r_26 = r_24;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
r_26 = t_15;
}
_ => {
__nm_trap();
}
}
}
t_15 = r_26;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_27: Tstrata_types_Check;
let mut t_28: Arc<Vec<Tstrata_types_Check>>;
t_27 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t4c45aeaa2a7b870d(), __nm_t0f2f470e5d0feca7());
t_28 = { let mut __t = x_2.f_1; let __v = t_27; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
r_41 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_28)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_29: Tstrata_types_ObjectTypeId;
let mut x_30: Arc<String>;
let mut t_31: Tstrata_types_ErrorKind;
let mut t_32: Arc<String>;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_DomainError;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Check;
let mut t_39: Arc<Vec<Tstrata_types_Check>>;
let mut t_40: Tstrata_types_DomainError;
v_29 = __f0;
x_30 = v_29.f_0;
t_31 = __nm_c947d714529e2378c();
t_32 = __nm_cat(__nm_t108b92c986470008(), &*{a2.f_1});
t_33 = __nm_cat(t_32, &*{" show what its predicate reads of "});
t_34 = __nm_cat(t_33, &*{x_30.as_str()});
t_35 = __nm_cat(t_34, &*{", which the reader may not read in full"});
t_36 = k_strata_kernel_intent_DomainError_new_996df661_u(t_31, t_35);
t_37 = __nm_cat(__nm_t0bf40e7f8f914d04(), &*{x_30});
t_38 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_td54699e62030e0da(), t_37);
t_39 = { let mut __t = x_2.f_1; let __v = t_38; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_40 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_36, t_39);
r_41 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_40)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_44 = r_42;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_43: Tstrata_types_DomainError;
v_43 = __f0;
r_44 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
return r_44;
}

fn k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79, k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79__nm_init)) }

pub fn k_strata_kernel_segments_member_visible_1e130fae_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Principal, mut a2: Tstrata_kernel_segments_Segment, mut a3: Tstrata_types_Record, mut a4: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_0: Tstrata_types_Result_c4a3b3f7;
let mut r_26: Tstrata_types_Result_c4a3b3f7;
t_0 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), a1, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_1: u8;
let mut r_24: Tstrata_types_Result_c4a3b3f7;
v_1 = __f0;
if (v_1) != 0 {
let mut t_2: Tstrata_types_TenantSchema;
let mut x_3: Tstrata_kernel_segments_Reads;
let mut t_4: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_5: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_6: Arc<Vec<Tstrata_types_FieldId>>;
let mut x_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_22: u8;
let mut t_23: u8;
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
let mut v_25: Tstrata_types_DomainError;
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

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1() -> Arc<Vec<Tstrata_types_FieldId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1, k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1__nm_init)) }

fn k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6, k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6__nm_init)) }

pub fn k_strata_kernel_segments_member_visible_1e130fae_u_l_8(mut cp_9: Tstrata_types_TenantSchema, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_c840c1c2;
let mut r_20: u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_72d7be2b_u(t_10, cp_9.f_1, cp_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_13: Tstrata_types_ObjectTypeDef;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_0e9265c3;
let mut r_19: u8;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_13.f_2, a0);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_16: Tstrata_types_FieldDef;
let mut r_18: u8;
v_16 = __f0;
{ let __nm_s = v_16.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_18 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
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
let mut t_0: Tstrata_types_Value;
let mut r_36: Tstd_Option_1e1b3699;
t_0 = k_strata_kernel_state_Record_get_4ef205d7_u(a0, a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_3: Arc<String>;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u8;
let mut t_27: Arc<dyn Fn(u32) -> u8>;
let mut t_28: u8;
let mut t_29: u8;
let mut t_30: u8;
let mut r_32: Tstd_Option_1e1b3699;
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
let mut t_31: Tstrata_types_PrincipalId;
t_31 = Tstrata_types_PrincipalId { f_0: v_3 };
r_32 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_31)) };
} else {
r_32 = __nm_c641457c101064e06();
}
r_36 = r_32;
}
_ => {
r_36 = __nm_c641457c101064e06();
}
}
}
return r_36;
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_u_l_10(mut a0: u32) -> u8 {
let mut t_11: u8;
let mut r_26: u8;
t_11 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_11) != 0 {
r_26 = 1u8;
} else {
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_25: u8;
t_12 = k_std_char_code_b1b749bb(a0);
t_13 = Big::S(95i64);
t_14 = __nm_beq(t_12, t_13);
if (t_14) != 0 {
r_25 = 1u8;
} else {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut r_24: u8;
t_15 = k_std_char_code_b1b749bb(a0);
t_16 = Big::S(58i64);
t_17 = __nm_beq(t_15, t_16);
if (t_17) != 0 {
r_24 = 1u8;
} else {
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: u8;
let mut r_23: u8;
t_18 = k_std_char_code_b1b749bb(a0);
t_19 = Big::S(46i64);
t_20 = __nm_beq(t_18, t_19);
if (t_20) != 0 {
r_23 = 1u8;
} else {
let mut t_21: Big;
let mut t_22: Big;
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
'l_tail: loop {
__nm_tick("strata.kernel.segments.reads_now");
let mut r_69: u8;
let mut tcp_a0: Tstrata_types_Expr;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C4 => {
r_69 = 1u8;
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_8: Tstrata_types_Expr;
v_8 = __f0;
tcp_a0 = v_8;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_9: Arc<Vec<Tstrata_types_Expr>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_reads_now_fa44504a(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_69 = k_std_array_any_69022441_u(t_10, v_9);
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_11: Arc<Vec<Tstrata_types_Expr>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_Expr) -> u8>;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Tstrata_types_Expr| -> u8 { k_strata_kernel_segments_reads_now_fa44504a(_a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> u8>) };
r_69 = k_std_array_any_69022441_u(t_12, v_11);
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_14: Tstrata_types_Expr;
let mut v_15: Tstrata_types_Expr;
let mut t_16: u8;
let mut t_17: u8;
v_14 = __f1;
v_15 = __f2;
t_16 = k_strata_kernel_segments_reads_now_fa44504a(v_14);
t_17 = k_strata_kernel_segments_reads_now_fa44504a(v_15);
r_69 = ((t_16) | (t_17));
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_18: Tstrata_types_Expr;
let mut v_19: Tstrata_types_Expr;
let mut t_20: u8;
let mut t_21: u8;
v_18 = __f0;
v_19 = __f1;
t_20 = k_strata_kernel_segments_reads_now_fa44504a(v_18);
t_21 = k_strata_kernel_segments_reads_now_fa44504a(v_19);
r_69 = ((t_20) | (t_21));
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_22: Tstrata_types_Expr;
v_22 = __f0;
tcp_a0 = v_22;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_23: Tstrata_types_Expr;
v_23 = __f0;
tcp_a0 = v_23;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_24: Tstrata_types_Expr;
v_24 = __f0;
tcp_a0 = v_24;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_25: Tstrata_types_Expr;
let mut v_26: Tstrata_types_Expr;
let mut t_27: u8;
let mut t_28: u8;
v_25 = __f0;
v_26 = __f1;
t_27 = k_strata_kernel_segments_reads_now_fa44504a(v_25);
t_28 = k_strata_kernel_segments_reads_now_fa44504a(v_26);
r_69 = ((t_27) | (t_28));
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_29: Tstrata_types_Expr;
let mut v_30: Tstrata_types_Expr;
let mut t_31: u8;
let mut t_32: u8;
v_29 = __f0;
v_30 = __f1;
t_31 = k_strata_kernel_segments_reads_now_fa44504a(v_29);
t_32 = k_strata_kernel_segments_reads_now_fa44504a(v_30);
r_69 = ((t_31) | (t_32));
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_33: Tstrata_types_Expr;
v_33 = __f0;
tcp_a0 = v_33;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_34: Tstrata_types_Expr;
v_34 = __f0;
tcp_a0 = v_34;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_35: Tstrata_types_Expr;
v_35 = __f0;
tcp_a0 = v_35;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_36: Tstrata_types_Expr;
let mut v_37: Tstrata_types_Expr;
let mut v_38: Tstrata_types_Expr;
let mut v_39: Tstrata_types_Expr;
let mut t_40: u8;
let mut t_41: u8;
let mut t_42: u8;
let mut t_43: u8;
let mut t_44: u8;
let mut t_45: u8;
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
let mut v_46: Tstrata_types_Expr;
let mut v_47: Tstrata_types_Expr;
let mut v_48: Tstrata_types_Expr;
let mut t_49: u8;
let mut t_50: u8;
let mut t_51: u8;
let mut t_52: u8;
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
let mut v_54: Tstrata_types_Expr;
let mut v_55: Tstrata_types_Expr;
let mut t_56: u8;
let mut t_57: u8;
v_54 = __f1;
v_55 = __f2;
t_56 = k_strata_kernel_segments_reads_now_fa44504a(v_54);
t_57 = k_strata_kernel_segments_reads_now_fa44504a(v_55);
r_69 = ((t_56) | (t_57));
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_58: Tstrata_types_Expr;
let mut v_59: Tstrata_types_Expr;
let mut t_60: u8;
let mut t_61: u8;
v_58 = __f0;
v_59 = __f1;
t_60 = k_strata_kernel_segments_reads_now_fa44504a(v_58);
t_61 = k_strata_kernel_segments_reads_now_fa44504a(v_59);
r_69 = ((t_60) | (t_61));
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_63: Tstrata_types_Expr;
v_63 = __f1;
tcp_a0 = v_63;
a0 = tcp_a0;
continue 'l_tail;
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_64: Tstrata_types_Expr;
let mut v_65: Tstrata_types_Expr;
let mut t_66: u8;
let mut t_67: u8;
v_64 = __f0;
v_65 = __f1;
t_66 = k_strata_kernel_segments_reads_now_fa44504a(v_64);
t_67 = k_strata_kernel_segments_reads_now_fa44504a(v_65);
r_69 = ((t_66) | (t_67));
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_68: Tstrata_types_Expr;
v_68 = __f0;
tcp_a0 = v_68;
a0 = tcp_a0;
continue 'l_tail;
}
_ => {
r_69 = 0u8;
}
}
}
return r_69;
}
}

pub fn k_strata_kernel_segments_reads_of_21f88d02_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads {
let mut t_0: Tstrata_types_Result_971ee488;
let mut r_6: Tstrata_kernel_segments_Reads;
t_0 = k_strata_kernel_segments_analyze_3fa0f092_u(a0, a1.f_2, a1.f_3);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
let mut v_1: Tstrata_kernel_segments_Analysis;
v_1 = __f0;
r_6 = v_1.f_0;
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
let mut t_3: Tstd_Set_9f8c6afd;
let mut t_4: Tstd_Map_2a33b0c7;
let mut t_5: Big;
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
let mut t_0: u8;
let mut r_19: Tstd_Tuple2_4e3a805f;
t_0 = k_strata_kernel_segments_holds_capability_2de2fb15_u(a0, a1, a2.clone());
if (t_0) != 0 {
let mut t_1: Tstrata_types_Result_bf6b37d9;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Check;
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
t_1 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b();
t_2 = __nm_cat(__nm_td68e4e1d3e082c7b(), &*{a2.as_str()});
t_3 = __nm_cat(__nm_tceca383562981771(), &*{a2});
t_4 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_2, t_3);
t_5 = { let mut __t = a3; let __v = t_4; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
r_19 = Tstd_Tuple2_4e3a805f { f_0: t_1, f_1: t_5 };
} else {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_DomainError;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Check;
let mut t_12: Arc<Vec<Tstrata_types_Check>>;
let mut t_13: Tstrata_types_DomainError;
let mut t_14: Tstrata_types_Result_bf6b37d9;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_Check;
let mut t_18: Arc<Vec<Tstrata_types_Check>>;
t_6 = __nm_c947d714529e2378c();
t_7 = __nm_cat(__nm_t4d9e824754946dcf(), &*{a2.as_str()});
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, t_7);
t_9 = __nm_cat(__nm_td68e4e1d3e082c7b(), &*{a2.as_str()});
t_10 = __nm_cat(__nm_t7ccc4af310d9da2b(), &*{a2.as_str()});
t_11 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_9, t_10);
t_12 = { let mut __t = a3.clone(); let __v = t_11; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
t_13 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_8, t_12);
t_14 = Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C1(t_13)) };
t_15 = __nm_cat(__nm_td68e4e1d3e082c7b(), &*{a2.as_str()});
t_16 = __nm_cat(__nm_t7ccc4af310d9da2b(), &*{a2});
t_17 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_15, t_16);
t_18 = { let mut __t = a3; let __v = t_17; __nm_push("strata.kernel.segments.require_capability", &mut __t, __v); __t };
r_19 = Tstd_Tuple2_4e3a805f { f_0: t_14, f_1: t_18 };
}
return r_19;
}

fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b__nm_init() -> Tstrata_types_Result_bf6b37d9 {
return Tstrata_types_Result_bf6b37d9 { v: Arc::new(__nm_Tstrata_types_Result_bf6b37d9::C0(0u8)) };
}

pub fn k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b() -> Tstrata_types_Result_bf6b37d9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b, k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b__nm_init)) }

pub fn k_strata_kernel_segments_suspended_c659b527_u(mut a0: Tstrata_types_TenantState, mut a1: Tstrata_kernel_segments_Segment) -> u8 {
let mut r_12: u8;
{ let __nm_s = a1.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_12 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_0: Tstrata_types_PrincipalId;
let mut x_1: Tstrata_kernel_segments_Reads;
let mut t_2: Tstrata_types_Principal;
let mut t_3: Arc<String>;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: Tstrata_types_Principal;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut t_11: u8;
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
let mut r_133: Tstd_Tuple2_929602ba;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Expr::C0(__f0) => {
r_133 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
}
__nm_Tstrata_types_Expr::C1(__f0, __f1) => {
let mut v_1: Tstrata_types_Scope;
let mut v_2: Arc<String>;
let mut r_21: Tstd_Tuple2_929602ba;
v_1 = __f0;
v_2 = __f1;
{ let __nm_s = v_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
let mut t_3: u8;
let mut r_8: Tstd_Tuple2_929602ba;
t_3 = k_std_str_starts_with_27c40306_u(v_2.clone(), __nm_t4a083b85c2f932cb());
if (t_3) != 0 {
let mut t_4: Tstrata_kernel_segments_Raw;
t_4 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: 1u8, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_8 = Tstd_Tuple2_929602ba { f_0: t_4, f_1: a2 };
} else {
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Tstd_Set_284063f7;
let mut t_7: Tstrata_kernel_segments_Raw;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_std_set_insert_9d1a40e7_u(t_5, a1.f_0, v_2);
t_7 = Tstrata_kernel_segments_Raw { f_0: t_6, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4 };
r_8 = Tstd_Tuple2_929602ba { f_0: t_7, f_1: a2 };
}
r_21 = r_8;
}
_ => {
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<Vec<Arc<String>>>;
t_9 = k_strata_kernel_debug_types_Scope_973fbf08(v_1);
t_10 = __nm_cat(__nm_t7bd49bef42e75261(), &*{t_9});
t_11 = __nm_cat(t_10, &*{"."});
t_12 = __nm_cat(t_11, &*{v_2});
t_13 = __nm_cat(t_12, &*{"; a segment predicate reads the record of the person, not old or new (SEG-002)"});
t_14 = { let mut __t = a2; let __v = t_13; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_21 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_14 };
}
}
}
r_133 = r_21;
}
__nm_Tstrata_types_Expr::C2(__f0, __f1, __f2) => {
let mut v_22: Tstrata_types_Scope;
let mut v_23: Arc<String>;
let mut v_24: Arc<String>;
let mut r_47: Tstd_Tuple2_929602ba;
v_22 = __f0;
v_23 = __f1;
v_24 = __f2;
{ let __nm_s = v_22.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Scope::C0 => {
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_26: Tstd_Set_284063f7;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Tstd_Set_284063f7;
let mut x_29: Tstd_Set_284063f7;
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstd_Set_284063f7;
let mut x_33: Tstd_Map_3c33daee;
let mut t_34: Tstrata_kernel_segments_Raw;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_26 = k_std_set_insert_9d1a40e7_u(t_25, a1.f_0, v_23.clone());
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_std_set_empty_f00da84b();
x_29 = k_std_map_get_or_690a5eff_u(t_27, a1.f_2.clone(), v_23.clone(), t_28);
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_std_set_insert_9d1a40e7_u(t_31, x_29, v_24);
x_33 = k_std_map_insert_055606eb_u(t_30, a1.f_2, v_23, t_32);
t_34 = Tstrata_kernel_segments_Raw { f_0: x_26, f_1: a1.f_1, f_2: x_33, f_3: a1.f_3, f_4: a1.f_4 };
r_47 = Tstd_Tuple2_929602ba { f_0: t_34, f_1: a2 };
}
_ => {
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<Vec<Arc<String>>>;
t_35 = k_strata_kernel_debug_types_Scope_973fbf08(v_22);
t_36 = __nm_cat(__nm_t7bd49bef42e75261(), &*{t_35});
t_37 = __nm_cat(t_36, &*{"."});
t_38 = __nm_cat(t_37, &*{v_23});
t_39 = __nm_cat(t_38, &*{"; a segment predicate reads the record of the person, not old or new (SEG-002)"});
t_40 = { let mut __t = a2; let __v = t_39; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_47 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_40 };
}
}
}
r_133 = r_47;
}
__nm_Tstrata_types_Expr::C3(__f0) => {
let mut v_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<Vec<Arc<String>>>;
v_48 = __f0;
t_49 = __nm_cat(__nm_t8f9cc20e9c52d93c(), &*{v_48});
t_50 = __nm_cat(t_49, &*{"; a segment predicate has no parameters (SEG-002)"});
t_51 = { let mut __t = a2; let __v = t_50; __nm_push("strata.kernel.segments.walk", &mut __t, __v); __t };
r_133 = Tstd_Tuple2_929602ba { f_0: a1, f_1: t_51 };
}
__nm_Tstrata_types_Expr::C4 => {
let mut t_52: Tstrata_kernel_segments_Raw;
t_52 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: 1u8, f_4: a1.f_4 };
r_133 = Tstd_Tuple2_929602ba { f_0: t_52, f_1: a2 };
}
__nm_Tstrata_types_Expr::C7(__f0) => {
let mut v_56: Tstrata_types_Expr;
let mut t_57: Tstd_Tuple2_929602ba;
v_56 = __f0;
t_57 = k_strata_kernel_segments_walk_10df1aa9_u(v_56, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_57.f_0, f_1: t_57.f_1 };
}
__nm_Tstrata_types_Expr::C8(__f0) => {
let mut v_58: Arc<Vec<Tstrata_types_Expr>>;
let mut t_59: Tstd_Tuple2_929602ba;
let mut t_60: Tstd_Tuple2_929602ba;
let mut t_62: u64;
let mut t_63: u64;
v_58 = __f0;
t_59 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
t_60 = t_59;
t_62 = 0u64;
t_63 = (v_58.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.segments.walk");
let mut t_61: Tstrata_types_Expr;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = v_58[__nm_ix(t_62)].clone();
t_60 = k_strata_kernel_segments_walk_10df1aa9_u(t_61, t_60.f_0, t_60.f_1);
t_62 = (t_62).wrapping_add(1u64);
}
r_133 = t_60;
}
__nm_Tstrata_types_Expr::C9(__f0) => {
let mut v_65: Arc<Vec<Tstrata_types_Expr>>;
let mut t_66: Tstd_Tuple2_929602ba;
let mut t_67: Tstd_Tuple2_929602ba;
let mut t_69: u64;
let mut t_70: u64;
v_65 = __f0;
t_66 = Tstd_Tuple2_929602ba { f_0: a1, f_1: a2 };
t_67 = t_66;
t_69 = 0u64;
t_70 = (v_65.len() as u64);
'l_L_71: loop {
__nm_tick("strata.kernel.segments.walk");
let mut t_68: Tstrata_types_Expr;
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = v_65[__nm_ix(t_69)].clone();
t_67 = k_strata_kernel_segments_walk_10df1aa9_u(t_68, t_67.f_0, t_67.f_1);
t_69 = (t_69).wrapping_add(1u64);
}
r_133 = t_67;
}
__nm_Tstrata_types_Expr::C10(__f0, __f1, __f2) => {
let mut v_73: Tstrata_types_Expr;
let mut v_74: Tstrata_types_Expr;
let mut t_75: Tstd_Tuple2_929602ba;
let mut t_76: Tstd_Tuple2_929602ba;
v_73 = __f1;
v_74 = __f2;
t_75 = k_strata_kernel_segments_walk_10df1aa9_u(v_73, a1, a2);
t_76 = k_strata_kernel_segments_walk_10df1aa9_u(v_74, t_75.f_0, t_75.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_76.f_0, f_1: t_76.f_1 };
}
__nm_Tstrata_types_Expr::C11(__f0, __f1) => {
let mut v_77: Tstrata_types_Expr;
let mut v_78: Tstrata_types_Expr;
let mut t_79: Tstd_Tuple2_929602ba;
let mut t_80: Tstd_Tuple2_929602ba;
v_77 = __f0;
v_78 = __f1;
t_79 = k_strata_kernel_segments_walk_10df1aa9_u(v_77, a1, a2);
t_80 = k_strata_kernel_segments_walk_10df1aa9_u(v_78, t_79.f_0, t_79.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_80.f_0, f_1: t_80.f_1 };
}
__nm_Tstrata_types_Expr::C12(__f0) => {
let mut v_81: Tstrata_types_Expr;
let mut t_82: Tstd_Tuple2_929602ba;
v_81 = __f0;
t_82 = k_strata_kernel_segments_walk_10df1aa9_u(v_81, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_82.f_0, f_1: t_82.f_1 };
}
__nm_Tstrata_types_Expr::C13(__f0) => {
let mut v_83: Tstrata_types_Expr;
let mut t_84: Tstd_Tuple2_929602ba;
v_83 = __f0;
t_84 = k_strata_kernel_segments_walk_10df1aa9_u(v_83, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_84.f_0, f_1: t_84.f_1 };
}
__nm_Tstrata_types_Expr::C14(__f0) => {
let mut v_85: Tstrata_types_Expr;
let mut t_86: Tstd_Tuple2_929602ba;
v_85 = __f0;
t_86 = k_strata_kernel_segments_walk_10df1aa9_u(v_85, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_86.f_0, f_1: t_86.f_1 };
}
__nm_Tstrata_types_Expr::C15(__f0, __f1) => {
let mut v_87: Tstrata_types_Expr;
let mut v_88: Tstrata_types_Expr;
let mut t_89: Tstd_Tuple2_929602ba;
let mut t_90: Tstd_Tuple2_929602ba;
v_87 = __f0;
v_88 = __f1;
t_89 = k_strata_kernel_segments_walk_10df1aa9_u(v_87, a1, a2);
t_90 = k_strata_kernel_segments_walk_10df1aa9_u(v_88, t_89.f_0, t_89.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_90.f_0, f_1: t_90.f_1 };
}
__nm_Tstrata_types_Expr::C16(__f0, __f1) => {
let mut v_91: Tstrata_types_Expr;
let mut v_92: Tstrata_types_Expr;
let mut t_93: Tstd_Tuple2_929602ba;
let mut t_94: Tstd_Tuple2_929602ba;
v_91 = __f0;
v_92 = __f1;
t_93 = k_strata_kernel_segments_walk_10df1aa9_u(v_91, a1, a2);
t_94 = k_strata_kernel_segments_walk_10df1aa9_u(v_92, t_93.f_0, t_93.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_94.f_0, f_1: t_94.f_1 };
}
__nm_Tstrata_types_Expr::C17(__f0) => {
let mut v_95: Tstrata_types_Expr;
let mut t_96: Tstd_Tuple2_929602ba;
v_95 = __f0;
t_96 = k_strata_kernel_segments_walk_10df1aa9_u(v_95, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_96.f_0, f_1: t_96.f_1 };
}
__nm_Tstrata_types_Expr::C18(__f0) => {
let mut v_97: Tstrata_types_Expr;
let mut t_98: Tstd_Tuple2_929602ba;
v_97 = __f0;
t_98 = k_strata_kernel_segments_walk_10df1aa9_u(v_97, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_98.f_0, f_1: t_98.f_1 };
}
__nm_Tstrata_types_Expr::C19(__f0) => {
let mut v_99: Tstrata_types_Expr;
let mut t_100: Tstd_Tuple2_929602ba;
v_99 = __f0;
t_100 = k_strata_kernel_segments_walk_10df1aa9_u(v_99, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_100.f_0, f_1: t_100.f_1 };
}
__nm_Tstrata_types_Expr::C20(__f0, __f1, __f2, __f3) => {
let mut v_101: Tstrata_types_Expr;
let mut v_102: Tstrata_types_Expr;
let mut v_103: Tstrata_types_Expr;
let mut v_104: Tstrata_types_Expr;
let mut t_105: Tstd_Tuple2_929602ba;
let mut t_106: Tstd_Tuple2_929602ba;
let mut t_107: Tstd_Tuple2_929602ba;
let mut t_108: Tstd_Tuple2_929602ba;
v_101 = __f0;
v_102 = __f1;
v_103 = __f2;
v_104 = __f3;
t_105 = k_strata_kernel_segments_walk_10df1aa9_u(v_101, a1, a2);
t_106 = k_strata_kernel_segments_walk_10df1aa9_u(v_102, t_105.f_0, t_105.f_1);
t_107 = k_strata_kernel_segments_walk_10df1aa9_u(v_103, t_106.f_0, t_106.f_1);
t_108 = k_strata_kernel_segments_walk_10df1aa9_u(v_104, t_107.f_0, t_107.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_108.f_0, f_1: t_108.f_1 };
}
__nm_Tstrata_types_Expr::C21(__f0, __f1, __f2) => {
let mut v_109: Tstrata_types_Expr;
let mut v_110: Tstrata_types_Expr;
let mut v_111: Tstrata_types_Expr;
let mut t_112: Tstd_Tuple2_929602ba;
let mut t_113: Tstd_Tuple2_929602ba;
let mut t_114: Tstd_Tuple2_929602ba;
v_109 = __f0;
v_110 = __f1;
v_111 = __f2;
t_112 = k_strata_kernel_segments_walk_10df1aa9_u(v_109, a1, a2);
t_113 = k_strata_kernel_segments_walk_10df1aa9_u(v_110, t_112.f_0, t_112.f_1);
t_114 = k_strata_kernel_segments_walk_10df1aa9_u(v_111, t_113.f_0, t_113.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_114.f_0, f_1: t_114.f_1 };
}
__nm_Tstrata_types_Expr::C22(__f0, __f1, __f2) => {
let mut v_116: Tstrata_types_Expr;
let mut v_117: Tstrata_types_Expr;
let mut t_118: Tstd_Tuple2_929602ba;
let mut t_119: Tstd_Tuple2_929602ba;
v_116 = __f1;
v_117 = __f2;
t_118 = k_strata_kernel_segments_walk_10df1aa9_u(v_116, a1, a2);
t_119 = k_strata_kernel_segments_walk_10df1aa9_u(v_117, t_118.f_0, t_118.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_119.f_0, f_1: t_119.f_1 };
}
__nm_Tstrata_types_Expr::C23(__f0, __f1) => {
let mut v_120: Tstrata_types_Expr;
let mut v_121: Tstrata_types_Expr;
let mut t_122: Tstd_Tuple2_929602ba;
let mut t_123: Tstd_Tuple2_929602ba;
v_120 = __f0;
v_121 = __f1;
t_122 = k_strata_kernel_segments_walk_10df1aa9_u(v_120, a1, a2);
t_123 = k_strata_kernel_segments_walk_10df1aa9_u(v_121, t_122.f_0, t_122.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_123.f_0, f_1: t_123.f_1 };
}
__nm_Tstrata_types_Expr::C24(__f0, __f1) => {
let mut v_125: Tstrata_types_Expr;
let mut t_126: Tstd_Tuple2_929602ba;
v_125 = __f1;
t_126 = k_strata_kernel_segments_walk_10df1aa9_u(v_125, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_126.f_0, f_1: t_126.f_1 };
}
__nm_Tstrata_types_Expr::C25(__f0, __f1) => {
let mut v_127: Tstrata_types_Expr;
let mut v_128: Tstrata_types_Expr;
let mut t_129: Tstd_Tuple2_929602ba;
let mut t_130: Tstd_Tuple2_929602ba;
v_127 = __f0;
v_128 = __f1;
t_129 = k_strata_kernel_segments_walk_10df1aa9_u(v_127, a1, a2);
t_130 = k_strata_kernel_segments_walk_10df1aa9_u(v_128, t_129.f_0, t_129.f_1);
r_133 = Tstd_Tuple2_929602ba { f_0: t_130.f_0, f_1: t_130.f_1 };
}
__nm_Tstrata_types_Expr::C26(__f0) => {
let mut v_131: Tstrata_types_Expr;
let mut t_132: Tstd_Tuple2_929602ba;
v_131 = __f0;
t_132 = k_strata_kernel_segments_walk_10df1aa9_u(v_131, a1, a2);
r_133 = Tstd_Tuple2_929602ba { f_0: t_132.f_0, f_1: t_132.f_1 };
}
_ => {
let mut t_53: Tstrata_kernel_segments_Raw;
t_53 = Tstrata_kernel_segments_Raw { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: 1u8 };
r_133 = Tstd_Tuple2_929602ba { f_0: t_53, f_1: a2 };
}
}
}
return r_133;
}

struct __nm_Ks {
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c641457c101064e06: std::cell::RefCell<Option<Tstd_Option_1e1b3699>>,
__nm_c6a9e8e51cbb18f01: std::cell::RefCell<Option<Tstd_Option_e247e6e2>>,
__nm_c947d714529e2378c: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_t0bf40e7f8f914d04: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0c8621faaa6c3ba8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0f2f470e5d0feca7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t108b92c986470008: std::cell::RefCell<Option<Arc<String>>>,
__nm_t18959fcf9a6e37bc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1c3c8f40de219f9f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t28c996166ebda0a9: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3b27867f31bb5622: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a083b85c2f932cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4c45aeaa2a7b870d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4d9e824754946dcf: std::cell::RefCell<Option<Arc<String>>>,
__nm_t583d41e4c0547470: std::cell::RefCell<Option<Arc<String>>>,
__nm_t65e27d27df0983a1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7bd49bef42e75261: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7ccc4af310d9da2b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8f9cc20e9c52d93c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9230112b95c27e13: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta18ea8011c6605d2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tae585d326d10e59e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc53076276e0c0460: std::cell::RefCell<Option<Arc<String>>>,
__nm_tceca383562981771: std::cell::RefCell<Option<Arc<String>>>,
__nm_td54699e62030e0da: std::cell::RefCell<Option<Arc<String>>>,
__nm_td68e4e1d3e082c7b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecbb2ffbf6e98783: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf04213134e2030ff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb432ed515d34abe: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfc5f0700e635ef07: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_ObjectTypeId>>>>,
k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862: std::cell::RefCell<Option<Tstrata_types_Result_0fb4ac60>>,
k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_FieldId>>>>,
k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b: std::cell::RefCell<Option<Tstrata_types_Result_bf6b37d9>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c641457c101064e06: std::cell::RefCell::new(None), __nm_c6a9e8e51cbb18f01: std::cell::RefCell::new(None), __nm_c947d714529e2378c: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_t0bf40e7f8f914d04: std::cell::RefCell::new(None), __nm_t0c8621faaa6c3ba8: std::cell::RefCell::new(None), __nm_t0f2f470e5d0feca7: std::cell::RefCell::new(None), __nm_t108b92c986470008: std::cell::RefCell::new(None), __nm_t18959fcf9a6e37bc: std::cell::RefCell::new(None), __nm_t1c3c8f40de219f9f: std::cell::RefCell::new(None), __nm_t28c996166ebda0a9: std::cell::RefCell::new(None), __nm_t3b27867f31bb5622: std::cell::RefCell::new(None), __nm_t4a083b85c2f932cb: std::cell::RefCell::new(None), __nm_t4c45aeaa2a7b870d: std::cell::RefCell::new(None), __nm_t4d9e824754946dcf: std::cell::RefCell::new(None), __nm_t583d41e4c0547470: std::cell::RefCell::new(None), __nm_t65e27d27df0983a1: std::cell::RefCell::new(None), __nm_t7bd49bef42e75261: std::cell::RefCell::new(None), __nm_t7ccc4af310d9da2b: std::cell::RefCell::new(None), __nm_t8f9cc20e9c52d93c: std::cell::RefCell::new(None), __nm_t9230112b95c27e13: std::cell::RefCell::new(None), __nm_ta18ea8011c6605d2: std::cell::RefCell::new(None), __nm_tae585d326d10e59e: std::cell::RefCell::new(None), __nm_tc53076276e0c0460: std::cell::RefCell::new(None), __nm_tceca383562981771: std::cell::RefCell::new(None), __nm_td54699e62030e0da: std::cell::RefCell::new(None), __nm_td68e4e1d3e082c7b: std::cell::RefCell::new(None), __nm_tecbb2ffbf6e98783: std::cell::RefCell::new(None), __nm_tf04213134e2030ff: std::cell::RefCell::new(None), __nm_tfb432ed515d34abe: std::cell::RefCell::new(None), __nm_tfc5f0700e635ef07: std::cell::RefCell::new(None), k_strata_kernel_segments_Reads_objects_2d4b8dc0_u_kece8b5f9: std::cell::RefCell::new(None), k_strata_kernel_segments_analyze_3fa0f092_u_k09f3d03c: std::cell::RefCell::new(None), k_strata_kernel_segments_definer_problems_777608ef_u_kb601efb4: std::cell::RefCell::new(None), k_strata_kernel_segments_derive_segment_id_5a47b808_u_k11219ea5: std::cell::RefCell::new(None), k_strata_kernel_segments_derive_segment_id_5a47b808_u_k85908dc7: std::cell::RefCell::new(None), k_strata_kernel_segments_locate_b6f1ef24_u_kdf81c862: std::cell::RefCell::new(None), k_strata_kernel_segments_may_read_members_0d65a689_u_k84802f79: std::cell::RefCell::new(None), k_strata_kernel_segments_member_visible_1e130fae_u_ka75879c1: std::cell::RefCell::new(None), k_strata_kernel_segments_member_visible_1e130fae_u_kf20385b6: std::cell::RefCell::new(None), k_strata_kernel_segments_require_capabilit_8ed3c02f_u_keb8d085b: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c641457c101064e06() -> Tstd_Option_1e1b3699 { __NM_KS.with(|k| __nm_kget(&k.__nm_c641457c101064e06, || Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) })) }
#[inline]
fn __nm_c6a9e8e51cbb18f01() -> Tstd_Option_e247e6e2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a9e8e51cbb18f01, || Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) })) }
#[inline]
fn __nm_c947d714529e2378c() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c947d714529e2378c, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_t0bf40e7f8f914d04() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0bf40e7f8f914d04, || Arc::new(String::from("may not read every record of ")))) }
#[inline]
fn __nm_t0c8621faaa6c3ba8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0c8621faaa6c3ba8, || Arc::new(String::from("the predicate is ")))) }
#[inline]
fn __nm_t0f2f470e5d0feca7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0f2f470e5d0feca7, || Arc::new(String::from("may read the members")))) }
#[inline]
fn __nm_t108b92c986470008() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t108b92c986470008, || Arc::new(String::from("the members of ")))) }
#[inline]
fn __nm_t18959fcf9a6e37bc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t18959fcf9a6e37bc, || Arc::new(String::from("the predicate reaches ")))) }
#[inline]
fn __nm_t1c3c8f40de219f9f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1c3c8f40de219f9f, || Arc::new(String::from("segment ")))) }
#[inline]
fn __nm_t28c996166ebda0a9() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t28c996166ebda0a9, || Arc::new(String::from("unknown object type ")))) }
#[inline]
fn __nm_t3b27867f31bb5622() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3b27867f31bb5622, || Arc::new(String::from("the predicate has ")))) }
#[inline]
fn __nm_t4a083b85c2f932cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a083b85c2f932cb, || Arc::new(String::from("$")))) }
#[inline]
fn __nm_t4c45aeaa2a7b870d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4c45aeaa2a7b870d, || Arc::new(String::from("segment:read")))) }
#[inline]
fn __nm_t4d9e824754946dcf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4d9e824754946dcf, || Arc::new(String::from("this needs the capability ")))) }
#[inline]
fn __nm_t583d41e4c0547470() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t583d41e4c0547470, || Arc::new(String::from("segments-read")))) }
#[inline]
fn __nm_t65e27d27df0983a1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t65e27d27df0983a1, || Arc::new(String::from("unknown field ")))) }
#[inline]
fn __nm_t7bd49bef42e75261() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7bd49bef42e75261, || Arc::new(String::from("the predicate reads ")))) }
#[inline]
fn __nm_t7ccc4af310d9da2b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7ccc4af310d9da2b, || Arc::new(String::from("does not hold ")))) }
#[inline]
fn __nm_t8f9cc20e9c52d93c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8f9cc20e9c52d93c, || Arc::new(String::from("the predicate reads param.")))) }
#[inline]
fn __nm_t9230112b95c27e13() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9230112b95c27e13, || Arc::new(String::from("the predicate: ")))) }
#[inline]
fn __nm_ta18ea8011c6605d2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta18ea8011c6605d2, || Arc::new(String::from("segment:suspended")))) }
#[inline]
fn __nm_tae585d326d10e59e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tae585d326d10e59e, || Arc::new(String::from("segments-define")))) }
#[inline]
fn __nm_tc53076276e0c0460() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc53076276e0c0460, || Arc::new(String::from("principal")))) }
#[inline]
fn __nm_tceca383562981771() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tceca383562981771, || Arc::new(String::from("holds ")))) }
#[inline]
fn __nm_td54699e62030e0da() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td54699e62030e0da, || Arc::new(String::from("segment:reach")))) }
#[inline]
fn __nm_td68e4e1d3e082c7b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td68e4e1d3e082c7b, || Arc::new(String::from("permission:capability:")))) }
#[inline]
fn __nm_tecbb2ffbf6e98783() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecbb2ffbf6e98783, || Arc::new(String::from("the definer may not read every record of ")))) }
#[inline]
fn __nm_tf04213134e2030ff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf04213134e2030ff, || Arc::new(String::from("strata-segment")))) }
#[inline]
fn __nm_tfb432ed515d34abe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb432ed515d34abe, || Arc::new(String::from("unknown subject object type ")))) }
#[inline]
fn __nm_tfc5f0700e635ef07() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfc5f0700e635ef07, || Arc::new(String::from("the definer may no longer define this segment")))) }

