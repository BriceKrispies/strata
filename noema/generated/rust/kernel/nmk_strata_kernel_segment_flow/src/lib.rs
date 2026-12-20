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
use nmk_strata_kernel_segments::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_types_1::*;

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Tstrata_kernel_segments_SegmentWrite {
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
let mut t_11: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_12: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_13: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_14: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut x_20: u64 = 0u64;
let mut t_21: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_26: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_35: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_36: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_39: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_40: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_42: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_43: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_45: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_46: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_47: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_48: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_49: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_50: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_51: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_52: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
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
t_11 = Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) };
t_12 = Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_10, f_11: t_11 };
t_13 = t_12;
t_15 = 0u64;
t_16 = (a0.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segment_flow.restore_write");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = a0[__nm_ix(t_15)].clone();
t_18 = t_14.f_4.clone();
t_19 = (t_18).wrapping_add(1u64);
if ((((t_19) < (t_18)) as u8)) != 0 {
__nm_fail("strata.kernel.segment_flow.restore_write", &*(Arc::<str>::from("u64 overflow")));
} else {
}
x_20 = t_19;
t_21 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_22 = t_13.f_0.clone();
t_23 = t_14.f_0.clone();
t_24 = t_14.f_4.clone();
t_25 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_24)) };
t_26 = k_std_map_insert_7ddb8aa8_u(t_21, t_22, t_23, t_25);
t_27 = t_13.f_3.clone();
t_28 = t_14.f_0.clone();
t_29 = t_14.f_1.clone();
t_30 = t_14.f_2.clone();
t_31 = t_14.f_3.clone();
t_32 = t_14.f_5.clone();
t_33 = t_14.f_6.clone();
t_34 = t_14.f_7.clone();
t_35 = t_14.f_8.clone();
t_36 = t_14.f_9.clone();
t_37 = t_14.f_10.clone();
t_38 = t_14.f_11.clone();
t_39 = t_14.f_13.clone();
t_40 = Tstrata_kernel_segments_Segment { f_0: t_28, f_1: t_29, f_2: t_30, f_3: t_31, f_4: x_20, f_5: t_32, f_6: t_33, f_7: t_34, f_8: t_35, f_9: t_36, f_10: t_37, f_11: t_38, f_12: 0u64, f_13: t_39 };
t_41 = { let mut __t = t_27; let __v = t_40; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_42 = t_13.f_7.clone();
t_43 = t_14.f_0.clone();
t_44 = { let mut __t = t_42; let __v = t_43; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_45 = t_13.f_8.clone();
t_46 = t_14.f_0.clone();
t_47 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_48 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_49 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) };
t_50 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_51 = Tstrata_kernel_segments_Batch { f_0: t_46, f_1: t_47, f_2: x_20, f_3: t_48, f_4: t_49, f_5: 0u64, f_6: t_50 };
t_52 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_51)) };
t_53 = { let mut __t = t_45; let __v = t_52; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_13 = Tstrata_kernel_segments_SegmentWrite { f_0: t_26, f_3: t_41, f_7: t_44, f_8: t_53, ..t_13 };
t_15 = (t_15).wrapping_add(1u64);
}
return t_13;
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_StateNeed { k_strata_kernel_segment_flow_subject_need_ef44f9b7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed>) };
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
let mut t_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_3: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_2 = cp_1.f_2.clone();
t_3 = cp_1.f_9.clone();
t_4 = a0.f_0.clone();
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_4)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_2, t_3, t_5)) };
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_1: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = a0.f_9.clone();
t_2 = a1.f_0.clone();
t_3 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_2)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_0, t_1, t_3)) };
}

