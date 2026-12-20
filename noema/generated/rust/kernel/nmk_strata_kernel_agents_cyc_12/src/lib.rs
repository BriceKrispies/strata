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
use nmk_strata_kernel_agents_cyc_10::*;
use nmk_strata_kernel_agents_cyc_11::*;
use nmk_strata_kernel_agents_cyc_2::*;
use nmk_strata_kernel_agents_cyc_3::*;
use nmk_strata_kernel_agents_cyc_4::*;
use nmk_strata_kernel_agents_cyc_5::*;
use nmk_strata_kernel_agents_cyc_6::*;
use nmk_strata_kernel_agents_cyc_7::*;
use nmk_strata_kernel_agents_cyc_8::*;
use nmk_strata_kernel_agents_cyc_9::*;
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

pub fn k_strata_kernel_segments_count_3d91d0a9(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>> { k_strata_kernel_segments_count_3d91d0a9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_0(mut cp_87: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>> {
return { let __c0 = cp_87; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>> { k_strata_kernel_segments_count_3d91d0a9_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_1(mut cp_85: Tstrata_types_State, mut cp_86: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>> {
return { let __c0 = cp_85; let __c1 = a0; let __c2 = cp_86; (Arc::new(move |_a0: Tstd_Option_2613afbc| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3> { k_strata_kernel_segments_count_3d91d0a9_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_2(mut cp_82: Tstrata_types_State, mut cp_83: Tstrata_kernel_segments_Segment, mut cp_84: Tstrata_types_Principal, mut a0: Tstd_Option_2613afbc) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3> {
return { let __c0 = cp_82; let __c1 = cp_83; let __c2 = cp_84; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_7d86acb3 { k_strata_kernel_segments_count_3d91d0a9_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3>) };
}

pub fn k_strata_kernel_segments_count_3d91d0a9_l_3(mut cp_4: Tstrata_types_State, mut cp_9: Tstrata_kernel_segments_Segment, mut cp_10: Tstrata_types_Principal, mut cp_19: Tstd_Option_2613afbc, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_7d86acb3 {
let mut t_5: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_7: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_12: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_13: Tstrata_kernel_segments_CountPlan = Tstrata_kernel_segments_CountPlan::__nm_zero();
let mut t_14: Tstrata_kernel_segments_CountPlan = Tstrata_kernel_segments_CountPlan::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: u64 = 0u64;
let mut t_18: Tstrata_types_SegmentCount = Tstrata_types_SegmentCount::__nm_zero();
let mut v_20: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut r_21: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut x_22: Arc<Vec<Tstrata_kernel_segments_Membership>> = Arc::new(Vec::new());
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Big = Big::default();
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_35: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_36: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_37: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_42: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_43: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_44: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_45: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut t_46: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut t_47: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_48: u64 = 0u64;
let mut t_49: u64 = 0u64;
let mut v_51: u64 = 0u64;
let mut t_52: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_53: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_54: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_55: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_56: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_57: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_58: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_59: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_60: u8 = 0u8;
let mut t_61: u64 = 0u64;
let mut r_62: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_63: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_64: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut r_65: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_66: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_67: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_69: Tstrata_types_Result_116ea13d = Tstrata_types_Result_116ea13d::__nm_zero();
let mut v_70: u64 = 0u64;
let mut t_71: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_72: Big = Big::default();
let mut t_73: u32 = 0u32;
let mut t_74: Tstrata_types_SegmentCount = Tstrata_types_SegmentCount::__nm_zero();
let mut v_75: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_76: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut r_77: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut r_78: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut v_79: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_80: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
let mut r_81: Tstrata_types_Result_7d86acb3 = Tstrata_types_Result_7d86acb3::__nm_zero();
t_5 = cp_4.f_1.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_6 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, Arc::<str>::from("no such tenant"));
r_81 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_8 = __f0.clone();
t_11 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_8.clone(), cp_10.clone(), cp_9.clone());
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
v_12 = __f0.clone();
x_13 = k_strata_kernel_segments_count_plan_f0a52508_u(v_8.clone(), cp_10.clone(), cp_9.clone());
t_14 = Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C0) };
t_15 = k_strata_kernel_segments_CountPlan_eq_eee21b9e_u(x_13, t_14);
if (t_15) != 0 {
t_16 = cp_9.f_0.clone();
t_17 = cp_9.f_12.clone();
t_18 = Tstrata_types_SegmentCount { f_0: t_16, f_1: t_17, f_2: 0u32 };
r_78 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C0(t_18)) };
} else {
{ let __nm_s = cp_19;
match &*__nm_s.v {
__nm_Tstd_Option_2613afbc::C0 => {
r_21 = Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
}
__nm_Tstd_Option_2613afbc::C1(__f0) => {
v_20 = __f0.clone();
r_21 = v_20;
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
t_23 = k_strata_kernel_segments_COUNT_SCAN_BOUND_be5a524a(0u8);
t_24 = __nm_bofu((((x_22.len() as u64)) as u128));
t_25 = __nm_blt(t_23, t_24);
if (t_25) != 0 {
t_26 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) };
t_27 = cp_9.f_1.clone();
t_28 = __nm_cat(&*(Arc::<str>::from("scan-bound-exceeded: counting ")), &*(t_27));
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" for this reader examines more than ")));
t_30 = k_strata_kernel_segments_COUNT_SCAN_BOUND_be5a524a(0u8);
t_31 = __nm_bdec(t_30);
t_32 = __nm_cat(&*(t_29), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" memberships")));
t_34 = k_strata_kernel_intent_DomainError_new_996df661_u(t_26, t_33);
t_35 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_36 = cp_9.f_0.clone();
t_37 = t_36.f_0.clone();
t_38 = t_37.f_0.clone();
t_39 = __nm_cat(&*(Arc::<str>::from("scan-bound:segment:")), &*(t_38));
t_40 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_39, Arc::<str>::from("the reader may not read every subject record"));
t_41 = { let mut __t = t_35; let __v = t_40; __nm_push("strata.kernel.segments.count", &mut __t, __v); __t };
t_42 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_34, t_41);
r_77 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(t_42)) };
} else {
t_43 = cp_4.f_2.clone();
x_44 = Tstrata_kernel_rules_Lookup { f_0: v_8, f_1: t_43 };
t_45 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(0u64)) };
t_46 = t_45;
t_48 = 0u64;
t_49 = (x_22.len() as u64);
'l_L_50: loop {
__nm_tick("strata.kernel.segments.count");
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = x_22[__nm_ix(t_48)].clone();
{ let __nm_s = t_46.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_116ea13d::C0(__f0) => {
v_51 = __f0.clone();
t_52 = cp_9.f_0.clone();
t_53 = t_47.f_1.clone();
t_54 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_55 = Tstrata_kernel_segments_Target { f_0: t_52, f_1: t_53, f_2: t_54 };
t_56 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_9.clone(), x_44.clone(), t_55);
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_57 = __f0.clone();
{ let __nm_s = v_57;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_65 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(v_51)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_58 = __f0.clone();
t_59 = k_strata_kernel_segments_member_visible_1e130fae_u(x_44.clone(), cp_10.clone(), cp_9.clone(), v_58, a0.clone());
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_60 = __f0.clone();
if (v_60) != 0 {
t_61 = (v_51).wrapping_add(1u64);
r_62 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(t_61)) };
} else {
r_62 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C0(v_51)) };
}
r_64 = r_62;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_63 = __f0.clone();
r_64 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C1(v_63)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_66 = __f0.clone();
r_67 = Tstrata_types_Result_116ea13d { v: Arc::new(__nm_Tstrata_types_Result_116ea13d::C1(v_66)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_67;
}
__nm_Tstrata_types_Result_116ea13d::C1(__f0) => {
v_68 = __f0.clone();
r_69 = t_46;
}
_ => {
__nm_trap();
}
}
}
t_46 = r_69;
t_48 = (t_48).wrapping_add(1u64);
}
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstrata_types_Result_116ea13d::C0(__f0) => {
v_70 = __f0.clone();
t_71 = cp_9.f_0.clone();
t_72 = __nm_bofu((((x_22.len() as u64)) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_72.clone())))) != 0 {
__nm_fail("strata.kernel.segments.count", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_73 = ((__nm_btos(t_72)) as u32);
t_74 = Tstrata_types_SegmentCount { f_0: t_71, f_1: v_70, f_2: t_73 };
r_76 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C0(t_74)) };
}
__nm_Tstrata_types_Result_116ea13d::C1(__f0) => {
v_75 = __f0.clone();
r_76 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(v_75)) };
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
r_78 = r_77;
}
r_80 = r_78;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
v_79 = __f0.clone();
r_80 = Tstrata_types_Result_7d86acb3 { v: Arc::new(__nm_Tstrata_types_Result_7d86acb3::C1(v_79)) };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
return r_81;
}

pub fn k_strata_kernel_segments_count_plan_f0a52508(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> { k_strata_kernel_segments_count_plan_f0a52508_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_0(mut cp_37: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> {
return { let __c0 = cp_37; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_kernel_segments_CountPlan { k_strata_kernel_segments_count_plan_f0a52508_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_30: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan {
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
let mut t_31: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_33: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut r_36: Tstrata_kernel_segments_CountPlan = Tstrata_kernel_segments_CountPlan::__nm_zero();
t_3 = cp_2.f_5.clone();
x_4 = k_strata_kernel_segments_reads_of_21f88d02_u(t_3, a0.clone());
t_5 = x_4.f_0.clone();
t_6 = k_std_set_elements_78e553b6(t_5);
t_7 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_8 = a0.f_9.clone();
t_9 = { let mut __t = t_7; let __v = t_8; __nm_push("strata.kernel.segments.count_plan", &mut __t, __v); __t };
x_10 = k_std_array_concat_02eb6597_u(t_6, t_9);
t_27 = { let __c0 = cp_2.f_5.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_count_plan_f0a52508_l_11(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_28 = k_std_array_any_5fb98682_u(t_27, x_10);
t_29 = ((t_28) ^ (1u8));
t_31 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_32 = a0.f_2.clone();
t_33 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_32)) };
t_34 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_2, cp_30, t_31, t_33);
t_35 = ((t_29) & (t_34));
if (t_35) != 0 {
r_36 = Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C0) };
} else {
r_36 = Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C1) };
}
return r_36;
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_11(mut cp_12: Tstrata_types_TenantSchema, mut cp_15: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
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

pub fn k_strata_kernel_segments_definer_problems_777608ef(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_0(mut cp_85: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>>> {
return { let __c0 = cp_85; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_1(mut cp_83: Tstrata_types_TenantState, mut cp_84: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>> {
return { let __c0 = a0; let __c1 = cp_83; let __c2 = cp_84; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_2(mut cp_80: Tstrata_types_ObjectTypeId, mut cp_81: Tstrata_types_TenantState, mut cp_82: Tstrata_types_Principal, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = cp_80; let __c1 = a0; let __c2 = cp_81; let __c3 = cp_82; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<Vec<Arc<str>>> { k_strata_kernel_segments_definer_problems_777608ef_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_26(mut cp_27: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_27, f_1: a0 };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_3(mut cp_10: Tstrata_types_ObjectTypeId, mut cp_16: Tstrata_types_FieldId, mut cp_41: Tstrata_types_TenantState, mut cp_42: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<str>>> {
let mut t_4: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_5: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_6: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_7: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_12: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_17: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_18: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_20: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_21: u64 = 0u64;
let mut t_22: u64 = 0u64;
let mut t_24: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_25: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_28: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_29: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut t_34: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_43: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_44: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: u8 = 0u8;
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut r_50: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_52: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_58: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_60: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_61: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_62: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_63: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_64: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_65: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_66: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_67: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_68: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_69: u8 = 0u8;
let mut r_70: u8 = 0u8;
let mut r_71: u8 = 0u8;
let mut t_72: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut r_79: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_4 = a0.f_2.clone();
t_5 = k_std_map_values_3b09f76e(t_4);
t_6 = a0.f_0.clone();
t_7 = k_std_set_elements_78e553b6(t_6);
t_11 = { let __c0 = cp_10.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_12 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_13 = 0u64;
t_14 = (t_7.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
{ let __v = (&*(t_11.clone()))(t_7[__nm_ix(t_13)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_12, __v); }
t_13 = (t_13).wrapping_add(1u64);
}
t_17 = Tstd_Tuple2_8f02d251 { f_0: cp_10.clone(), f_1: cp_16 };
t_18 = { let mut __t = t_12; let __v = t_17; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_5.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_5[__nm_ix(t_21)].clone();
t_24 = t_20.f_1.clone();
t_25 = k_std_set_elements_78e553b6(t_24);
t_28 = { let __c0 = t_20.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_29 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_30 = 0u64;
t_31 = (t_25.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
{ let __v = (&*(t_28.clone()))(t_25[__nm_ix(t_30)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_29, __v); }
t_30 = (t_30).wrapping_add(1u64);
}
t_19 = k_std_array_concat_b1c4d4b8_u(t_19, t_29);
t_21 = (t_21).wrapping_add(1u64);
}
t_33 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(a0, cp_10);
t_34 = k_std_set_elements_f0e6db89(t_33);
t_35 = Arc::new(Vec::<Arc<str>>::new());
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_34[__nm_ix(t_38)].clone();
t_43 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_44 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_37.clone())) };
t_45 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_41.clone(), cp_42.clone(), t_43, t_44);
t_46 = ((t_45) ^ (1u8));
if (t_46) != 0 {
t_47 = t_37.f_0.clone();
t_48 = __nm_cat(&*(Arc::<str>::from("the definer may not read every record of ")), &*(t_47));
t_49 = __nm_cat(&*(t_48), &*(Arc::<str>::from(", which the predicate reads (SEG-005)")));
r_50 = { let mut __t = t_36; let __v = t_49; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_50 = t_36;
}
t_36 = r_50;
t_38 = (t_38).wrapping_add(1u64);
}
t_51 = t_36;
t_53 = 0u64;
t_54 = (t_19.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_19[__nm_ix(t_53)].clone();
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = cp_41.f_5.clone();
t_58 = t_57.f_1.clone();
t_59 = t_52.f_0.clone();
t_60 = k_std_map_get_72d7be2b_u(t_56, t_58, t_59);
{ let __nm_s = t_60;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_71 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_61 = __f0.clone();
t_62 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_63 = v_61.f_2.clone();
t_64 = t_52.f_1.clone();
t_65 = k_std_map_get_57f6cd71_u(t_62, t_63, t_64);
{ let __nm_s = t_65;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_70 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_66 = __f0.clone();
t_67 = v_66.f_6.clone();
{ let __nm_s = t_67;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_69 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_68 = __f0.clone();
r_69 = 1u8;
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
r_71 = r_70;
}
_ => {
__nm_trap();
}
}
}
if (r_71) != 0 {
t_72 = t_52.f_0.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(t_73), &*(Arc::<str>::from(".")));
t_75 = t_52.f_1.clone();
t_76 = t_75.f_0.clone();
t_77 = __nm_cat(&*(t_74), &*(t_76));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from(" has a read rule, so who may see it depends on the reader; a segment may not name it (SEG-005)")));
r_79 = { let mut __t = t_51; let __v = t_78; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_79 = t_51;
}
t_51 = r_79;
t_53 = (t_53).wrapping_add(1u64);
}
return t_51;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_8(mut cp_9: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_9, f_1: a0 };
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

pub fn k_strata_kernel_segments_draft_875a5cd2(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> { k_strata_kernel_segments_draft_875a5cd2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_0(mut cp_77: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> {
return { let __c0 = cp_77; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> { k_strata_kernel_segments_draft_875a5cd2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_1(mut cp_75: Tstrata_types_TenantState, mut cp_76: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> {
return { let __c0 = cp_75; let __c1 = cp_76; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> { k_strata_kernel_segments_draft_875a5cd2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_2(mut cp_72: Tstrata_types_TenantState, mut cp_73: Tstrata_types_Principal, mut cp_74: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> {
return { let __c0 = cp_72; let __c1 = cp_73; let __c2 = cp_74; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_ed72a8d3 { k_strata_kernel_segments_draft_875a5cd2_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_3(mut cp_4: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_13: Tstrata_types_ObjectTypeId, mut cp_14: Tstrata_types_FieldId, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3 {
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_9: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_10: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_11: u8 = 0u8;
let mut t_12: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_20: Tstd_Tuple2_ae1a42f6 = Tstd_Tuple2_ae1a42f6::__nm_zero();
let mut t_21: Tstrata_types_Result_d495bdd6 = Tstrata_types_Result_d495bdd6::__nm_zero();
let mut v_22: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut t_23: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_24: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_25: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_37: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_38: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_39: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_40: Arc<Vec<u8>> = Arc::new(Vec::new());
let mut t_41: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_42: u8 = 0u8;
let mut t_43: u8 = 0u8;
let mut t_44: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_45: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_46: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_47: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut x_48: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_49: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_50: Tstd_Tuple2_087c59bd = Tstd_Tuple2_087c59bd::__nm_zero();
let mut v_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_ed72a8d3 = Tstrata_types_Result_ed72a8d3::__nm_zero();
let mut t_53: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_54: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: u64 = 0u64;
let mut t_57: u64 = 0u64;
let mut v_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut r_62: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_63: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_64: Arc<str> = Arc::<str>::from("");
let mut r_65: Arc<str> = Arc::<str>::from("");
let mut x_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_68: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_69: Tstrata_types_Result_ed72a8d3 = Tstrata_types_Result_ed72a8d3::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_ed72a8d3 = Tstrata_types_Result_ed72a8d3::__nm_zero();
t_5 = cp_4.f_5.clone();
t_7 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_8 = Arc::new(Vec::<Tstrata_types_Check>::new());
x_9 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_4.clone(), cp_6.clone(), t_7, t_8);
t_10 = x_9.f_0.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_11 = __f0.clone();
t_12 = cp_4.f_5.clone();
x_15 = k_strata_kernel_segments_principal_field_p_ce588556_u(t_12, cp_13.clone(), cp_14.clone());
t_16 = __nm_bofu((((x_15.len() as u64)) as u128));
t_17 = Big::S(0i64);
t_18 = __nm_beq(t_16, t_17);
if (t_18) != 0 {
t_19 = x_9.f_1.clone();
x_20 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_4, cp_6, cp_13.clone(), cp_14.clone(), a0.clone(), t_19);
t_21 = x_20.f_0.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_0.clone();
t_24 = Arc::new(Vec::<u8>::new());
t_25 = { let mut __t = t_24; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_26 = { let mut __t = t_25; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_27 = { let mut __t = t_26; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_28 = { let mut __t = t_27; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_29 = { let mut __t = t_28; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_30 = { let mut __t = t_29; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_31 = { let mut __t = t_30; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_32 = { let mut __t = t_31; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_33 = { let mut __t = t_32; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_34 = { let mut __t = t_33; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_35 = { let mut __t = t_34; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_36 = { let mut __t = t_35; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_37 = { let mut __t = t_36; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_38 = { let mut __t = t_37; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_39 = { let mut __t = t_38; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_40 = { let mut __t = t_39; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_41 = k_strata_kernel_segments_segment_id_of_6f5db838(t_40);
t_42 = t_23.f_3.clone();
t_43 = v_22.f_1.clone();
t_44 = Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) };
t_45 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) };
t_46 = t_5.f_0.clone();
t_47 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) };
x_48 = Tstrata_kernel_segments_Segment { f_0: t_41, f_1: Arc::<str>::from("draft"), f_2: cp_13, f_3: a0, f_4: 0u64, f_5: t_42, f_6: t_43, f_7: t_44, f_8: t_45, f_9: cp_14, f_10: 0u8, f_11: t_46, f_12: 0u64, f_13: t_47 };
t_49 = v_22.f_0.clone();
t_50 = Tstd_Tuple2_087c59bd { f_0: x_48, f_1: t_49 };
r_52 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C0(t_50)) };
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
v_51 = __f0.clone();
r_52 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(v_51)) };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_52;
} else {
t_53 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_54 = t_53;
t_56 = 0u64;
t_57 = (x_15.len() as u64);
'l_L_58: loop {
__nm_tick("strata.kernel.segments.draft");
if ((((t_56) >= (t_57)) as u8)) != 0 {
break 'l_L_58;
} else {
}
t_55 = x_15[__nm_ix(t_56)].clone();
{ let __nm_s = t_54;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_62 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_59 = __f0.clone();
t_60 = __nm_cat(&*(v_59), &*(Arc::<str>::from("; ")));
t_61 = __nm_cat(&*(t_60), &*(t_55));
r_62 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_61)) };
}
_ => {
__nm_trap();
}
}
}
t_54 = r_62;
t_56 = (t_56).wrapping_add(1u64);
}
x_63 = t_54;
{ let __nm_s = x_63;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_65 = Arc::<str>::from("");
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_64 = __f0.clone();
r_65 = v_64;
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = x_9.f_1.clone();
t_68 = k_strata_kernel_segments_invalid_67836d3b_u(x_66, t_67);
r_69 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(t_68)) };
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
return r_71;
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

pub fn k_strata_kernel_segments_holds_capability_2de2fb15(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<str>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<str>) -> u8> { k_strata_kernel_segments_holds_capability_2de2fb15_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_0(mut cp_6: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<str>) -> u8> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_segments_holds_capability_2de2fb15_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Arc<str>) -> u8 {
let mut t_4: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_5: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
t_4 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a0)) };
t_5 = k_std_set_singleton_448112f6(t_4);
return k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, cp_3, t_5);
}

pub fn k_strata_kernel_segments_locate_b6f1ef24(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_rules_Lookup| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segments_locate_b6f1ef24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>>) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_0(mut cp_48: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = cp_48; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segments_locate_b6f1ef24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
let mut t_3: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut v_4: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_7: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_8: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_9: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_14: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_17: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_19: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_25: Tstrata_types_Result_ead41353 = Tstrata_types_Result_ead41353::__nm_zero();
let mut v_26: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_27: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_29: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut v_33: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut r_34: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_35: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>);
let mut t_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_38: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_39: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_40: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_41: u8 = 0u8;
let mut r_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_43: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_44: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_45: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut t_46: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_47: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
t_3 = a0.f_2.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
v_4 = __f0.clone();
t_6 = cp_2.f_2.clone();
t_7 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(cp_5, t_6, v_4);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_8 = __f0.clone();
{ let __nm_s = v_8;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_17 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_11 = cp_2.f_9.clone();
t_12 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_9.clone(), t_11);
t_13 = a0.f_1.clone();
t_14 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_13)) };
t_15 = k_std_Option_eq_07407058_u(t_10, t_12, t_14);
if (t_15) != 0 {
r_16 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_9)) };
} else {
r_16 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
r_19 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_17)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_18 = __f0.clone();
r_19 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_18)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_19;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
t_20 = cp_2.f_2.clone();
t_21 = cp_2.f_9.clone();
t_22 = a0.f_1.clone();
t_23 = t_22.f_0.clone();
t_24 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_23)) };
t_25 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(cp_5, t_20, t_21, t_24);
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
v_26 = __f0.clone();
t_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_28 = t_27;
t_30 = 0u64;
t_31 = (v_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.segments.locate");
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = v_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_34 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_29)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_33 = __f0.clone();
r_34 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_34;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_43 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_37 = cp_2.f_9.clone();
t_38 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_35.clone(), t_37);
t_39 = a0.f_1.clone();
t_40 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_39)) };
t_41 = k_std_Option_eq_07407058_u(t_36, t_38, t_40);
if (t_41) != 0 {
r_42 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_35)) };
} else {
r_42 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
r_45 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_43)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
v_44 = __f0.clone();
r_45 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_45;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
t_46 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
r_47 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_46)) };
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> { k_strata_kernel_segments_may_read_members_0d65a689_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>>) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_0(mut cp_59: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> {
return { let __c0 = cp_59; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_types_Result_c7820ccb { k_strata_kernel_segments_may_read_members_0d65a689_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut x_6: Tstd_Tuple2_4e3a805f = Tstd_Tuple2_4e3a805f::__nm_zero();
let mut t_7: Tstrata_types_Result_bf6b37d9 = Tstrata_types_Result_bf6b37d9::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_19: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_20: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_21: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_23: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_24: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_25: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_30: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_31: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_35: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_36: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_37: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_38: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_39: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_40: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut v_41: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_50: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_51: Arc<str> = Arc::<str>::from("");
let mut t_52: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_53: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_55: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut r_56: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_58: Tstrata_types_Result_c7820ccb = Tstrata_types_Result_c7820ccb::__nm_zero();
t_4 = k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(0u8);
t_5 = Arc::new(Vec::<Tstrata_types_Check>::new());
x_6 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_2.clone(), cp_3.clone(), t_4, t_5);
t_7 = x_6.f_0.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_kernel_segments_suspended_c659b527_u(cp_2.clone(), a0.clone());
if (t_9) != 0 {
t_10 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_11 = a0.f_1.clone();
t_12 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_11));
t_13 = __nm_cat(&*(t_12), &*(Arc::<str>::from(" is suspended: its definer may no longer read what it names (D-5028)")));
t_14 = k_strata_kernel_intent_DomainError_new_996df661_u(t_10, t_13);
t_15 = x_6.f_1.clone();
t_16 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:suspended"), Arc::<str>::from("the definer may no longer define this segment"));
t_17 = { let mut __t = t_15; let __v = t_16; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_18 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_14, t_17);
r_56 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_18)) };
} else {
t_19 = cp_2.f_5.clone();
x_20 = k_strata_kernel_segments_reads_of_21f88d02_u(t_19, a0.clone());
t_21 = x_20.f_2.clone();
t_22 = k_std_map_values_3b09f76e(t_21);
t_23 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.segments.may_read_members");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_29 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_30 = t_25.f_0.clone();
t_31 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_30)) };
t_32 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_2.clone(), cp_3.clone(), t_29, t_31);
t_33 = ((t_32) ^ (1u8));
if (t_33) != 0 {
t_34 = t_25.f_0.clone();
r_35 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_34)) };
} else {
r_35 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
r_37 = r_35;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_36 = __f0.clone();
r_37 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_37;
t_26 = (t_26).wrapping_add(1u64);
}
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_38 = x_6.f_1.clone();
t_39 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(Arc::<str>::from("segment:read"), Arc::<str>::from("may read the members"));
t_40 = { let mut __t = t_38; let __v = t_39; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
r_55 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_40)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_41 = __f0.clone();
x_42 = v_41.f_0.clone();
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) };
t_44 = a0.f_1.clone();
t_45 = __nm_cat(&*(Arc::<str>::from("the members of ")), &*(t_44));
t_46 = __nm_cat(&*(t_45), &*(Arc::<str>::from(" show what its predicate reads of ")));
t_47 = __nm_cat(&*(t_46), &*(x_42.clone()));
t_48 = __nm_cat(&*(t_47), &*(Arc::<str>::from(", which the reader may not read in full")));
t_49 = k_strata_kernel_intent_DomainError_new_996df661_u(t_43, t_48);
t_50 = x_6.f_1.clone();
t_51 = __nm_cat(&*(Arc::<str>::from("may not read every record of ")), &*(x_42));
t_52 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("segment:reach"), t_51);
t_53 = { let mut __t = t_50; let __v = t_52; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_54 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_49, t_53);
r_55 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_54)) };
}
_ => {
__nm_trap();
}
}
}
r_56 = r_55;
}
r_58 = r_56;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
v_57 = __f0.clone();
r_58 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
return r_58;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> { k_strata_kernel_segments_member_visible_1e130fae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_0(mut cp_46: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> {
return { let __c0 = cp_46; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> { k_strata_kernel_segments_member_visible_1e130fae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_1(mut cp_44: Tstrata_kernel_rules_Lookup, mut cp_45: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> {
return { let __c0 = cp_44; let __c1 = cp_45; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> { k_strata_kernel_segments_member_visible_1e130fae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_19(mut cp_20: Tstrata_types_TenantSchema, mut cp_23: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_21: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_24: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_25: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_28: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_29: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_30: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_31: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
let mut r_34: u8 = 0u8;
t_21 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_22 = cp_20.f_1.clone();
t_24 = k_std_map_get_72d7be2b_u(t_21, t_22, cp_23);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_34 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_27 = v_25.f_2.clone();
t_28 = k_std_map_get_57f6cd71_u(t_26, t_27, a0);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_29 = __f0.clone();
t_30 = v_29.f_6.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_32 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_31 = __f0.clone();
r_32 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_33 = r_32;
}
_ => {
__nm_trap();
}
}
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_2(mut cp_41: Tstrata_kernel_rules_Lookup, mut cp_42: Tstrata_types_Principal, mut cp_43: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> {
return { let __c0 = cp_41; let __c1 = cp_42; let __c2 = a0; let __c3 = cp_43; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c4a3b3f7 { k_strata_kernel_segments_member_visible_1e130fae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_3(mut cp_4: Tstrata_kernel_rules_Lookup, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_types_Record, mut cp_10: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_7: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_8: u8 = 0u8;
let mut t_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_12: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_13: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_17: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut x_18: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut r_38: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_39: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_40: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
t_7 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_4.clone(), cp_5, cp_6, a0);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_8 = __f0.clone();
if (v_8) != 0 {
t_9 = cp_4.f_0.clone();
t_11 = t_9.f_5.clone();
x_12 = k_strata_kernel_segments_reads_of_21f88d02_u(t_11, cp_10.clone());
t_13 = x_12.f_0.clone();
t_14 = k_std_set_elements_78e553b6(t_13);
t_15 = Arc::new(Vec::<Tstrata_types_FieldId>::new());
t_16 = cp_10.f_9.clone();
t_17 = { let mut __t = t_15; let __v = t_16; __nm_push("strata.kernel.segments.member_visible", &mut __t, __v); __t };
x_18 = k_std_array_concat_02eb6597_u(t_14, t_17);
t_35 = { let __c0 = t_9.f_5.clone(); let __c1 = cp_10.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_member_visible_1e130fae_l_19(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_36 = k_std_array_any_5fb98682_u(t_35, x_18);
t_37 = ((t_36) ^ (1u8));
r_38 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_37)) };
} else {
r_38 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}
r_40 = r_38;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_39 = __f0.clone();
r_40 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_39)) };
}
_ => {
__nm_trap();
}
}
}
return r_40;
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

pub fn k_strata_kernel_segments_plan_change_7c6bc03f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> { k_strata_kernel_segments_plan_change_7c6bc03f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_0(mut cp_299: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> {
return { let __c0 = cp_299; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_DomainEvent>>| -> Tstrata_kernel_segments_ChangePlan { k_strata_kernel_segments_plan_change_7c6bc03f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1(mut cp_3: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_12: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_2: Arc<Vec<Tstd_Tuple2_6da49e2a>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_7: Tstd_Tuple2_a9e8399a = Tstd_Tuple2_a9e8399a::__nm_zero();
let mut t_8: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut x_13: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_14: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_16: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_17: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_18: Tstd_Tuple2_6da49e2a = Tstd_Tuple2_6da49e2a::__nm_zero();
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_23: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_24: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_25: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_26: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_27: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_28: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_29: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut x_30: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut t_31: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_37: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_40: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_52: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_53: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_54: u8 = 0u8;
let mut r_55: u8 = 0u8;
let mut r_56: u8 = 0u8;
let mut t_57: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_58: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_59: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_60: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_61: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_62: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_64: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_65: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_66: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_67: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_68: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_69: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_70: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_71: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_72: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_73: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_74: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_75: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_77: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_78: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_79: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_80: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_82: u8 = 0u8;
let mut r_83: u8 = 0u8;
let mut x_84: u8 = 0u8;
let mut t_85: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_86: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_87: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_88: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_89: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_90: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_91: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_92: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_93: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_94: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_95: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_96: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_97: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_98: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_100: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_101: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_102: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_103: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_104: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_105: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_106: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_107: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_108: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_109: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_110: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_111: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_112: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_113: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_114: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_115: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_116: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_117: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_118: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_119: u8 = 0u8;
let mut r_120: u8 = 0u8;
let mut x_121: u8 = 0u8;
let mut t_122: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_123: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_124: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_125: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_126: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_127: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_128: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_129: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_130: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_131: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_132: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_133: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_134: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_135: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_136: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_138: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_141: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_142: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_143: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_144: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_145: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_146: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_147: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_148: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_149: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_150: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_151: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_152: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_153: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_154: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_155: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_156: u8 = 0u8;
let mut r_157: u8 = 0u8;
let mut x_158: u8 = 0u8;
let mut t_159: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_160: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_161: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_162: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_163: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_164: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_165: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_166: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_167: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_168: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_169: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_170: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_171: u64 = 0u64;
let mut t_172: u64 = 0u64;
let mut t_174: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_175: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_176: u8 = 0u8;
let mut t_180: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_181: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_182: u8 = 0u8;
let mut t_183: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_184: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_185: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_186: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_187: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_188: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_189: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_190: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_191: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_192: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_193: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_194: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_195: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_196: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_197: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_198: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_199: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_200: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_201: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut v_202: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut x_203: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_204: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_205: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_206: Arc<Vec<Tstd_Tuple2_0a51185a>> = Arc::new(Vec::new());
let mut t_207: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_208: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_209: Tstd_Tuple2_0a51185a = Tstd_Tuple2_0a51185a::__nm_zero();
let mut t_210: u64 = 0u64;
let mut t_211: u64 = 0u64;
let mut t_213: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_214: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_215: u8 = 0u8;
let mut t_219: Arc<dyn Fn(Tstrata_types_FieldId) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>);
let mut t_220: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_221: u8 = 0u8;
let mut t_222: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_223: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_224: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_225: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_226: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut r_227: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_228: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut r_229: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_230: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_231: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut r_232: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut x_233: Tstd_Tuple2_8a3fb8e3 = Tstd_Tuple2_8a3fb8e3::__nm_zero();
let mut t_234: u8 = 0u8;
let mut t_235: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_236: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_237: Tstrata_types_DomainEvent = Tstrata_types_DomainEvent::__nm_zero();
let mut t_238: u64 = 0u64;
let mut t_239: u64 = 0u64;
let mut t_241: Tstrata_types_EventBody = Tstrata_types_EventBody::__nm_zero();
let mut v_242: Arc<str> = Arc::<str>::from("");
let mut v_243: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut v_244: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_245: u64 = 0u64;
let mut v_246: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_247: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_248: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_249: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_250: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_251: Tstd_Option_ccceeea5 = Tstd_Option_ccceeea5::__nm_zero();
let mut v_252: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut v_253: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut v_254: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_255: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_256: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_257: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_258: Arc<str> = Arc::<str>::from("");
let mut v_259: Tstrata_types_LedgerAccountId = Tstrata_types_LedgerAccountId::__nm_zero();
let mut v_260: Tstrata_types_LedgerOwner = Tstrata_types_LedgerOwner::__nm_zero();
let mut v_261: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_262: Tstrata_types_LedgerScope = Tstrata_types_LedgerScope::__nm_zero();
let mut v_263: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_264: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_265: Tstrata_types_LedgerAmount = Tstrata_types_LedgerAmount::__nm_zero();
let mut v_266: u64 = 0u64;
let mut v_267: Arc<str> = Arc::<str>::from("");
let mut r_268: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_269: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_270: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut t_271: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_272: u64 = 0u64;
let mut t_273: u64 = 0u64;
let mut t_278: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_279: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_280: u8 = 0u8;
let mut t_281: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>);
let mut t_282: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_283: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_284: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut r_285: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut r_286: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_287: Tstd_Set_1e124318 = Tstd_Set_1e124318::__nm_zero();
let mut x_288: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_289: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_290: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_291: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_292: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_293: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_294: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_295: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>);
let mut t_296: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
let mut t_297: Tstd_Set_20622254 = Tstd_Set_20622254::__nm_zero();
let mut t_298: Arc<Vec<Tstrata_kernel_segments_Referencing>> = Arc::new(Vec::new());
x_2 = k_strata_kernel_segments_changes_14599c0f(a0.clone());
t_4 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_5 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_6 = Tstd_Tuple2_a9e8399a { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (cp_3.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = cp_3[__nm_ix(t_9)].clone();
x_13 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_12.clone(), t_8.clone());
t_14 = k_std_set_empty_1d526e9c();
t_15 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
t_16 = Tstd_Tuple2_8a3fb8e3 { f_0: t_14, f_1: t_15 };
t_17 = t_16;
t_19 = 0u64;
t_20 = (x_2.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = x_2[__nm_ix(t_19)].clone();
t_22 = t_18.f_0.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_23 = t_18.f_1.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_26 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_24 = __f0.clone();
t_25 = v_24.f_1.clone();
r_26 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_26;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_27 = __f0.clone();
t_28 = v_27.f_1.clone();
r_29 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_28)) };
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = x_30;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
t_31 = t_17.f_0.clone();
t_32 = t_17.f_1.clone();
r_232 = Tstd_Tuple2_8a3fb8e3 { f_0: t_31, f_1: t_32 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_33 = __f0.clone();
t_34 = t_8.f_2.clone();
t_35 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_33.clone(), t_34);
if (t_35) != 0 {
t_36 = t_18.f_0.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_56 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_37 = __f0.clone();
t_38 = t_18.f_1.clone();
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_55 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
x_40 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_37, v_39);
t_41 = x_13.f_1.clone();
t_52 = { let __c0 = t_8.f_9.clone(); let __c1 = x_13.f_0.clone(); let __c2 = x_13.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_42(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_53 = k_std_set_elements_78e553b6(x_40);
t_54 = k_std_array_any_5fb98682_u(t_52, t_53);
r_55 = ((t_41) | (t_54));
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
t_57 = t_18.f_0.clone();
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_58 = t_18.f_1.clone();
{ let __nm_s = t_58;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_70 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_59 = __f0.clone();
t_60 = t_8.f_9.clone();
t_61 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_59.clone(), t_60);
{ let __nm_s = t_61;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_69 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_62 = __f0.clone();
t_63 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_64 = t_17.f_0.clone();
t_65 = t_8.f_0.clone();
t_66 = v_59.f_0.clone();
t_67 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_66)) };
t_68 = Tstrata_kernel_segments_Target { f_0: t_65, f_1: v_62, f_2: t_67 };
r_69 = k_std_set_insert_4f68949e_u(t_63, t_64, t_68);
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
x_71 = r_70;
t_72 = t_18.f_0.clone();
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_91 = x_71;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_73 = __f0.clone();
t_74 = t_8.f_9.clone();
t_75 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_73, t_74);
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_90 = x_71;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_76 = __f0.clone();
t_77 = t_18.f_1.clone();
{ let __nm_s = t_77;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_78 = __f0.clone();
t_79 = t_8.f_9.clone();
t_80 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_78, t_79);
{ let __nm_s = t_80;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_82 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_81 = __f0.clone();
r_82 = k_strata_types_PrincipalId_eq_f32e258b_u(v_81, v_76.clone());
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
if (x_84) != 0 {
r_89 = x_71;
} else {
t_85 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_86 = t_8.f_0.clone();
t_87 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_88 = Tstrata_kernel_segments_Target { f_0: t_86, f_1: v_76, f_2: t_87 };
r_89 = k_std_set_insert_4f68949e_u(t_85, x_71, t_88);
}
r_90 = r_89;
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
t_92 = t_17.f_1.clone();
r_191 = Tstd_Tuple2_8a3fb8e3 { f_0: r_91, f_1: t_92 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_93 = __f0.clone();
t_94 = t_18.f_1.clone();
{ let __nm_s = t_94;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_95 = t_18.f_1.clone();
{ let __nm_s = t_95;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_107 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_96 = __f0.clone();
t_97 = t_8.f_9.clone();
t_98 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_96.clone(), t_97);
{ let __nm_s = t_98;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_106 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_99 = __f0.clone();
t_100 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_101 = t_17.f_0.clone();
t_102 = t_8.f_0.clone();
t_103 = v_96.f_0.clone();
t_104 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_103)) };
t_105 = Tstrata_kernel_segments_Target { f_0: t_102, f_1: v_99, f_2: t_104 };
r_106 = k_std_set_insert_4f68949e_u(t_100, t_101, t_105);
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
x_108 = r_107;
t_109 = t_18.f_0.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_128 = x_108;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_110 = __f0.clone();
t_111 = t_8.f_9.clone();
t_112 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_110, t_111);
{ let __nm_s = t_112;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_127 = x_108;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_113 = __f0.clone();
t_114 = t_18.f_1.clone();
{ let __nm_s = t_114;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_120 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_115 = __f0.clone();
t_116 = t_8.f_9.clone();
t_117 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_115, t_116);
{ let __nm_s = t_117;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_119 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_118 = __f0.clone();
r_119 = k_strata_types_PrincipalId_eq_f32e258b_u(v_118, v_113.clone());
}
_ => {
__nm_trap();
}
}
}
r_120 = r_119;
}
_ => {
__nm_trap();
}
}
}
x_121 = r_120;
if (x_121) != 0 {
r_126 = x_108;
} else {
t_122 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_123 = t_8.f_0.clone();
t_124 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_125 = Tstrata_kernel_segments_Target { f_0: t_123, f_1: v_113, f_2: t_124 };
r_126 = k_std_set_insert_4f68949e_u(t_122, x_108, t_125);
}
r_127 = r_126;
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
t_129 = t_17.f_1.clone();
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: r_128, f_1: t_129 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_130 = __f0.clone();
x_131 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_93, v_130.clone());
t_132 = t_18.f_1.clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_144 = t_17.f_0.clone();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_133 = __f0.clone();
t_134 = t_8.f_9.clone();
t_135 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_133.clone(), t_134);
{ let __nm_s = t_135;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_143 = t_17.f_0.clone();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_136 = __f0.clone();
t_137 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_138 = t_17.f_0.clone();
t_139 = t_8.f_0.clone();
t_140 = v_133.f_0.clone();
t_141 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_140)) };
t_142 = Tstrata_kernel_segments_Target { f_0: t_139, f_1: v_136, f_2: t_141 };
r_143 = k_std_set_insert_4f68949e_u(t_137, t_138, t_142);
}
_ => {
__nm_trap();
}
}
}
r_144 = r_143;
}
_ => {
__nm_trap();
}
}
}
x_145 = r_144;
t_146 = t_18.f_0.clone();
{ let __nm_s = t_146;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_165 = x_145;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_147 = __f0.clone();
t_148 = t_8.f_9.clone();
t_149 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_147, t_148);
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_164 = x_145;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_150 = __f0.clone();
t_151 = t_18.f_1.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_157 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_152 = __f0.clone();
t_153 = t_8.f_9.clone();
t_154 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_152, t_153);
{ let __nm_s = t_154;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_156 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_155 = __f0.clone();
r_156 = k_strata_types_PrincipalId_eq_f32e258b_u(v_155, v_150.clone());
}
_ => {
__nm_trap();
}
}
}
r_157 = r_156;
}
_ => {
__nm_trap();
}
}
}
x_158 = r_157;
if (x_158) != 0 {
r_163 = x_145;
} else {
t_159 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_160 = t_8.f_0.clone();
t_161 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) };
t_162 = Tstrata_kernel_segments_Target { f_0: t_160, f_1: v_150, f_2: t_161 };
r_163 = k_std_set_insert_4f68949e_u(t_159, x_145, t_162);
}
r_164 = r_163;
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
}
_ => {
__nm_trap();
}
}
}
t_166 = x_13.f_2.clone();
t_167 = k_std_map_entries_72674ccf(t_166);
t_168 = t_17.f_1.clone();
t_169 = t_168;
t_171 = 0u64;
t_172 = (t_167.len() as u64);
'l_L_173: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_171) >= (t_172)) as u8)) != 0 {
break 'l_L_173;
} else {
}
t_170 = t_167[__nm_ix(t_171)].clone();
t_174 = t_170.f_1.clone();
t_175 = t_174.f_0.clone();
t_176 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_175, v_33.clone());
if (t_176) != 0 {
t_180 = { let __c0 = t_174.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_177(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_181 = k_std_set_elements_78e553b6(x_131.clone());
t_182 = k_std_array_any_5fb98682_u(t_180, t_181);
if (t_182) != 0 {
t_183 = t_8.f_0.clone();
t_184 = t_8.f_2.clone();
t_185 = t_170.f_0.clone();
t_186 = v_130.f_0.clone();
t_187 = Tstrata_kernel_segments_Referencing { f_0: t_183, f_1: t_184, f_2: t_185, f_3: t_186 };
r_188 = { let mut __t = t_169; let __v = t_187; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_188 = t_169;
}
r_189 = r_188;
} else {
r_189 = t_169;
}
t_169 = r_189;
t_171 = (t_171).wrapping_add(1u64);
}
r_190 = Tstd_Tuple2_8a3fb8e3 { f_0: r_165, f_1: t_169 };
}
_ => {
__nm_trap();
}
}
}
r_191 = r_190;
}
_ => {
__nm_trap();
}
}
}
r_194 = r_191;
} else {
t_192 = t_17.f_0.clone();
t_193 = t_17.f_1.clone();
r_194 = Tstd_Tuple2_8a3fb8e3 { f_0: t_192, f_1: t_193 };
}
r_231 = r_194;
} else {
t_195 = t_18.f_0.clone();
{ let __nm_s = t_195;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_196 = t_17.f_0.clone();
t_197 = t_17.f_1.clone();
r_230 = Tstd_Tuple2_8a3fb8e3 { f_0: t_196, f_1: t_197 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_198 = __f0.clone();
t_199 = t_18.f_1.clone();
{ let __nm_s = t_199;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_200 = t_17.f_0.clone();
t_201 = t_17.f_1.clone();
r_229 = Tstd_Tuple2_8a3fb8e3 { f_0: t_200, f_1: t_201 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_202 = __f0.clone();
x_203 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_198, v_202.clone());
t_204 = t_17.f_0.clone();
t_205 = x_13.f_2.clone();
t_206 = k_std_map_entries_72674ccf(t_205);
t_207 = t_17.f_1.clone();
t_208 = t_207;
t_210 = 0u64;
t_211 = (t_206.len() as u64);
'l_L_212: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_210) >= (t_211)) as u8)) != 0 {
break 'l_L_212;
} else {
}
t_209 = t_206[__nm_ix(t_210)].clone();
t_213 = t_209.f_1.clone();
t_214 = t_213.f_0.clone();
t_215 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_214, v_33.clone());
if (t_215) != 0 {
t_219 = { let __c0 = t_213.f_1.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_216(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_220 = k_std_set_elements_78e553b6(x_203.clone());
t_221 = k_std_array_any_5fb98682_u(t_219, t_220);
if (t_221) != 0 {
t_222 = t_8.f_0.clone();
t_223 = t_8.f_2.clone();
t_224 = t_209.f_0.clone();
t_225 = v_202.f_0.clone();
t_226 = Tstrata_kernel_segments_Referencing { f_0: t_222, f_1: t_223, f_2: t_224, f_3: t_225 };
r_227 = { let mut __t = t_208; let __v = t_226; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_227 = t_208;
}
r_228 = r_227;
} else {
r_228 = t_208;
}
t_208 = r_228;
t_210 = (t_210).wrapping_add(1u64);
}
r_229 = Tstd_Tuple2_8a3fb8e3 { f_0: t_204, f_1: t_208 };
}
_ => {
__nm_trap();
}
}
}
r_230 = r_229;
}
_ => {
__nm_trap();
}
}
}
r_231 = r_230;
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
t_17 = r_232;
t_19 = (t_19).wrapping_add(1u64);
}
x_233 = t_17;
t_234 = x_13.f_4.clone();
if (t_234) != 0 {
t_235 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_236 = t_235;
t_238 = 0u64;
t_239 = (a0.len() as u64);
'l_L_240: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_238) >= (t_239)) as u8)) != 0 {
break 'l_L_240;
} else {
}
t_237 = a0[__nm_ix(t_238)].clone();
t_241 = t_237.f_6.clone();
{ let __nm_s = t_241;
match &*__nm_s.v {
__nm_Tstrata_types_EventBody::C0(__f0) => {
v_242 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C1(__f0, __f1, __f2) => {
v_243 = __f0.clone();
v_244 = __f1.clone();
v_245 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
v_246 = __f0.clone();
v_247 = __f1.clone();
r_268 = { let mut __t = t_236; let __v = v_246; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
__nm_Tstrata_types_EventBody::C3(__f0) => {
v_248 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C4(__f0, __f1, __f2) => {
v_249 = __f0.clone();
v_250 = __f1.clone();
v_251 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C5(__f0) => {
v_252 = __f0.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C6(__f0, __f1, __f2) => {
v_253 = __f0.clone();
v_254 = __f1.clone();
v_255 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C7(__f0, __f1, __f2) => {
v_256 = __f0.clone();
v_257 = __f1.clone();
v_258 = __f2.clone();
r_268 = t_236;
}
__nm_Tstrata_types_EventBody::C8(__f0, __f1, __f2, __f3, __f4, __f5, __f6, __f7, __f8) => {
v_259 = __f0.clone();
v_260 = __f1.clone();
v_261 = __f2.clone();
v_262 = __f3.clone();
v_263 = __f4.clone();
v_264 = __f5.clone();
v_265 = __f6.clone();
v_266 = __f7.clone();
v_267 = __f8.clone();
r_268 = t_236;
}
_ => {
__nm_trap();
}
}
}
t_236 = r_268;
t_238 = (t_238).wrapping_add(1u64);
}
t_269 = x_233.f_0.clone();
t_270 = t_269;
t_272 = 0u64;
t_273 = (t_236.len() as u64);
'l_L_274: loop {
__nm_tick("strata.kernel.segments.plan_change");
if ((((t_272) >= (t_273)) as u8)) != 0 {
break 'l_L_274;
} else {
}
t_271 = t_236[__nm_ix(t_272)].clone();
t_278 = { let __c0 = t_271.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_275(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_279 = k_std_set_elements_c3cea6e8(t_270.clone());
t_280 = k_std_array_any_4deb9a73_u(t_278, t_279);
if (t_280) != 0 {
r_285 = t_270;
} else {
t_281 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_282 = t_8.f_0.clone();
t_283 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_284 = Tstrata_kernel_segments_Target { f_0: t_282, f_1: t_271, f_2: t_283 };
r_285 = k_std_set_insert_4f68949e_u(t_281, t_270, t_284);
}
t_270 = r_285;
t_272 = (t_272).wrapping_add(1u64);
}
r_286 = t_270;
} else {
r_286 = x_233.f_0.clone();
}
x_287 = r_286;
x_288 = k_std_set_elements_c3cea6e8(x_287);
t_289 = t_7.f_0.clone();
t_290 = k_std_array_concat_85ba4464_u(t_289, x_288);
t_291 = t_7.f_1.clone();
t_292 = x_233.f_1.clone();
t_293 = k_std_array_concat_5dae7524_u(t_291, t_292);
t_7 = Tstd_Tuple2_a9e8399a { f_0: t_290, f_1: t_293 };
t_9 = (t_9).wrapping_add(1u64);
}
t_294 = t_7.f_0.clone();
t_295 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_296 = t_7.f_1.clone();
t_297 = k_std_set_of_array_dfdbf636_u(t_295, t_296);
t_298 = k_std_set_elements_605ceef8(t_297);
return Tstrata_kernel_segments_ChangePlan { f_0: t_294, f_1: t_298 };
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

pub fn k_strata_kernel_segments_preview_d431df6f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> { k_strata_kernel_segments_preview_d431df6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_0(mut cp_98: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> {
return { let __c0 = cp_98; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> { k_strata_kernel_segments_preview_d431df6f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_1(mut cp_96: Tstrata_types_State, mut cp_97: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> {
return { let __c0 = a0; let __c1 = cp_96; let __c2 = cp_97; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> { k_strata_kernel_segments_preview_d431df6f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_2(mut cp_93: Tstrata_kernel_segments_Segment, mut cp_94: Tstrata_types_State, mut cp_95: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> {
return { let __c0 = cp_93; let __c1 = cp_94; let __c2 = a0; let __c3 = cp_95; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> { k_strata_kernel_segments_preview_d431df6f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_3(mut cp_89: Tstrata_kernel_segments_Segment, mut cp_90: Tstrata_types_State, mut cp_91: Arc<Vec<Tstrata_types_Record>>, mut cp_92: Tstrata_types_Principal, mut a0: u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> {
return { let __c0 = cp_89; let __c1 = cp_90; let __c2 = a0; let __c3 = cp_91; let __c4 = cp_92; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_81a8c75d { k_strata_kernel_segments_preview_d431df6f_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_4(mut cp_5: Tstrata_kernel_segments_Segment, mut cp_6: Tstrata_types_State, mut cp_13: u32, mut cp_21: Arc<Vec<Tstrata_types_Record>>, mut cp_37: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut t_7: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_8: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_9: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u32 = 0u32;
let mut t_16: u8 = 0u8;
let mut r_17: u32 = 0u32;
let mut r_18: u32 = 0u32;
let mut x_19: u32 = 0u32;
let mut x_20: Big = Big::default();
let mut x_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut r_24: Big = Big::default();
let mut x_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut x_28: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_30: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_31: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_32: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_33: u64 = 0u64;
let mut t_34: u64 = 0u64;
let mut v_36: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_38: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_39: u8 = 0u8;
let mut t_40: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_41: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_42: u32 = 0u32;
let mut t_43: u32 = 0u32;
let mut t_44: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut v_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_46: u32 = 0u32;
let mut x_47: u32 = 0u32;
let mut t_48: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_49: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: u32 = 0u32;
let mut t_52: u32 = 0u32;
let mut t_53: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_54: u32 = 0u32;
let mut t_55: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_56: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_57: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_58: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_59: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_60: u8 = 0u8;
let mut t_61: u32 = 0u32;
let mut t_62: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_63: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_64: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut r_65: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut t_66: u32 = 0u32;
let mut t_67: u32 = 0u32;
let mut t_68: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut r_69: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_70: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_71: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_72: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_73: Tstrata_types_Result_957c1b66 = Tstrata_types_Result_957c1b66::__nm_zero();
let mut v_74: Tstd_Tuple2_135984bc = Tstd_Tuple2_135984bc::__nm_zero();
let mut t_75: u32 = 0u32;
let mut t_76: u32 = 0u32;
let mut t_77: Tstrata_types_SegmentPreview = Tstrata_types_SegmentPreview::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Big = Big::default();
let mut t_80: Big = Big::default();
let mut t_81: Big = Big::default();
let mut t_82: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_83: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut r_84: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_85: Tstd_Tuple2_2e484fb6 = Tstd_Tuple2_2e484fb6::__nm_zero();
let mut v_86: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_87: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
let mut r_88: Tstrata_types_Result_81a8c75d = Tstrata_types_Result_81a8c75d::__nm_zero();
t_7 = cp_6.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_8 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_9 = k_strata_kernel_intent_DomainError_new_996df661_u(t_8, Arc::<str>::from("no such tenant"));
r_88 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_9)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_10 = __f0.clone();
t_11 = cp_6.f_2.clone();
x_12 = Tstrata_kernel_rules_Lookup { f_0: v_10, f_1: t_11 };
t_14 = (((cp_13) < (1u32)) as u8);
if (t_14) != 0 {
r_18 = 1u32;
} else {
t_15 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_16 = (((t_15) < (cp_13)) as u8);
if (t_16) != 0 {
r_17 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_17 = cp_13;
}
r_18 = r_17;
}
x_19 = r_18;
x_20 = __nm_bofu(((x_19) as u128));
x_22 = __nm_bofu((((cp_21.len() as u64)) as u128));
t_23 = __nm_blt(x_20.clone(), x_22.clone());
if (t_23) != 0 {
r_24 = x_20.clone();
} else {
r_24 = x_22.clone();
}
x_25 = r_24;
t_26 = Big::S(0i64);
t_27 = __nm_bofu((((cp_21.len() as u64)) as u128));
if (((__nm_blt(t_26.clone(), Big::S(0i64))) | (((__nm_blt(x_25.clone(), Big::S(0i64))) | (((__nm_blt(t_27.clone(), t_26.clone())) | (__nm_blt(__nm_bsub(t_27.clone(), t_26.clone()), x_25.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
x_28 = __nm_arr_slice("strata.kernel.segments.preview", cp_21.clone(), ((__nm_btos(t_26)) as u64), ((__nm_btos(x_25)) as u64));
t_29 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
t_30 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_29)) };
t_31 = t_30;
t_33 = 0u64;
t_34 = (x_28.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.preview");
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = x_28[__nm_ix(t_33)].clone();
{ let __nm_s = t_31.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_36 = __f0.clone();
t_38 = k_strata_kernel_read_visible_in_a16c2a52_u(x_12.clone(), cp_37.clone(), t_32.clone(), a0.clone());
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_39 = __f0.clone();
if (v_39) != 0 {
t_40 = cp_5.f_9.clone();
t_41 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_32.clone(), t_40);
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_42 = v_36.f_0.clone();
t_43 = v_36.f_1.clone();
t_44 = Tstd_Tuple2_135984bc { f_0: t_42, f_1: t_43 };
r_65 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_44)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_45 = __f0.clone();
t_46 = v_36.f_1.clone();
x_47 = (t_46).wrapping_add(1u32);
t_48 = k_strata_kernel_segments_evaluate_4531040b_u(cp_5.clone(), cp_6.clone(), t_32, v_45, a0.clone());
{ let __nm_s = t_48;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_49 = __f0.clone();
t_50 = v_49.f_0.clone();
if (t_50) != 0 {
t_51 = v_36.f_0.clone();
t_52 = (t_51).wrapping_add(1u32);
t_53 = Tstd_Tuple2_135984bc { f_0: t_52, f_1: x_47 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_53)) };
} else {
t_54 = v_36.f_0.clone();
t_55 = Tstd_Tuple2_135984bc { f_0: t_54, f_1: x_47 };
r_56 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_55)) };
}
r_64 = r_56;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_57 = __f0.clone();
t_58 = v_57.f_0.clone();
t_59 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) };
t_60 = k_strata_types_ErrorKind_eq_2f326402_u(t_58, t_59);
if (t_60) != 0 {
t_61 = v_36.f_0.clone();
t_62 = Tstd_Tuple2_135984bc { f_0: t_61, f_1: x_47 };
r_63 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_62)) };
} else {
r_63 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_57)) };
}
r_64 = r_63;
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_65;
} else {
t_66 = v_36.f_0.clone();
t_67 = v_36.f_1.clone();
t_68 = Tstd_Tuple2_135984bc { f_0: t_66, f_1: t_67 };
r_69 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_68)) };
}
r_71 = r_69;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_70 = __f0.clone();
r_71 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_70)) };
}
_ => {
__nm_trap();
}
}
}
r_73 = r_71;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_72 = __f0.clone();
r_73 = t_31;
}
_ => {
__nm_trap();
}
}
}
t_31 = r_73;
t_33 = (t_33).wrapping_add(1u64);
}
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
v_74 = __f0.clone();
t_75 = v_74.f_0.clone();
t_76 = v_74.f_1.clone();
t_77 = Tstrata_types_SegmentPreview { f_0: t_75, f_1: t_76 };
t_78 = __nm_blt(x_20.clone(), x_22);
if (t_78) != 0 {
t_79 = Big::S(1i64);
t_80 = __nm_bsub(x_20, t_79);
t_81 = __nm_bofu((((cp_21.len() as u64)) as u128));
if (((__nm_blt(t_80.clone(), Big::S(0i64))) | (__nm_ble(t_81, t_80.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_82 = cp_21[__nm_ix(((__nm_btos(t_80)) as u64))].clone();
t_83 = t_82.f_0.clone();
r_84 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_83)) };
} else {
r_84 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}
t_85 = Tstd_Tuple2_2e484fb6 { f_0: t_77, f_1: r_84 };
r_87 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_85)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
v_86 = __f0.clone();
r_87 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_86)) };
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
return r_88;
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_0(mut cp_37: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = a0; let __c1 = cp_37; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<Vec<Arc<str>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_1(mut cp_2: Tstrata_types_ObjectTypeId, mut cp_3: Tstrata_types_TenantSchema, mut a0: Tstrata_types_FieldId) -> Arc<Vec<Arc<str>>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_6: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut v_10: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut x_13: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_21: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_22: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: u8 = 0u8;
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_5 = cp_3.f_1.clone();
x_6 = k_std_map_get_72d7be2b_u(t_4, t_5, cp_2.clone());
{ let __nm_s = x_6;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
t_7 = Arc::new(Vec::<Arc<str>>::new());
t_8 = cp_2.f_0.clone();
t_9 = __nm_cat(&*(Arc::<str>::from("unknown subject object type ")), &*(t_8));
r_36 = { let mut __t = t_7; let __v = t_9; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_10 = __f0.clone();
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = v_10.f_2.clone();
x_13 = k_std_map_get_57f6cd71_u(t_11, t_12, a0.clone());
{ let __nm_s = x_13;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_14 = Arc::new(Vec::<Arc<str>>::new());
t_15 = cp_2.f_0.clone();
t_16 = __nm_cat(&*(Arc::<str>::from("unknown field ")), &*(t_15));
t_17 = __nm_cat(&*(t_16), &*(Arc::<str>::from(".")));
t_18 = a0.f_0.clone();
t_19 = __nm_cat(&*(t_17), &*(t_18));
r_35 = { let mut __t = t_14; let __v = t_19; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_20 = __f0.clone();
t_21 = v_20.f_2.clone();
t_22 = Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) };
t_23 = k_strata_types_FieldType_eq_ed28b960_u(t_21, t_22);
t_24 = v_20.f_3.clone();
t_25 = v_20.f_4.clone();
t_26 = ((t_24) & (t_25));
t_27 = ((t_23) & (t_26));
if (t_27) != 0 {
r_34 = Arc::new(Vec::<Arc<str>>::new());
} else {
t_28 = Arc::new(Vec::<Arc<str>>::new());
t_29 = cp_2.f_0.clone();
t_30 = __nm_cat(&*(t_29), &*(Arc::<str>::from(".")));
t_31 = a0.f_0.clone();
t_32 = __nm_cat(&*(t_30), &*(t_31));
t_33 = __nm_cat(&*(t_32), &*(Arc::<str>::from(" holds the principal of the person, so it must be a required unique string field (SEG-1548)")));
r_34 = { let mut __t = t_28; let __v = t_33; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
r_35 = r_34;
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
return r_36;
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_record_needs_61eed0a7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_0(mut cp_22: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_record_needs_61eed0a7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_1(mut cp_3: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_14: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_17: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_18: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_19: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_21: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
t_2 = Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
t_4 = { let mut __t = t_2; let __v = cp_3.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_6 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.record_needs");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = cp_3.f_9.clone();
t_13 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_8.clone(), t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_21 = t_7;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_14 = __f0.clone();
t_15 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_16 = cp_3.f_0.clone();
t_17 = t_8.f_0.clone();
t_18 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_17)) };
t_19 = Tstrata_kernel_segments_Target { f_0: t_16, f_1: v_14, f_2: t_18 };
t_20 = { let mut __t = t_15; let __v = t_19; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_21 = k_std_array_concat_85ba4464_u(t_7, t_20);
}
_ => {
__nm_trap();
}
}
}
t_7 = r_21;
t_9 = (t_9).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_4, cp_5, t_7);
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

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(mut cp_120: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = cp_120; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Arc<str>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<str>>> {
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_11: Tstd_Map_2a33b0c7 = Tstd_Map_2a33b0c7::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_b29f2922>> = Arc::new(Vec::new());
let mut t_13: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_18: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_19: u64 = 0u64;
let mut t_20: u64 = 0u64;
let mut t_22: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_23: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_24: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_26: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_27: Tstd_Tuple2_b29f2922 = Tstd_Tuple2_b29f2922::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Tstd_Set_9f8c6afd = Tstd_Set_9f8c6afd::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_FieldId>> = Arc::new(Vec::new());
let mut t_35: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>);
let mut t_36: Arc<Vec<Tstd_Tuple2_8f02d251>> = Arc::new(Vec::new());
let mut t_37: u64 = 0u64;
let mut t_38: u64 = 0u64;
let mut t_40: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_41: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_42: Tstd_Tuple2_8f02d251 = Tstd_Tuple2_8f02d251::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_48: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_49: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_50: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_53: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_54: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_55: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_56: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_57: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_58: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_59: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_60: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_61: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_63: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_64: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: Arc<str> = Arc::<str>::from("");
let mut t_72: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut v_76: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_77: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_78: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut t_81: Arc<str> = Arc::<str>::from("");
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Arc<str> = Arc::<str>::from("");
let mut t_87: Arc<str> = Arc::<str>::from("");
let mut t_88: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut r_92: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_93: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_94: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_95: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_96: Big = Big::default();
let mut t_97: Big = Big::default();
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_100: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_101: Tstrata_types_Result_971ee488 = Tstrata_types_Result_971ee488::__nm_zero();
let mut v_102: Tstrata_kernel_segments_Analysis = Tstrata_kernel_segments_Analysis::__nm_zero();
let mut v_103: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_104: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_105: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: u64 = 0u64;
let mut t_108: u64 = 0u64;
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut r_115: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_116: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_117: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (cp_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = cp_2[__nm_ix(t_6)].clone();
t_10 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_9.clone(), t_5.clone());
t_11 = t_10.f_2.clone();
t_12 = k_std_map_values_3b09f76e(t_11);
t_13 = t_10.f_0.clone();
t_14 = k_std_set_elements_78e553b6(t_13);
t_17 = { let __c0 = t_5.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_18 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_19 = 0u64;
t_20 = (t_14.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
{ let __v = (&*(t_17.clone()))(t_14[__nm_ix(t_19)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_18, __v); }
t_19 = (t_19).wrapping_add(1u64);
}
t_22 = t_5.f_2.clone();
t_23 = t_5.f_9.clone();
t_24 = Tstd_Tuple2_8f02d251 { f_0: t_22, f_1: t_23 };
t_25 = { let mut __t = t_18; let __v = t_24; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_12.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_12[__nm_ix(t_28)].clone();
t_31 = t_27.f_1.clone();
t_32 = k_std_set_elements_78e553b6(t_31);
t_35 = { let __c0 = t_27.f_0.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_36 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_37 = 0u64;
t_38 = (t_32.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
{ let __v = (&*(t_35.clone()))(t_32[__nm_ix(t_37)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_36, __v); }
t_37 = (t_37).wrapping_add(1u64);
}
t_26 = k_std_array_concat_b1c4d4b8_u(t_26, t_36);
t_28 = (t_28).wrapping_add(1u64);
}
t_40 = Arc::new(Vec::<Arc<str>>::new());
t_41 = t_40;
t_43 = 0u64;
t_44 = (t_26.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_26[__nm_ix(t_43)].clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_47 = cp_9.f_1.clone();
t_48 = t_42.f_0.clone();
t_49 = k_std_map_get_72d7be2b_u(t_46, t_47, t_48);
{ let __nm_s = t_49;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_54 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_50 = __f0.clone();
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_52 = v_50.f_2.clone();
t_53 = t_42.f_1.clone();
r_54 = k_std_map_get_57f6cd71_u(t_51, t_52, t_53);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_54;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_94 = t_41;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_55 = __f0.clone();
t_56 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_57 = a0.f_1.clone();
t_58 = t_42.f_0.clone();
t_59 = k_std_map_get_72d7be2b_u(t_56, t_57, t_58);
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_64 = Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_62 = v_60.f_2.clone();
t_63 = t_42.f_1.clone();
r_64 = k_std_map_get_57f6cd71_u(t_61, t_62, t_63);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_64;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
t_65 = t_5.f_1.clone();
t_66 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_65));
t_67 = __nm_cat(&*(t_66), &*(Arc::<str>::from(" names ")));
t_68 = t_42.f_0.clone();
t_69 = t_68.f_0.clone();
t_70 = __nm_cat(&*(t_67), &*(t_69));
t_71 = __nm_cat(&*(t_70), &*(Arc::<str>::from(".")));
t_72 = t_42.f_1.clone();
t_73 = t_72.f_0.clone();
t_74 = __nm_cat(&*(t_71), &*(t_73));
t_75 = __nm_cat(&*(t_74), &*(Arc::<str>::from(", which the change removes (SEG-006)")));
r_93 = { let mut __t = t_41; let __v = t_75; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_76 = __f0.clone();
t_77 = v_55.f_2.clone();
t_78 = v_76.f_2.clone();
t_79 = k_strata_types_FieldType_eq_ed28b960_u(t_77, t_78);
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
t_81 = t_5.f_1.clone();
t_82 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_81));
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" names ")));
t_84 = t_42.f_0.clone();
t_85 = t_84.f_0.clone();
t_86 = __nm_cat(&*(t_83), &*(t_85));
t_87 = __nm_cat(&*(t_86), &*(Arc::<str>::from(".")));
t_88 = t_42.f_1.clone();
t_89 = t_88.f_0.clone();
t_90 = __nm_cat(&*(t_87), &*(t_89));
t_91 = __nm_cat(&*(t_90), &*(Arc::<str>::from(", which the change retypes (SEG-006)")));
r_92 = { let mut __t = t_41; let __v = t_91; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_92 = t_41;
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
t_41 = r_94;
t_43 = (t_43).wrapping_add(1u64);
}
x_95 = t_41;
t_96 = __nm_bofu((((x_95.len() as u64)) as u128));
t_97 = Big::S(0i64);
t_98 = __nm_beq(t_96, t_97);
if (t_98) != 0 {
t_99 = t_5.f_2.clone();
t_100 = t_5.f_3.clone();
t_101 = k_strata_kernel_segments_analyze_3fa0f092_u(a0.clone(), t_99, t_100);
{ let __nm_s = t_101;
match &*__nm_s.v {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
v_102 = __f0.clone();
r_115 = Arc::new(Vec::<Arc<str>>::new());
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
v_103 = __f0.clone();
t_104 = Arc::new(Vec::<Arc<str>>::new());
t_105 = t_104;
t_107 = 0u64;
t_108 = (v_103.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = v_103[__nm_ix(t_107)].clone();
t_110 = t_5.f_1.clone();
t_111 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(": ")));
t_113 = __nm_cat(&*(t_112), &*(t_106));
t_114 = __nm_cat(&*(t_113), &*(Arc::<str>::from(" (SEG-006)")));
{ let __v = t_114; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_105, __v); }
t_107 = (t_107).wrapping_add(1u64);
}
r_115 = t_105;
}
_ => {
__nm_trap();
}
}
}
t_116 = t_5.f_2.clone();
t_117 = t_5.f_9.clone();
t_118 = k_strata_kernel_segments_principal_field_p_ce588556_u(a0.clone(), t_116, t_117);
r_119 = k_std_array_concat_2da9cacc_u(r_115, t_118);
} else {
r_119 = x_95;
}
t_4 = k_std_array_concat_2da9cacc_u(t_4, r_119);
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_15(mut cp_16: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_16, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_33(mut cp_34: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_34, f_1: a0 };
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

pub fn k_strata_kernel_segments_stamp_cc652fbc(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { k_strata_kernel_segments_stamp_cc652fbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>) };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_0(mut cp_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_7: Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent> = (Arc::new(|_p0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>);
let mut t_8: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
t_7 = { let __c0 = a0.f_0.clone(); let __c1 = a0.f_3.clone(); let __c2 = a0.f_1.clone(); let __c3 = a0.f_4.clone(); (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { k_strata_kernel_segments_stamp_cc652fbc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>) };
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
t_9 = 0u64;
t_10 = (cp_1.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.stamp");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
{ let __v = (&*(t_7.clone()))(cp_1[__nm_ix(t_9)].clone()); __nm_push("strata.kernel.segments.stamp", &mut t_8, __v); }
t_9 = (t_9).wrapping_add(1u64);
}
return t_8;
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Timestamp, mut cp_5: Tstrata_types_Principal, mut cp_6: Arc<str>, mut a0: Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent {
return Tstrata_kernel_segments_SegmentEvent { f_0: cp_3, f_1: cp_4, f_2: cp_5, f_3: cp_6, f_4: a0 };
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

pub fn k_strata_kernel_segments_suspended_c659b527(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_suspended_c659b527_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
}

pub fn k_strata_kernel_segments_suspended_c659b527_l_0(mut cp_3: Tstrata_types_TenantState, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_1: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_2: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_5: Tstrata_kernel_segments_Reads = Tstrata_kernel_segments_Reads::__nm_zero();
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_11: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_12: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_13: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: u8 = 0u8;
let mut r_18: u8 = 0u8;
t_1 = a0.f_8.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_18 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_2 = __f0.clone();
t_4 = cp_3.f_5.clone();
x_5 = k_strata_kernel_segments_reads_of_21f88d02_u(t_4, a0.clone());
t_6 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_2.clone())) };
t_7 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_8 = k_strata_kernel_segments_holds_capability_2de2fb15_u(cp_3.clone(), t_6, t_7);
t_9 = ((t_8) ^ (1u8));
t_10 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_2)) };
t_11 = a0.f_2.clone();
t_12 = a0.f_9.clone();
t_13 = k_strata_kernel_segments_definer_problems_777608ef_u(cp_3, t_10, t_11, t_12, x_5);
t_14 = __nm_bofu((((t_13.len() as u64)) as u128));
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = ((t_16) ^ (1u8));
r_18 = ((t_9) | (t_17));
}
_ => {
__nm_trap();
}
}
}
return r_18;
}

pub fn k_strata_kernel_segments_targets_99f1badf(mut a0: Tstrata_kernel_segments_ChangePlan) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> { k_strata_kernel_segments_targets_99f1badf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_0(mut cp_160: Tstrata_kernel_segments_ChangePlan, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> {
return { let __c0 = cp_160; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_9c80922e>>| -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> { k_strata_kernel_segments_targets_99f1badf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_1(mut cp_158: Tstrata_kernel_segments_ChangePlan, mut cp_159: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> {
return { let __c0 = cp_158; let __c1 = cp_159; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_3aa39e81| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> { k_strata_kernel_segments_targets_99f1badf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_15(mut cp_17: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
let mut t_16: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
t_16 = a0.f_0.clone();
return k_strata_types_SegmentId_eq_70eafeff_u(t_16, cp_17);
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_2(mut cp_155: Tstrata_kernel_segments_ChangePlan, mut cp_156: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_157: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a0: Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> {
return { let __c0 = cp_155; let __c1 = cp_156; let __c2 = cp_157; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> { k_strata_kernel_segments_targets_99f1badf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_3(mut cp_151: Tstrata_kernel_segments_ChangePlan, mut cp_152: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_153: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_154: Tstd_Map_3aa39e81, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> {
return { let __c0 = cp_151; let __c1 = cp_152; let __c2 = a0; let __c3 = cp_153; let __c4 = cp_154; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9fae6ad9 { k_strata_kernel_segments_targets_99f1badf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4(mut cp_5: Tstrata_kernel_segments_ChangePlan, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_35: u64, mut cp_52: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_100: Tstd_Map_3aa39e81, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_9: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_10: Tstd_Tuple2_9fae6ad9 = Tstd_Tuple2_9fae6ad9::__nm_zero();
let mut t_11: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_18: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>);
let mut t_19: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_20: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Big = Big::default();
let mut x_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut r_27: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_31: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_34: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_36: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_37: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId> = (Arc::new(|_p0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>);
let mut t_42: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut x_46: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_47: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut x_48: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_50: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut x_51: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_53: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_54: Tstd_Tuple2_9c80922e = Tstd_Tuple2_9c80922e::__nm_zero();
let mut t_55: u64 = 0u64;
let mut t_56: u64 = 0u64;
let mut t_58: Tstrata_kernel_segments_Referencing = Tstrata_kernel_segments_Referencing::__nm_zero();
let mut t_59: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_60: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<Vec<Tstrata_types_Record>> = Arc::new(Vec::new());
let mut t_63: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_64: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_65: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_66: Big = Big::default();
let mut t_67: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_68: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_69: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_70: u64 = 0u64;
let mut t_71: u64 = 0u64;
let mut t_73: u8 = 0u8;
let mut t_74: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_75: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_76: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Big = Big::default();
let mut t_79: Big = Big::default();
let mut t_80: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_81: Big = Big::default();
let mut t_82: u8 = 0u8;
let mut t_83: Big = Big::default();
let mut t_84: Big = Big::default();
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut t_87: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_88: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_89: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut x_92: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_93: Big = Big::default();
let mut t_94: Big = Big::default();
let mut x_95: Big = Big::default();
let mut t_96: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>);
let mut t_98: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>);
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_da862ef4| -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>);
let mut t_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_102: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_103: Tstd_Tuple2_da862ef4 = Tstd_Tuple2_da862ef4::__nm_zero();
let mut t_104: Tstd_Option_f50695c4 = Tstd_Option_f50695c4::__nm_zero();
let mut v_105: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut r_106: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_107: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_108: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_109: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_110: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_111: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_112: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut v_114: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_115: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_116: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_117: u8 = 0u8;
let mut t_118: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_119: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_120: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_121: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_122: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_123: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_124: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_125: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_126: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_127: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_128: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut r_129: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_130: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_131: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_132: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut r_133: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut x_134: Tstd_Tuple5_6d2c9438 = Tstd_Tuple5_6d2c9438::__nm_zero();
let mut t_135: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_136: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_137: u8 = 0u8;
let mut t_138: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_141: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut t_142: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_143: u64 = 0u64;
let mut t_144: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_145: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_146: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut r_147: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
let mut r_148: Tstd_Tuple3_ac63af33 = Tstd_Tuple3_ac63af33::__nm_zero();
let mut t_149: Arc<Vec<Tstrata_kernel_segments_Target>> = Arc::new(Vec::new());
let mut t_150: Arc<Vec<Tstrata_kernel_segments_Batch>> = Arc::new(Vec::new());
t_7 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_8 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_9 = Tstd_Tuple2_9fae6ad9 { f_0: t_7, f_1: t_8 };
t_10 = t_9;
t_12 = 0u64;
t_13 = (cp_6.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = cp_6[__nm_ix(t_12)].clone();
t_18 = { let __c0 = t_11.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_19 = cp_5.f_0.clone();
x_20 = k_std_array_filter_95bb7281_u(t_18, t_19);
t_21 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_22 = __nm_bofu((((x_20.len() as u64)) as u128));
x_23 = __nm_blt(t_21, t_22);
if (x_23) != 0 {
t_24 = Big::S(0i64);
t_25 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_26 = __nm_bofu((((x_20.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), Big::S(0i64))) | (((__nm_blt(t_26.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_26.clone(), t_24.clone()), t_25.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
r_27 = __nm_arr_slice("strata.kernel.segments.targets", x_20, ((__nm_btos(t_24)) as u64), ((__nm_btos(t_25)) as u64));
} else {
r_27 = x_20;
}
x_28 = r_27;
if (x_23) != 0 {
t_29 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
t_30 = t_11.f_0.clone();
t_31 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
t_32 = t_11.f_4.clone();
t_33 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_34 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_36 = Tstrata_kernel_segments_Batch { f_0: t_30, f_1: t_31, f_2: t_32, f_3: t_33, f_4: t_34, f_5: cp_35, f_6: a0.clone() };
r_37 = { let mut __t = t_29; let __v = t_36; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_37 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}
x_38 = r_37;
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_l_40(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_42 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_43 = 0u64;
t_44 = (x_28.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(x_28[__nm_ix(t_43)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
x_46 = k_std_set_of_array_c128c3e2_u(t_39, t_42);
t_47 = t_10.f_0.clone();
x_48 = k_std_array_concat_85ba4464_u(t_47, x_28);
t_49 = t_10.f_1.clone();
x_50 = k_std_array_concat_27633ede_u(t_49, x_38);
x_51 = Tstd_Tuple3_ac63af33 { f_0: x_46, f_1: x_48, f_2: x_50 };
t_53 = x_51;
t_55 = 0u64;
t_56 = (cp_52.len() as u64);
'l_L_57: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = cp_52[__nm_ix(t_55)].clone();
t_58 = t_54.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = t_11.f_0.clone();
t_61 = k_strata_types_SegmentId_eq_70eafeff_u(t_59, t_60);
if (t_61) != 0 {
t_62 = t_54.f_1.clone();
t_63 = t_53.f_0.clone();
t_64 = t_53.f_1.clone();
t_65 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
t_66 = Big::S(0i64);
t_67 = Tstd_Tuple5_6d2c9438 { f_0: t_63, f_1: t_64, f_2: t_65, f_3: 0u8, f_4: t_66 };
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_62.len() as u64);
'l_L_72: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_62[__nm_ix(t_70)].clone();
t_73 = t_68.f_3.clone();
if (t_73) != 0 {
t_74 = t_68.f_0.clone();
t_75 = t_68.f_1.clone();
t_76 = t_68.f_2.clone();
t_77 = t_68.f_3.clone();
t_78 = t_68.f_4.clone();
r_133 = Tstd_Tuple5_6d2c9438 { f_0: t_74, f_1: t_75, f_2: t_76, f_3: t_77, f_4: t_78 };
} else {
t_79 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_80 = t_68.f_0.clone();
t_81 = k_std_set_size_fe7323d7(t_80);
t_82 = __nm_ble(t_79, t_81);
t_83 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_84 = t_68.f_4.clone();
t_85 = __nm_ble(t_83, t_84);
t_86 = ((t_82) | (t_85));
if (t_86) != 0 {
t_87 = t_68.f_0.clone();
t_88 = t_68.f_1.clone();
t_89 = t_68.f_2.clone();
t_90 = t_68.f_4.clone();
r_132 = Tstd_Tuple5_6d2c9438 { f_0: t_87, f_1: t_88, f_2: t_89, f_3: 1u8, f_4: t_90 };
} else {
t_91 = t_69.f_0.clone();
x_92 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_91)) };
t_93 = t_68.f_4.clone();
t_94 = Big::S(1i64);
x_95 = __nm_badd(t_93, t_94);
t_96 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_5f72b2af(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_101 = t_69.f_1.clone();
t_102 = t_69.f_0.clone();
t_103 = Tstd_Tuple2_da862ef4 { f_0: t_101, f_1: t_102 };
t_104 = k_std_map_get_b9492ba8_u(t_99, cp_100.clone(), t_103);
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_f50695c4::C0 => {
r_106 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_69.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
v_105 = __f0.clone();
r_106 = v_105;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_106;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_107 = t_68.f_0.clone();
t_108 = t_68.f_1.clone();
r_131 = Tstd_Tuple5_6d2c9438 { f_0: t_107, f_1: t_108, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_109 = __f0.clone();
t_110 = t_11.f_9.clone();
t_111 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_109, t_110);
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
t_112 = t_68.f_0.clone();
t_113 = t_68.f_1.clone();
r_130 = Tstd_Tuple5_6d2c9438 { f_0: t_112, f_1: t_113, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_114 = __f0.clone();
t_115 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_116 = t_68.f_0.clone();
t_117 = k_std_set_has_f7dc0dff_u(t_115, t_116, v_114.clone());
if (t_117) != 0 {
t_118 = t_68.f_0.clone();
t_119 = t_68.f_1.clone();
r_129 = Tstd_Tuple5_6d2c9438 { f_0: t_118, f_1: t_119, f_2: x_92, f_3: 0u8, f_4: x_95 };
} else {
t_120 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_121 = t_68.f_0.clone();
t_122 = k_std_set_insert_76d61f50_u(t_120, t_121, v_114.clone());
t_123 = t_68.f_1.clone();
t_124 = t_11.f_0.clone();
t_125 = t_69.f_0.clone();
t_126 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_125)) };
t_127 = Tstrata_kernel_segments_Target { f_0: t_124, f_1: v_114, f_2: t_126 };
t_128 = { let mut __t = t_123; let __v = t_127; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_129 = Tstd_Tuple5_6d2c9438 { f_0: t_122, f_1: t_128, f_2: x_92, f_3: 0u8, f_4: x_95 };
}
r_130 = r_129;
}
_ => {
__nm_trap();
}
}
}
r_131 = r_130;
}
_ => {
__nm_trap();
}
}
}
r_132 = r_131;
}
r_133 = r_132;
}
t_68 = r_133;
t_70 = (t_70).wrapping_add(1u64);
}
x_134 = t_68;
t_135 = x_134.f_0.clone();
t_136 = x_134.f_1.clone();
t_137 = x_134.f_3.clone();
if (t_137) != 0 {
t_138 = t_53.f_2.clone();
t_139 = t_11.f_0.clone();
t_140 = t_58.f_2.clone();
t_141 = t_58.f_3.clone();
t_142 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_140, t_141)) };
t_143 = t_11.f_4.clone();
t_144 = x_134.f_2.clone();
t_145 = Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) };
t_146 = Tstrata_kernel_segments_Batch { f_0: t_139, f_1: t_142, f_2: t_143, f_3: t_144, f_4: t_145, f_5: cp_35, f_6: a0.clone() };
r_147 = { let mut __t = t_138; let __v = t_146; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_147 = t_53.f_2.clone();
}
r_148 = Tstd_Tuple3_ac63af33 { f_0: t_135, f_1: t_136, f_2: r_147 };
} else {
r_148 = t_53;
}
t_53 = r_148;
t_55 = (t_55).wrapping_add(1u64);
}
t_149 = t_53.f_1.clone();
t_150 = t_53.f_2.clone();
t_10 = Tstd_Tuple2_9fae6ad9 { f_0: t_149, f_1: t_150 };
t_12 = (t_12).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_40(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1.clone();
}

pub fn k_strata_kernel_segments_test_predicate_29f63135(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> { k_strata_kernel_segments_test_predicate_29f63135_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_0(mut cp_66: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> {
return { let __c0 = cp_66; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> { k_strata_kernel_segments_test_predicate_29f63135_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_1(mut cp_64: Tstrata_types_State, mut cp_65: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> {
return { let __c0 = cp_64; let __c1 = a0; let __c2 = cp_65; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> { k_strata_kernel_segments_test_predicate_29f63135_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_2(mut cp_61: Tstrata_types_State, mut cp_62: Tstrata_kernel_segments_Segment, mut cp_63: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> {
return { let __c0 = cp_61; let __c1 = cp_62; let __c2 = cp_63; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> { k_strata_kernel_segments_test_predicate_29f63135_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_3(mut cp_57: Tstrata_types_State, mut cp_58: Tstrata_kernel_segments_Segment, mut cp_59: Tstrata_types_Principal, mut cp_60: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> {
return { let __c0 = cp_57; let __c1 = cp_58; let __c2 = a0; let __c3 = cp_59; let __c4 = cp_60; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c7f8ac6c { k_strata_kernel_segments_test_predicate_29f63135_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_4(mut cp_5: Tstrata_types_State, mut cp_10: Tstrata_kernel_segments_Segment, mut cp_14: Tstrata_types_PrincipalId, mut cp_29: Tstrata_types_Principal, mut cp_37: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut t_6: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_7: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_8: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_9: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut x_12: Tstrata_kernel_rules_Lookup = Tstrata_kernel_rules_Lookup::__nm_zero();
let mut t_13: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_15: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut x_16: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
let mut t_17: Tstrata_types_Result_0fb4ac60 = Tstrata_types_Result_0fb4ac60::__nm_zero();
let mut v_18: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut v_28: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_30: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_31: u8 = 0u8;
let mut v_32: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_33: u8 = 0u8;
let mut t_34: Tstrata_types_Result_472c5b80 = Tstrata_types_Result_472c5b80::__nm_zero();
let mut v_35: Tstrata_kernel_segments_Evaluation = Tstrata_kernel_segments_Evaluation::__nm_zero();
let mut t_36: u8 = 0u8;
let mut t_38: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_39: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_40: Tstrata_types_SegmentTestResult = Tstrata_types_SegmentTestResult::__nm_zero();
let mut v_41: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_42: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut t_43: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_44: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<str> = Arc::<str>::from("");
let mut t_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_52: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_53: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut v_54: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_55: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
let mut r_56: Tstrata_types_Result_c7f8ac6c = Tstrata_types_Result_c7f8ac6c::__nm_zero();
t_6 = cp_5.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_7 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) };
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, Arc::<str>::from("no such tenant"));
r_56 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_9 = __f0.clone();
t_11 = cp_5.f_2.clone();
x_12 = Tstrata_kernel_rules_Lookup { f_0: v_9, f_1: t_11 };
t_13 = cp_10.f_0.clone();
t_15 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
x_16 = Tstrata_kernel_segments_Target { f_0: t_13, f_1: cp_14.clone(), f_2: t_15 };
t_17 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_10.clone(), x_12.clone(), x_16);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
v_18 = __f0.clone();
{ let __nm_s = v_18;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_20 = cp_10.f_2.clone();
t_21 = t_20.f_0.clone();
t_22 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_21));
t_23 = __nm_cat(&*(t_22), &*(Arc::<str>::from(" record of ")));
t_24 = cp_14.f_0.clone();
t_25 = __nm_cat(&*(t_23), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from(" that the caller may read")));
t_27 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_26);
r_53 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_27)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_28 = __f0.clone();
t_30 = k_strata_kernel_read_visible_in_a16c2a52_u(x_12, cp_29, v_28.clone(), a0.clone());
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_31 = __f0.clone();
r_33 = v_31;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_32 = __f0.clone();
r_33 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_33) != 0 {
t_34 = k_strata_kernel_segments_evaluate_4531040b_u(cp_10.clone(), cp_5, v_28, cp_14, a0);
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
v_35 = __f0.clone();
t_36 = v_35.f_0.clone();
t_38 = cp_10.f_2.clone();
t_39 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(cp_37, t_38);
t_40 = Tstrata_types_SegmentTestResult { f_0: t_36, f_1: t_39 };
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_40)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
v_41 = __f0.clone();
r_42 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
r_52 = r_42;
} else {
t_43 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) };
t_44 = cp_10.f_2.clone();
t_45 = t_44.f_0.clone();
t_46 = __nm_cat(&*(Arc::<str>::from("no ")), &*(t_45));
t_47 = __nm_cat(&*(t_46), &*(Arc::<str>::from(" record of ")));
t_48 = cp_14.f_0.clone();
t_49 = __nm_cat(&*(t_47), &*(t_48));
t_50 = __nm_cat(&*(t_49), &*(Arc::<str>::from(" that the caller may read")));
t_51 = k_strata_kernel_intent_DomainError_new_996df661_u(t_43, t_50);
r_52 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_51)) };
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
v_54 = __f0.clone();
r_55 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_54)) };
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
return r_56;
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(mut cp_27: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> {
return { let __c0 = cp_27; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_d0358b3b| -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(mut cp_9: Tstrata_types_TenantState, mut cp_13: Tstrata_types_Principal, mut a0: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_2: Arc<Vec<Tstrata_types_SettingId>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
let mut t_5: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_10: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_11: Tstd_Option_81423e43 = Tstd_Option_81423e43::__nm_zero();
let mut v_12: Tstrata_types_SettingDef = Tstrata_types_SettingDef::__nm_zero();
let mut t_14: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
let mut x_15: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_16: u64 = 0u64;
let mut t_17: u64 = 0u64;
let mut t_18: Tstrata_types_SettingSource = Tstrata_types_SettingSource::__nm_zero();
let mut t_19: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_20: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut r_21: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut r_24: Tstrata_kernel_settings_Refinement = Tstrata_kernel_settings_Refinement::__nm_zero();
let mut t_25: Tstrata_kernel_settings_CopyDependency = Tstrata_kernel_settings_CopyDependency::__nm_zero();
let mut r_26: Arc<Vec<Tstrata_kernel_settings_CopyDependency>> = Arc::new(Vec::new());
t_2 = k_std_set_elements_171b1d66(a0);
t_3 = Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = cp_9.f_5.clone();
t_11 = k_strata_kernel_settings_definition_4873b07d_u(t_10, t_5.clone());
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_81423e43::C0 => {
r_26 = t_4;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
v_12 = __f0.clone();
t_14 = k_std_map_empty_5c451277();
x_15 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_9.clone(), v_12, cp_13.clone(), t_14);
t_16 = x_15.f_4.clone();
t_17 = x_15.f_5.clone();
t_18 = x_15.f_2.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_SettingSource::C0 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C1 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C2 => {
r_24 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_SettingSource::C3 => {
t_19 = x_15.f_3.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_55a4d743::C0 => {
r_21 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
r_24 = r_21;
}
__nm_Tstrata_types_SettingSource::C4 => {
{ let __nm_s = cp_13.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C1 => {
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) };
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
r_23 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_22)) };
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
t_25 = Tstrata_kernel_settings_CopyDependency { f_0: t_5, f_1: t_16, f_2: t_17, f_3: r_24 };
r_26 = { let mut __t = t_4; let __v = t_25; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_26;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_settings_may_read_effbd5bd(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_settings_may_read_effbd5bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut v_1: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_c3522f9c = Tstd_Option_c3522f9c::__nm_zero();
let mut v_5: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut r_6: u8 = 0u8;
let mut r_7: u8 = 0u8;
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_10: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_11: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_7 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_1 = __f0.clone();
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_automation_automation_role_d889f745_u(t_3, v_1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_c3522f9c::C0 => {
r_6 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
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
_ => {
__nm_trap();
}
}
}
if (r_7) != 0 {
r_11 = 1u8;
} else {
t_8 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_9 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_8)) };
t_10 = k_std_set_singleton_448112f6(t_9);
r_11 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, a0, t_10);
}
return r_11;
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_c2a7e261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_2: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_2 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(mut cp_15: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = cp_15; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_9: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>);
let mut t_11: Arc<Vec<Tstrata_types_SettingResolution>> = Arc::new(Vec::new());
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_settings_all_definitions_5b01acd2(t_3);
t_10 = { let __c0 = cp_2; let __c1 = cp_9; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_11 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_12 = 0u64;
t_13 = (t_4.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
{ let __v = (&*(t_10.clone()))(t_4[__nm_ix(t_12)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_11, __v); }
t_12 = (t_12).wrapping_add(1u64);
}
return t_11;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_6, a0, cp_7, cp_8);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_4: Tstd_Map_86853304 = Tstd_Map_86853304::__nm_zero();
t_4 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(cp_2, cp_3, a0, t_4);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> { k_strata_kernel_settings_resolve_for_with_10a75151_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_0(mut cp_32: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = cp_32; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_with_10a75151_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_1(mut cp_30: Tstrata_types_TenantState, mut cp_31: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_30; let __c1 = cp_31; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_with_10a75151_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_2(mut cp_4: Tstrata_types_TenantState, mut cp_6: Tstrata_types_PrincipalId, mut cp_18: Tstrata_types_SettingId, mut a0: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_3: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_b4c7e4e8 = Tstd_Map_b4c7e4e8::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8> = (Arc::new(|_p0: Tstrata_types_TeamDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>);
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_TeamDef>> = Arc::new(Vec::new());
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_19: Tstrata_types_ErrorKind = Tstrata_types_ErrorKind::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Check = Tstrata_types_Check::__nm_zero();
let mut t_27: Arc<Vec<Tstrata_types_Check>> = Arc::new(Vec::new());
let mut t_28: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_29: Tstrata_types_Result_f4719800 = Tstrata_types_Result_f4719800::__nm_zero();
t_3 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_5 = cp_4.f_6.clone();
t_7 = k_std_map_has_364f4ccb_u(t_3, t_5, cp_6.clone());
t_12 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_13 = cp_4.f_5.clone();
t_14 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(t_13);
t_15 = k_std_array_any_501939f6_u(t_12, t_14);
t_16 = ((t_7) | (t_15));
if (t_16) != 0 {
t_17 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_6)) };
r_29 = k_strata_kernel_settings_resolve_with_e4981bfc_u(cp_4, t_17, cp_18, a0);
} else {
t_19 = Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) };
t_20 = cp_6.f_0.clone();
t_21 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_20));
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_19, t_21);
t_23 = Arc::new(Vec::<Tstrata_types_Check>::new());
t_24 = cp_6.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("the tenant has no principal ")), &*(t_24));
t_26 = k_strata_kernel_intent_Check_fail_a37ca752_u(Arc::<str>::from("setting:recipient_is_a_person"), t_25);
t_27 = { let mut __t = t_23; let __v = t_26; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_28 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_22, t_27);
r_29 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_28)) };
}
return r_29;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_8(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_10: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
t_9 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
return k_std_set_has_f7dc0dff_u(t_9, t_10, cp_11);
}

pub fn k_strata_kernel_settings_views_for_044f5176(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> { k_strata_kernel_settings_views_for_044f5176_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_0(mut cp_77: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> {
return { let __c0 = cp_77; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_kernel_settings_SettingView>> { k_strata_kernel_settings_views_for_044f5176_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_71: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstrata_types_SettingDef>> = Arc::new(Vec::new());
let mut t_72: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView> = (Arc::new(|_p0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>);
let mut t_73: Arc<Vec<Tstrata_kernel_settings_SettingView>> = Arc::new(Vec::new());
let mut t_74: u64 = 0u64;
let mut t_75: u64 = 0u64;
t_3 = cp_2.f_5.clone();
t_4 = k_strata_kernel_settings_all_definitions_5b01acd2(t_3);
t_72 = { let __c0 = cp_2; let __c1 = cp_71; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_l_5(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_73 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_74 = 0u64;
t_75 = (t_4.len() as u64);
'l_L_76: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_74) >= (t_75)) as u8)) != 0 {
break 'l_L_76;
} else {
}
{ let __v = (&*(t_72.clone()))(t_4[__nm_ix(t_74)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_73, __v); }
t_74 = (t_74).wrapping_add(1u64);
}
return t_73;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_11(mut cp_12: Tstrata_types_Principal, mut cp_17: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut v_13: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_14: u8 = 0u8;
let mut t_15: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_16: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_19: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut v_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_23: u8 = 0u8;
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_27: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_28: u8 = 0u8;
let mut r_29: u8 = 0u8;
let mut v_30: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_31: u8 = 0u8;
let mut t_32: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Grant = Tstrata_types_Grant::__nm_zero();
let mut t_35: Tstd_Set_1aa56dfa = Tstd_Set_1aa56dfa::__nm_zero();
let mut r_36: u8 = 0u8;
let mut r_37: u8 = 0u8;
let mut v_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_39: u8 = 0u8;
let mut r_40: u8 = 0u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C0 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_14 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_13 = __f0.clone();
r_14 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
t_15 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_15;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_16 = __f0.clone();
t_18 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_16)) };
t_19 = k_std_set_singleton_448112f6(t_18);
r_20 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_19);
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
} else {
r_21 = 0u8;
}
r_40 = r_21;
}
__nm_Tstrata_types_SettingLevel::C1 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_23 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_22 = __f0.clone();
r_23 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_23) != 0 {
t_24 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_25 = __f0.clone();
t_26 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_25)) };
t_27 = k_std_set_singleton_448112f6(t_26);
r_28 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_27);
}
_ => {
__nm_trap();
}
}
}
r_29 = r_28;
} else {
r_29 = 0u8;
}
r_40 = r_29;
}
__nm_Tstrata_types_SettingLevel::C2 => {
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_31 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_30 = __f0.clone();
r_31 = 1u8;
}
_ => {
__nm_trap();
}
}
}
if (r_31) != 0 {
t_32 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_33 = __f0.clone();
t_34 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_33)) };
t_35 = k_std_set_singleton_448112f6(t_34);
r_36 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_17, cp_12, t_35);
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
} else {
r_37 = 0u8;
}
r_40 = r_37;
}
__nm_Tstrata_types_SettingLevel::C3 => {
{ let __nm_s = cp_12;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_39 = 0u8;
}
__nm_Tstrata_types_Principal::C1 => {
r_39 = 0u8;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_38 = __f0.clone();
r_39 = 1u8;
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
return r_40;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_5(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut cp_8: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_9: Tstrata_types_SettingResolution = Tstrata_types_SettingResolution::__nm_zero();
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8> = (Arc::new(|_p0: Tstrata_types_SettingLevel| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>);
let mut t_42: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_43: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_44: Arc<Vec<Tstrata_types_SettingLevel>> = Arc::new(Vec::new());
let mut t_45: Tstd_Set_be3942e6 = Tstd_Set_be3942e6::__nm_zero();
let mut t_46: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_47: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_50: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_51: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_52: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut r_55: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_56: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_57: u64 = 0u64;
let mut v_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Tstd_Option_f1560149 = Tstd_Option_f1560149::__nm_zero();
let mut v_60: Tstrata_types_SettingValues = Tstrata_types_SettingValues::__nm_zero();
let mut t_61: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_62: Tstd_Map_dc9deafb = Tstd_Map_dc9deafb::__nm_zero();
let mut t_63: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut t_64: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut r_67: Tstd_Option_deb35bda = Tstd_Option_deb35bda::__nm_zero();
let mut v_68: Tstrata_types_SettingOverride = Tstrata_types_SettingOverride::__nm_zero();
let mut r_69: u64 = 0u64;
let mut r_70: u64 = 0u64;
t_9 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_6.clone(), a0.clone(), cp_7.clone(), cp_8);
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_41 = { let __c0 = cp_7.clone(); let __c1 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_l_11(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_42 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_43 = k_std_set_elements_f70c683a(t_42);
t_44 = k_std_array_filter_6476f870_u(t_41, t_43);
t_45 = k_std_set_of_array_98c26e36_u(t_10, t_44);
t_46 = cp_6.f_8.clone();
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_55 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_47 = __f0.clone();
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = v_47.f_0.clone();
t_50 = a0.f_0.clone();
t_51 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) };
t_52 = cp_6.f_0.clone();
t_53 = t_52.f_0.clone();
t_54 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_50, t_51, t_53);
r_55 = k_std_map_get_13336c4e_u(t_48, t_49, t_54);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_57 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_56 = __f0.clone();
r_57 = v_56.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_7;
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C0 => {
r_70 = 0u64;
}
__nm_Tstrata_types_Principal::C1 => {
r_70 = 0u64;
}
__nm_Tstrata_types_Principal::C2(__f0) => {
v_58 = __f0.clone();
t_59 = cp_6.f_8.clone();
{ let __nm_s = t_59;
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_67 = Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) };
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
v_60 = __f0.clone();
t_61 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_62 = v_60.f_0.clone();
t_63 = a0.f_0.clone();
t_64 = Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) };
t_65 = v_58.f_0.clone();
t_66 = k_strata_kernel_settings_override_key_33b5d0f9_u(t_63, t_64, t_65);
r_67 = k_std_map_get_13336c4e_u(t_61, t_62, t_66);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_67;
match &*__nm_s.v {
__nm_Tstd_Option_deb35bda::C0 => {
r_69 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
v_68 = __f0.clone();
r_69 = v_68.f_4.clone();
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
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_9, f_2: t_45, f_3: r_57, f_4: r_70 };
}

pub fn k_strata_kernel_summary_answer_94a35133(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> { k_strata_kernel_summary_answer_94a35133_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_0(mut cp_51: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> {
return { let __c0 = cp_51; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstd_Option_a43afa2c { k_strata_kernel_summary_answer_94a35133_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_1(mut cp_2: Tstrata_types_State, mut cp_7: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_4: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_8: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_12: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_13: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_14: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_15: u8 = 0u8;
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_18: u8 = 0u8;
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut r_20: u8 = 0u8;
let mut t_21: u8 = 0u8;
let mut x_22: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_23: Tstrata_types_Coverage = Tstrata_types_Coverage::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut t_27: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut t_28: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_29: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_30: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_31: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut v_32: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Tstrata_types_StateRevision = Tstrata_types_StateRevision::__nm_zero();
let mut t_42: Tstrata_types_Result_3a3c1d24 = Tstrata_types_Result_3a3c1d24::__nm_zero();
let mut r_43: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_44: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_45: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_46: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_47: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_48: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_49: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
let mut r_50: Tstd_Option_a43afa2c = Tstd_Option_a43afa2c::__nm_zero();
t_3 = cp_2.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_50 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_4 = __f0.clone();
x_5 = v_4.f_5.clone();
x_6 = a0.f_1.clone();
x_8 = k_strata_kernel_summary_served_key_98acb0bd_u(x_5.clone(), cp_7);
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_49 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = k_strata_kernel_summary_declared_36903441(x_5.clone());
t_12 = k_std_map_get_fde456ee_u(t_10, t_11, v_9.clone());
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_48 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_13 = __f0.clone();
x_14 = v_13.f_2.clone();
t_15 = k_strata_kernel_summary_in_audience_17598c2d_u(v_4.clone(), x_14, x_6);
t_16 = ((t_15) ^ (1u8));
t_17 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_5.clone(), v_13.clone());
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_18 = __f0.clone();
r_20 = 0u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_19 = __f0.clone();
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_21 = ((t_16) | (r_20));
if (t_21) != 0 {
r_47 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
} else {
x_22 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_9.clone())) };
t_23 = cp_2.f_2.clone();
t_24 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(t_23, x_22.clone());
t_25 = ((t_24) ^ (1u8));
if (t_25) != 0 {
t_26 = k_strata_kernel_rules_insufficient_f1fa08ec(x_22);
t_27 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_26)) };
r_46 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_27)) };
} else {
t_28 = v_4.f_10.clone();
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_45 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_29 = __f0.clone();
t_30 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_31 = k_std_map_get_38819e79_u(t_30, v_29, v_9);
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_44 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_1.clone();
t_34 = ((t_33) ^ (1u8));
t_35 = x_5.f_0.clone();
t_36 = t_35.f_0.clone();
t_37 = v_32.f_0.clone();
t_38 = t_37.f_0.clone();
t_39 = (((t_36) < (t_38)) as u8);
t_40 = ((t_34) | (t_39));
if (t_40) != 0 {
r_43 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) };
} else {
t_41 = v_4.f_2.clone();
t_42 = k_strata_kernel_summary_result_of_5ae99368_u(x_5, v_13, v_32, t_41);
r_43 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_42)) };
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
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
r_47 = r_46;
}
r_48 = r_47;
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
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

pub fn k_strata_kernel_summary_differences_fdc31a59(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Arc<Vec<Arc<str>>> { k_strata_kernel_summary_differences_fdc31a59_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> Arc<Vec<Arc<str>>> {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_8: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = cp_1.f_2.clone();
t_4 = k_std_map_keys_5340edd8(t_3);
t_5 = a0.f_2.clone();
t_6 = k_std_map_keys_5340edd8(t_5);
t_7 = k_std_array_concat_2da9cacc_u(t_4, t_6);
t_8 = k_std_set_of_array_7ceb5b19_u(t_2, t_7);
x_9 = k_std_set_elements_d9bfcab4(t_8);
t_19 = { let __c0 = cp_1.f_2.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_kernel_summary_differences_fdc31a59_l_10(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
return k_std_array_filter_f106dbf4_u(t_19, x_9);
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_10(mut cp_13: Tstd_Map_37b1562c, mut cp_16: Tstd_Map_37b1562c, mut a0: Arc<str>) -> u8 {
let mut t_11: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
let mut t_18: u8 = 0u8;
t_11 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = k_std_map_get_4d6dc625_u(t_12, cp_13, a0.clone());
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = k_std_map_get_4d6dc625_u(t_15, cp_16, a0);
t_18 = k_std_Option_eq_21f47bbb_u(t_11, t_14, t_17);
return ((t_18) ^ (1u8));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> { k_strata_kernel_summary_in_audience_17598c2d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_0(mut cp_15: Tstrata_types_TenantState, mut a0: Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = cp_15; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_5: Tstrata_types_SummaryDecl, mut a0: Tstrata_types_Principal) -> u8 {
let mut x_3: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut x_4: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_7: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> u8> = (Arc::new(|_p0: Tstrata_types_RoleId| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>);
let mut t_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_RoleId>> = Arc::new(Vec::new());
let mut t_14: u8 = 0u8;
x_3 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_2, a0);
x_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_7 = k_std_set_has_4580e789_u(t_6, x_3.clone(), x_4);
t_11 = { let __c0 = x_3; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_12 = cp_5.f_0.clone();
t_13 = k_std_set_elements_7ed4fff1(t_12);
t_14 = k_std_array_any_223d1bcd_u(t_11, t_13);
return ((t_7) | (t_14));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_8(mut cp_10: Tstd_Set_a4e5261e, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
t_9 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
return k_std_set_has_4580e789_u(t_9, cp_10, a0);
}

pub fn k_strata_kernel_summary_may_see_f194e755(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> { k_strata_kernel_summary_may_see_f194e755_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_0(mut cp_24: Tstrata_types_TenantState, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_types_Result_6525f067 { k_strata_kernel_summary_may_see_f194e755_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_1(mut cp_3: Tstrata_types_TenantState, mut cp_6: Arc<str>, mut a0: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_5: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_7: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_10: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_16: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_17: u8 = 0u8;
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_22: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut r_23: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = cp_3.f_5.clone();
t_5 = k_strata_kernel_summary_declared_36903441(t_4);
t_7 = k_std_map_get_fde456ee_u(t_2, t_5, cp_6.clone());
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
t_8 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not a maintained summary")));
r_23 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_8)) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_9 = __f0.clone();
x_10 = v_9.f_2.clone();
t_11 = k_strata_kernel_summary_in_audience_17598c2d_u(cp_3.clone(), x_10, a0);
t_12 = ((t_11) ^ (1u8));
if (t_12) != 0 {
t_13 = __nm_cat(&*(Arc::<str>::from("only the audience of ")), &*(cp_6));
t_14 = __nm_cat(&*(t_13), &*(Arc::<str>::from(" sees its state")));
r_22 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_14)) };
} else {
t_15 = cp_3.f_5.clone();
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u(t_15, v_9);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_17 = __f0.clone();
r_21 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_18 = __f0.clone();
t_19 = __nm_cat(&*(cp_6), &*(Arc::<str>::from(" is not served: ")));
t_20 = __nm_cat(&*(t_19), &*(v_18));
r_21 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_22 = r_21;
}
r_23 = r_22;
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1(mut a0: Tstd_Option_bf1896d2) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Option_bf1896d2 { k_strata_kernel_summary_merge_group_93fb00f1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2>) };
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1_l_0(mut cp_1: Tstd_Option_bf1896d2, mut a0: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
let mut t_2: Big = Big::default();
let mut t_3: i128 = 0i128;
let mut t_4: Big = Big::default();
let mut t_5: i128 = 0i128;
let mut t_6: Big = Big::default();
let mut t_7: i128 = 0i128;
let mut t_8: Tstd_Map_787012b6 = Tstd_Map_787012b6::__nm_zero();
let mut v_9: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_10: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_11: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_12: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut x_13: Tstrata_kernel_summary_Acc = Tstrata_kernel_summary_Acc::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut t_16: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_17: Tstrata_types_SummaryGroup = Tstrata_types_SummaryGroup::__nm_zero();
let mut r_18: Tstd_Option_bf1896d2 = Tstd_Option_bf1896d2::__nm_zero();
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstd_Option_bf1896d2::C0 => {
t_2 = Big::S(0i64);
if (((__nm_blt(t_2.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_2.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_3 = ((__nm_btos(t_2)) as i128);
t_4 = Big::S(0i64);
if (((__nm_blt(t_4.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_5 = ((__nm_btos(t_4)) as i128);
t_6 = Big::S(0i64);
if (((__nm_blt(t_6.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*(Arc::<str>::from("i128 out of range")));
} else {
}
t_7 = ((__nm_btos(t_6)) as i128);
t_8 = k_std_map_empty_7a2b7f79();
r_10 = Tstrata_kernel_summary_Acc { f_0: t_3, f_1: t_5, f_2: t_7, f_3: t_8 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
v_9 = __f0.clone();
r_10 = k_strata_kernel_summary_Acc_of_e3839de6(v_9);
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = k_strata_kernel_summary_Acc_of_e3839de6(a0.clone());
x_13 = k_strata_kernel_summary_Acc_add_8375f4ba_u(x_11, t_12);
t_14 = k_strata_kernel_summary_Acc_is_zero_08d3e92c(x_13.clone());
t_15 = ((t_14) ^ (1u8));
if (t_15) != 0 {
t_16 = a0.f_0.clone();
t_17 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_13, t_16);
r_18 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C1(t_17)) };
} else {
r_18 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C0) };
}
return r_18;
}

pub fn k_strata_kernel_summary_plan_bceb590f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<str>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<str>>>> { k_strata_kernel_summary_plan_bceb590f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<str>>>>>) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_0(mut cp_122: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<str>>>> {
return { let __c0 = cp_122; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Arc<str>>> { k_strata_kernel_summary_plan_bceb590f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<str>>>>) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_1(mut cp_2: Tstrata_types_State, mut cp_7: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Arc<Vec<Arc<str>>> {
let mut t_3: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_5: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_6: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_8: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_9: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut x_10: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut x_11: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_14: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut x_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_24: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut t_25: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_26: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_29: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut x_30: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_31: Tstd_Option_ac97cff9 = Tstd_Option_ac97cff9::__nm_zero();
let mut v_32: Tstd_Map_e0bd5aa4 = Tstd_Map_e0bd5aa4::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_34: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut x_35: Tstd_Option_987ee14d = Tstd_Option_987ee14d::__nm_zero();
let mut t_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_41: u8 = 0u8;
let mut v_42: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_43: u8 = 0u8;
let mut t_44: u8 = 0u8;
let mut r_45: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_46: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_47: Arc<str> = Arc::<str>::from("");
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut r_49: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_53: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_54: Tstrata_types_SummaryState = Tstrata_types_SummaryState::__nm_zero();
let mut t_55: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_59: u64 = 0u64;
let mut t_60: Big = Big::default();
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_70: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_71: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_72: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_73: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut v_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_76: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_77: Arc<str> = Arc::<str>::from("");
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_81: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut r_82: Tstd_Tuple2_cb990376 = Tstd_Tuple2_cb990376::__nm_zero();
let mut t_83: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut t_84: Tstd_Option_661ee55f = Tstd_Option_661ee55f::__nm_zero();
let mut x_85: Tstrata_kernel_query_plan_FilterAccess = Tstrata_kernel_query_plan_FilterAccess::__nm_zero();
let mut t_86: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_87: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Arc<str> = Arc::<str>::from("");
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: u32 = 0u32;
let mut t_92: u32 = 0u32;
let mut t_93: Big = Big::default();
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Arc<str> = Arc::<str>::from("");
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: u32 = 0u32;
let mut t_102: Big = Big::default();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut x_106: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_107: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut v_108: Arc<Vec<Tstrata_types_Value>> = Arc::new(Vec::new());
let mut t_109: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Arc<str> = Arc::<str>::from("");
let mut t_113: Big = Big::default();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut r_117: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_118: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_119: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_120: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_121: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
t_3 = cp_2.f_1.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
t_4 = Arc::new(Vec::<Arc<str>>::new());
r_121 = { let mut __t = t_4; let __v = Arc::<str>::from("no such tenant"); __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_5 = __f0.clone();
x_6 = v_5.f_5.clone();
x_8 = cp_7.f_0.clone();
x_9 = cp_7.f_1.clone();
x_10 = cp_7.f_2.clone();
x_11 = a0.f_1.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_13 = x_6.f_8.clone();
t_14 = k_std_map_get_44a7418e_u(t_12, t_13, x_8.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
t_15 = Arc::new(Vec::<Arc<str>>::new());
t_16 = x_8.f_0.clone();
t_17 = __nm_cat(&*(Arc::<str>::from("no query ")), &*(t_16));
r_120 = { let mut __t = t_15; let __v = t_17; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_18 = __f0.clone();
t_19 = x_8.f_0.clone();
t_20 = x_9.f_0.clone();
x_21 = k_strata_kernel_summary_key_fbce29db_u(t_19, t_20);
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = k_strata_kernel_summary_declared_36903441(x_6.clone());
t_24 = k_std_map_get_fde456ee_u(t_22, t_23, x_21.clone());
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
t_25 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
t_26 = Arc::new(Vec::<Arc<str>>::new());
t_27 = __nm_cat(&*(x_21), &*(Arc::<str>::from(" is not a maintained summary")));
t_28 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_82 = Tstd_Tuple2_cb990376 { f_0: t_25, f_1: t_28 };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_29 = __f0.clone();
x_30 = v_29.f_2.clone();
t_31 = v_5.f_10.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_34 = Tstd_Option_987ee14d { v: Arc::new(__nm_Tstd_Option_987ee14d::C0) };
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_34 = k_std_map_get_38819e79_u(t_33, v_32, x_21.clone());
}
_ => {
__nm_trap();
}
}
}
x_35 = r_34;
t_36 = k_strata_kernel_summary_served_key_98acb0bd_u(x_6.clone(), cp_7);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the request has parameters or a filter"))) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0.clone();
t_38 = k_strata_kernel_summary_in_audience_17598c2d_u(v_5, x_30, x_11.clone());
t_39 = ((t_38) ^ (1u8));
if (t_39) != 0 {
r_50 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the reader holds no role of its audience"))) };
} else {
t_40 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_6.clone(), v_29);
{ let __nm_s = t_40;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_41 = __f0.clone();
{ let __nm_s = x_35.clone();
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_46 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("the store holds no state for it"))) };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_42 = __f0.clone();
t_43 = v_42.f_1.clone();
t_44 = ((t_43) ^ (1u8));
if (t_44) != 0 {
r_45 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(Arc::<str>::from("it has no ready commit"))) };
} else {
r_45 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
r_49 = r_46;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_47 = __f0.clone();
t_48 = __nm_cat(&*(Arc::<str>::from("its audience is not eligible: ")), &*(v_47));
r_49 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_48)) };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_51;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
{ let __nm_s = x_35;
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
t_52 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
t_53 = Arc::new(Vec::<Arc<str>>::new());
r_73 = Tstd_Tuple2_cb990376 { f_0: t_52, f_1: t_53 };
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
v_54 = __f0.clone();
t_55 = Arc::new(Vec::<Arc<str>>::new());
t_56 = __nm_cat(&*(Arc::<str>::from("read summary ")), &*(x_21));
t_57 = __nm_cat(&*(t_56), &*(Arc::<str>::from(": ready, built at schema version ")));
t_58 = v_54.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = __nm_bofu(((t_59) as u128));
t_61 = __nm_bdec(t_60);
t_62 = __nm_cat(&*(t_57), &*(t_61));
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(", ")));
t_64 = v_54.f_2.clone();
t_65 = k_std_map_size_cea9dac4(t_64);
t_66 = __nm_bdec(t_65);
t_67 = __nm_cat(&*(t_63), &*(t_66));
t_68 = __nm_cat(&*(t_67), &*(Arc::<str>::from(" groups")));
t_69 = { let mut __t = t_55; let __v = t_68; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_70 = { let mut __t = t_69; let __v = Arc::<str>::from("records read: 0"); __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_71 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_70)) };
t_72 = Arc::new(Vec::<Arc<str>>::new());
r_73 = Tstd_Tuple2_cb990376 { f_0: t_71, f_1: t_72 };
}
_ => {
__nm_trap();
}
}
}
r_81 = r_73;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_74 = __f0.clone();
t_75 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
t_76 = Arc::new(Vec::<Arc<str>>::new());
t_77 = __nm_cat(&*(Arc::<str>::from("summary ")), &*(x_21));
t_78 = __nm_cat(&*(t_77), &*(Arc::<str>::from(" not used: ")));
t_79 = __nm_cat(&*(t_78), &*(v_74));
t_80 = { let mut __t = t_76; let __v = t_79; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_81 = Tstd_Tuple2_cb990376 { f_0: t_75, f_1: t_80 };
}
_ => {
__nm_trap();
}
}
}
r_82 = r_81;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_82.f_0.clone();
{ let __nm_s = t_83;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
t_84 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_11)) };
x_85 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_6, v_18.clone(), x_10, t_84);
t_86 = r_82.f_1.clone();
t_87 = v_18.f_1.clone();
t_88 = t_87.f_0.clone();
t_89 = __nm_cat(&*(Arc::<str>::from("scan ")), &*(t_88));
t_90 = __nm_cat(&*(t_89), &*(Arc::<str>::from(" in id order: one window of ")));
t_91 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_92 = (t_91).wrapping_add(1u32);
if ((((t_92) < (t_91)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.plan", &*(Arc::<str>::from("u32 overflow")));
} else {
}
t_93 = __nm_bofu(((t_92) as u128));
t_94 = __nm_bdec(t_93);
t_95 = __nm_cat(&*(t_90), &*(t_94));
t_96 = __nm_cat(&*(t_95), &*(Arc::<str>::from(" records")));
t_97 = { let mut __t = t_86; let __v = t_96; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_98 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_99 = __nm_cat(&*(Arc::<str>::from("refused with ")), &*(t_98));
t_100 = __nm_cat(&*(t_99), &*(Arc::<str>::from(" when the type holds more than ")));
t_101 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_102 = __nm_bofu(((t_101) as u128));
t_103 = __nm_bdec(t_102);
t_104 = __nm_cat(&*(t_100), &*(t_103));
t_105 = __nm_cat(&*(t_104), &*(Arc::<str>::from(" records")));
x_106 = { let mut __t = t_97; let __v = t_105; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
{ let __nm_s = x_85;
match &*__nm_s.v {
__nm_Tstrata_kernel_query_plan_FilterAccess::C0 => {
r_117 = x_106;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C1 => {
r_117 = x_106;
}
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
v_107 = __f0.clone();
v_108 = __f1.clone();
t_109 = r_82.f_1.clone();
t_110 = v_107.f_0.clone();
t_111 = __nm_cat(&*(Arc::<str>::from("read the records the index of ")), &*(t_110));
t_112 = __nm_cat(&*(t_111), &*(Arc::<str>::from(" holds for ")));
t_113 = __nm_bofu((((v_108.len() as u64)) as u128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(&*(t_112), &*(t_114));
t_116 = __nm_cat(&*(t_115), &*(Arc::<str>::from(" value(s)")));
r_117 = { let mut __t = t_109; let __v = t_116; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_119 = r_117;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_118 = __f0.clone();
r_119 = v_118;
}
_ => {
__nm_trap();
}
}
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
return r_121;
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> u8 { k_strata_kernel_summary_same_groups_7db59c8d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> u8>) };
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>);
let mut t_3: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>> = (Arc::new(|_p0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>);
let mut t_4: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
let mut t_5: Tstd_Map_37b1562c = Tstd_Map_37b1562c::__nm_zero();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> u8>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_4 = cp_1.f_2.clone();
t_5 = a0.f_2.clone();
return k_std_Map_eq_9fcea270_u(t_2, t_3, t_4, t_5);
}

pub fn k_strata_kernel_summary_schema_change_need_46481072(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_summary_schema_change_need_46481072_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_0(mut cp_36: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = a0; let __c1 = cp_36; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_summary_schema_change_need_46481072_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_15: Tstrata_types_TenantSchema, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_3: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_adeac801>> = Arc::new(Vec::new());
let mut t_5: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_6: Tstd_Tuple2_adeac801 = Tstd_Tuple2_adeac801::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_13: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_e838bb02 = Tstd_Map_e838bb02::__nm_zero();
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstd_Option_0802e22f = Tstd_Option_0802e22f::__nm_zero();
let mut v_19: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: u8 = 0u8;
let mut t_24: Tstrata_types_Result_6525f067 = Tstrata_types_Result_6525f067::__nm_zero();
let mut v_25: u8 = 0u8;
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut r_27: u8 = 0u8;
let mut r_28: u8 = 0u8;
let mut x_29: u8 = 0u8;
let mut t_30: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_31: Tstrata_kernel_summary_Declared = Tstrata_kernel_summary_Declared::__nm_zero();
let mut t_32: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_33: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_34: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_35: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
t_3 = k_strata_kernel_summary_declared_36903441(cp_2.clone());
t_4 = k_std_map_entries_0733fae9(t_3);
t_5 = a0;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.schema_change_needs");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = t_6.f_0.clone();
t_12 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(t_11)) };
x_13 = k_std_set_insert_cc1161f9_u(t_10, t_5, t_12);
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_summary_declared_36903441(cp_15.clone());
t_17 = t_6.f_0.clone();
t_18 = k_std_map_get_fde456ee_u(t_14, t_16, t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_0802e22f::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
v_19 = __f0.clone();
t_20 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(cp_15.clone(), v_19.clone());
t_21 = t_6.f_1.clone();
t_22 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(cp_2.clone(), t_21);
t_23 = __nm_seq(&*(t_20), &*(t_22));
t_24 = k_strata_kernel_summary_eligibility_aee1c6dd_u(cp_15.clone(), v_19);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
v_25 = __f0.clone();
r_27 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
v_26 = __f0.clone();
r_27 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_28 = ((t_23) & (r_27));
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
if (x_29) != 0 {
r_35 = x_13;
} else {
t_30 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_31 = t_6.f_1.clone();
t_32 = t_31.f_0.clone();
t_33 = t_32.f_1.clone();
t_34 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_33)) };
r_35 = k_std_set_insert_cc1161f9_u(t_30, x_13, t_34);
}
t_5 = r_35;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_summary_served_key_98acb0bd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_served_key_98acb0bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_4: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut x_5: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_6: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_7: Tstd_Option_b7a94a80 = Tstd_Option_b7a94a80::__nm_zero();
let mut v_8: Arc<Vec<Tstrata_types_AggregateDef>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_10: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut t_11: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_12: u64 = 0u64;
let mut t_13: u64 = 0u64;
let mut t_15: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_16: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_17: u8 = 0u8;
let mut r_18: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_19: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_20: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut x_21: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_22: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut t_23: Tstd_Option_2ff8609c = Tstd_Option_2ff8609c::__nm_zero();
let mut v_24: Tstrata_types_SummaryDecl = Tstrata_types_SummaryDecl::__nm_zero();
let mut t_25: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_26: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_27: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_40: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_41: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_42: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_43: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = cp_1.f_8.clone();
t_4 = a0.f_0.clone();
x_5 = k_std_map_get_44a7418e_u(t_2, t_3, t_4);
{ let __nm_s = x_5;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_43 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_6.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_b7a94a80::C0 => {
r_42 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
v_8 = __f0.clone();
t_9 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
t_10 = t_9;
t_12 = 0u64;
t_13 = (v_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.summary.served_key");
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = v_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
t_15 = t_11.f_0.clone();
t_16 = a0.f_1.clone();
t_17 = k_strata_types_AggregateId_eq_ff20ac64_u(t_15, t_16);
if (t_17) != 0 {
r_18 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_11)) };
} else {
r_18 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) };
}
r_20 = r_18;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_19 = __f0.clone();
r_20 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_20;
t_12 = (t_12).wrapping_add(1u64);
}
x_21 = t_10;
{ let __nm_s = x_21;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_9.clone();
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_2ff8609c::C0 => {
r_40 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
v_24 = __f0.clone();
t_25 = a0.f_0.clone();
t_26 = a0.f_1.clone();
t_27 = a0.f_2.clone();
t_28 = k_std_map_size_233cef1c(t_27);
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
t_31 = a0.f_3.clone();
t_32 = k_std_map_size_eae46d86(t_31);
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
t_35 = ((t_30) & (t_34));
if (t_35) != 0 {
t_36 = t_25.f_0.clone();
t_37 = t_26.f_0.clone();
t_38 = k_strata_kernel_summary_key_fbce29db_u(t_36, t_37);
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_38)) };
} else {
r_39 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_40 = r_39;
}
_ => {
__nm_trap();
}
}
}
r_41 = r_40;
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
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

pub fn k_strata_kernel_transition_needs_dd0853ce(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_needs_dd0853ce_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0(mut cp_1: Tstd_Option_7beab53f, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut v_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_3: Arc<str> = Arc::<str>::from("");
let mut v_4: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_5: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_6: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_7: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut t_8: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_9: Tstrata_types_SchemaChange = Tstrata_types_SchemaChange::__nm_zero();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Tstd_Tuple2_19b4253f = Tstd_Tuple2_19b4253f::__nm_zero();
let mut x_14: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_15: Tstd_Set_ea0251ef = Tstd_Set_ea0251ef::__nm_zero();
let mut x_16: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut x_17: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_18: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_19: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_20: u64 = 0u64;
let mut t_21: u64 = 0u64;
let mut t_23: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_26: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_27: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_28: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_29: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_30: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_32: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_33: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_34: u64 = 0u64;
let mut t_35: u64 = 0u64;
let mut t_37: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_38: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_39: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_40: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_41: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_42: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_43: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut t_46: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut v_47: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_48: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_49: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_50: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_51: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_52: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_57: Tstd_Option_7c596d00 = Tstd_Option_7c596d00::__nm_zero();
let mut v_58: Tstd_Tuple3_80823475 = Tstd_Tuple3_80823475::__nm_zero();
let mut t_59: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_60: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut r_61: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_62: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_64: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_65: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_66: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_67: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_68: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_69: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_70: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_71: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_72: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_73: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_74: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_75: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_76: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_77: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_78: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_79: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_80: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_81: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_82: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_83: Arc<str> = Arc::<str>::from("");
let mut v_84: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_85: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_86: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_87: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_88: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_89: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_90: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_91: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_92: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_93: Arc<str> = Arc::<str>::from("");
let mut v_94: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_95: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_96: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_97: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_98: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_99: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_100: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_101: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_102: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_103: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_104: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_105: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_106: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_107: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_108: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_109: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_110: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_111: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut x_112: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_113: Arc<Vec<Tstrata_kernel_computed_Dependent>> = Arc::new(Vec::new());
let mut t_114: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_115: Tstrata_kernel_computed_Dependent = Tstrata_kernel_computed_Dependent::__nm_zero();
let mut t_116: u64 = 0u64;
let mut t_117: u64 = 0u64;
let mut t_119: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_120: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_121: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_122: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_123: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_124: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_125: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_126: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_127: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_128: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_129: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut x_130: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_131: Arc<Vec<Tstd_Tuple3_1c1ab26c>> = Arc::new(Vec::new());
let mut t_132: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_133: Tstd_Tuple3_1c1ab26c = Tstd_Tuple3_1c1ab26c::__nm_zero();
let mut t_134: u64 = 0u64;
let mut t_135: u64 = 0u64;
let mut t_137: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_138: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_139: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_140: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut t_141: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_142: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_143: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_144: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_145: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_146: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_147: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_148: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut t_149: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_150: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_151: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_152: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_153: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_154: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_155: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_156: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_157: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_158: u64 = 0u64;
let mut v_159: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_160: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_163: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut v_164: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut v_165: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_166: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_167: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_168: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_169: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_170: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_171: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_172: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_173: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut t_174: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_175: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_176: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_177: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_178: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_179: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_180: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_181: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_182: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_183: Big = Big::default();
let mut t_184: u32 = 0u32;
let mut t_185: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut v_186: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_187: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_188: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_189: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_190: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_191: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_192: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_193: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_194: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_195: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_196: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_197: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_198: u64 = 0u64;
let mut v_199: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_200: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_201: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut t_202: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_203: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_204: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>);
let mut t_205: Tstd_Option_7beab53f = Tstd_Option_7beab53f::__nm_zero();
let mut t_206: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut t_207: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_208: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut v_209: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_210: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_211: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_212: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_213: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstd_Option_7beab53f::C0 => {
r_213 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
v_2 = __f0.clone();
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_5 = __f0.clone();
v_6 = __f1.clone();
v_7 = __f2.clone();
t_8 = v_2.clone();
t_10 = 0u64;
t_11 = (v_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_5[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_transition_apply_change_fec3a354_u(t_8, t_9);
t_8 = t_13.f_1.clone();
t_10 = (t_10).wrapping_add(1u64);
}
x_14 = t_8;
t_15 = k_strata_kernel_transition_touched_objects_1e17e29f_u(v_2.clone(), v_5.clone());
x_16 = k_std_set_elements_f0e6db89(t_15);
x_17 = k_std_set_empty_e303dcfe();
t_18 = x_17;
t_20 = 0u64;
t_21 = (x_16.len() as u64);
'l_L_22: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = x_16[__nm_ix(t_20)].clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = v_2.f_1.clone();
t_27 = k_std_map_get_72d7be2b_u(t_25, t_26, t_19.clone());
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_43 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_28 = __f0.clone();
t_29 = v_28.f_2.clone();
t_30 = k_std_map_values_e3472a93(t_29);
t_31 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
t_37 = t_33.f_2.clone();
t_38 = k_strata_kernel_types_FieldType_ref_target_01044950(t_37);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_42 = t_32;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_39 = __f0.clone();
t_40 = v_39.f_0.clone();
t_41 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_40)) };
r_42 = { let mut __t = t_32; let __v = t_41; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_32 = r_42;
t_34 = (t_34).wrapping_add(1u64);
}
r_43 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_44 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_45 = x_14.f_1.clone();
t_46 = k_std_map_get_72d7be2b_u(t_44, t_45, t_19.clone());
{ let __nm_s = t_46;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_62 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_47 = __f0.clone();
t_48 = v_47.f_2.clone();
t_49 = k_std_map_values_e3472a93(t_48);
t_50 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
t_51 = t_50;
t_53 = 0u64;
t_54 = (t_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_49[__nm_ix(t_53)].clone();
t_56 = t_52.f_2.clone();
t_57 = k_strata_kernel_types_FieldType_ref_target_01044950(t_56);
{ let __nm_s = t_57;
match &*__nm_s.v {
__nm_Tstd_Option_7c596d00::C0 => {
r_61 = t_51;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
v_58 = __f0.clone();
t_59 = v_58.f_0.clone();
t_60 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_59)) };
r_61 = { let mut __t = t_51; let __v = t_60; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_51 = r_61;
t_53 = (t_53).wrapping_add(1u64);
}
r_62 = t_51;
}
_ => {
__nm_trap();
}
}
}
t_63 = k_std_array_concat_9cd32787_u(r_43, r_62);
t_64 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_19)) };
t_65 = { let mut __t = t_63; let __v = t_64; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
t_66 = k_std_set_of_array_e6506419_u(t_24, t_65);
t_18 = k_std_set_union_14dbc0a2_u(t_23, t_18, t_66);
t_20 = (t_20).wrapping_add(1u64);
}
x_67 = t_18;
t_68 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_69 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_70 = k_strata_kernel_ledger_schema_change_needs_d698a0c7(v_5.clone());
t_71 = k_std_set_of_array_e6506419_u(t_69, t_70);
x_72 = k_std_set_union_14dbc0a2_u(t_68, x_67, t_71);
x_73 = k_strata_kernel_summary_schema_change_need_46481072_u(v_2, x_14, x_72);
r_212 = k_strata_kernel_object_meta_removal_needs_b74e1e80_u(v_5, x_73);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_76 = __f0.clone();
v_77 = __f1.clone();
v_78 = __f2.clone();
v_79 = __f3.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_80 = __f0.clone();
v_81 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_82 = __f0.clone();
v_83 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_84 = __f0.clone();
v_85 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_86 = __f0.clone();
v_87 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_88 = __f0.clone();
v_89 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_90 = __f0.clone();
v_91 = __f1.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_92 = __f0.clone();
v_93 = __f1.clone();
v_94 = __f2.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_95 = __f0.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_96 = __f0.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_97 = __f0.clone();
v_98 = __f1.clone();
t_99 = k_std_set_empty_e303dcfe();
r_212 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2, t_99, v_97, v_98);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_100 = __f0.clone();
v_101 = __f1.clone();
v_102 = __f2.clone();
v_103 = __f3.clone();
t_104 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_105 = k_std_set_empty_e303dcfe();
t_106 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_100.clone(), v_101.clone())) };
x_107 = k_std_set_insert_cc1161f9_u(t_104, t_105, t_106);
t_108 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_109 = k_std_set_empty_e303dcfe();
t_110 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_100.clone(), v_101.clone())) };
t_111 = k_std_set_insert_cc1161f9_u(t_108, t_109, t_110);
x_112 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2.clone(), t_111, v_100.clone(), v_102);
t_113 = k_strata_kernel_computed_dependents_75365040_u(v_2, v_100);
t_114 = x_112;
t_116 = 0u64;
t_117 = (t_113.len() as u64);
'l_L_118: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_116) >= (t_117)) as u8)) != 0 {
break 'l_L_118;
} else {
}
t_115 = t_113[__nm_ix(t_116)].clone();
t_119 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_120 = t_115.f_0.clone();
t_121 = t_115.f_1.clone();
t_122 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_101.clone())) };
t_123 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_120, t_121, t_122)) };
t_114 = k_std_set_insert_cc1161f9_u(t_119, t_114, t_123);
t_116 = (t_116).wrapping_add(1u64);
}
r_212 = t_114;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_124 = __f0.clone();
v_125 = __f1.clone();
v_126 = __f2.clone();
t_127 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_128 = k_std_set_empty_e303dcfe();
t_129 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_124.clone(), v_125.clone())) };
x_130 = k_std_set_insert_cc1161f9_u(t_127, t_128, t_129);
t_131 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(v_2, v_124);
t_132 = x_130;
t_134 = 0u64;
t_135 = (t_131.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.transition.needs");
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = t_131[__nm_ix(t_134)].clone();
t_137 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_138 = t_133.f_0.clone();
t_139 = t_138.f_0.clone();
t_140 = t_133.f_1.clone();
t_141 = t_140.f_0.clone();
t_142 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_125.clone())) };
t_143 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_139, t_141, t_142)) };
t_132 = k_std_set_insert_cc1161f9_u(t_137, t_132, t_143);
t_134 = (t_134).wrapping_add(1u64);
}
r_212 = t_132;
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_144 = __f0.clone();
v_145 = __f1.clone();
v_146 = __f2.clone();
v_147 = __f3.clone();
v_148 = __f4.clone();
t_149 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_150 = k_std_set_empty_e303dcfe();
t_151 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_152 = k_strata_kernel_erasure_needs_89af55e5_u(v_2, a0);
t_153 = k_std_set_of_array_e6506419_u(t_151, t_152);
r_212 = k_std_set_union_14dbc0a2_u(t_149, t_150, t_153);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_154 = __f0.clone();
v_155 = __f1.clone();
v_156 = __f2.clone();
v_157 = __f3.clone();
v_158 = __f4.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_159 = __f0.clone();
v_160 = __f1.clone();
v_161 = __f2.clone();
t_162 = k_std_set_empty_e303dcfe();
r_212 = k_strata_kernel_operations_needs_ab004dea_u(v_2, v_159, v_160, t_162);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_163 = __f0.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_164 = __f0.clone();
r_212 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_165 = __f0.clone();
v_166 = __f1.clone();
t_167 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_168 = k_std_set_empty_e303dcfe();
t_169 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_170 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_165, v_166);
t_171 = k_std_set_of_array_e6506419_u(t_169, t_170);
r_212 = k_std_set_union_14dbc0a2_u(t_167, t_168, t_171);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_172 = __f0.clone();
v_173 = __f1.clone();
t_174 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_175 = k_std_set_empty_e303dcfe();
t_176 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_177 = k_strata_kernel_retention_needs_28aea3e9_u(v_2, a0);
t_178 = k_std_set_of_array_e6506419_u(t_176, t_177);
r_212 = k_std_set_union_14dbc0a2_u(t_174, t_175, t_178);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_179 = __f0.clone();
v_180 = __f1.clone();
t_181 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_182 = k_std_set_empty_e303dcfe();
t_183 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_183.clone())))) != 0 {
__nm_fail("strata.kernel.transition.needs", &*(Arc::<str>::from("u32 out of range")));
} else {
}
t_184 = ((__nm_btos(t_183)) as u32);
t_185 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(v_179, v_180, t_184)) };
r_212 = k_std_set_insert_cc1161f9_u(t_181, t_182, t_185);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_186 = __f0.clone();
v_187 = __f1.clone();
v_188 = __f2.clone();
t_189 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_190 = k_std_set_empty_e303dcfe();
t_191 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_192 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_2)) };
t_193 = k_strata_kernel_holds_intent_of_c57e0e9d(v_186);
t_194 = k_strata_kernel_transition_needs_dd0853ce_u(t_192, t_193);
t_195 = k_std_set_of_array_e6506419_u(t_191, t_194);
r_212 = k_std_set_union_14dbc0a2_u(t_189, t_190, t_195);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_196 = __f0.clone();
v_197 = __f1.clone();
v_198 = __f2.clone();
v_199 = __f3.clone();
t_200 = k_strata_kernel_holds_needs_of_f44f386c_u(v_2.clone(), v_196);
{ let __nm_s = t_200;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_208 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_201 = __f0.clone();
t_202 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_203 = k_std_set_empty_e303dcfe();
t_204 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_205 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_2)) };
t_206 = k_strata_kernel_transition_needs_dd0853ce_u(t_205, v_201);
t_207 = k_std_set_of_array_e6506419_u(t_204, t_206);
r_208 = k_std_set_union_14dbc0a2_u(t_202, t_203, t_207);
}
_ => {
__nm_trap();
}
}
}
r_212 = r_208;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_209 = __f0.clone();
v_210 = __f1.clone();
v_211 = __f2.clone();
r_212 = k_std_set_empty_e303dcfe();
}
_ => {
__nm_trap();
}
}
}
r_213 = k_std_set_elements_51b64cf8(r_212);
}
_ => {
__nm_trap();
}
}
}
return r_213;
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_refine_needs_69ac52d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut v_3: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut v_4: Arc<str> = Arc::<str>::from("");
let mut v_5: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_6: Arc<Vec<Tstrata_types_SchemaChange>> = Arc::new(Vec::new());
let mut v_7: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_8: Tstrata_types_ExistingData = Tstrata_types_ExistingData::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_10: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_12: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_13: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_14: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut v_15: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_16: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_17: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_20: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_21: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_22: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_23: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_24: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_25: Tstrata_types_TeamId = Tstrata_types_TeamId::__nm_zero();
let mut v_26: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_27: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_28: Arc<str> = Arc::<str>::from("");
let mut v_29: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_30: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_31: Tstrata_types_InvitationId = Tstrata_types_InvitationId::__nm_zero();
let mut v_32: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_33: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_34: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_35: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_36: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut v_37: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut v_39: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_40: Arc<Vec<Tstd_Tuple2_dbd99d95>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_42: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut t_43: Tstd_Tuple2_dbd99d95 = Tstd_Tuple2_dbd99d95::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: u8 = 0u8;
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_51: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_52: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_54: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_55: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_56: Tstd_Map_53439446 = Tstd_Map_53439446::__nm_zero();
let mut x_57: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut t_58: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_59: Tstd_Set_434a496e = Tstd_Set_434a496e::__nm_zero();
let mut r_60: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_61: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_62: Tstrata_types_RecordId = Tstrata_types_RecordId::__nm_zero();
let mut v_63: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_64: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_65: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_66: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_67: Arc<Vec<Tstrata_types_ObjectTypeId>> = Arc::new(Vec::new());
let mut v_68: Arc<Vec<Tstrata_types_InvitationId>> = Arc::new(Vec::new());
let mut v_69: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_70: Tstrata_types_SettingLevel = Tstrata_types_SettingLevel::__nm_zero();
let mut v_71: Tstd_Option_55a4d743 = Tstd_Option_55a4d743::__nm_zero();
let mut v_72: Tstd_Option_c822ccc5 = Tstd_Option_c822ccc5::__nm_zero();
let mut v_73: u64 = 0u64;
let mut v_74: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut v_75: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut v_76: Arc<str> = Arc::<str>::from("");
let mut v_77: Arc<Vec<Tstrata_types_LedgerPostingRequest>> = Arc::new(Vec::new());
let mut t_78: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_79: Tstrata_types_LedgerTransaction = Tstrata_types_LedgerTransaction::__nm_zero();
let mut t_80: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut v_81: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_82: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_83: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_84: Arc<Vec<Tstrata_types_RecordId>> = Arc::new(Vec::new());
let mut v_85: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_86: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut v_87: Tstrata_types_HeldChange = Tstrata_types_HeldChange::__nm_zero();
let mut v_88: Tstrata_types_CapabilityName = Tstrata_types_CapabilityName::__nm_zero();
let mut v_89: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_90: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut v_91: Tstrata_types_HeldOperationId = Tstrata_types_HeldOperationId::__nm_zero();
let mut v_92: Tstrata_types_HoldDecision = Tstrata_types_HoldDecision::__nm_zero();
let mut v_93: u64 = 0u64;
let mut v_94: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_95: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_96: Tstd_Option_2fb2b9a5 = Tstd_Option_2fb2b9a5::__nm_zero();
let mut v_97: Tstrata_types_Intent = Tstrata_types_Intent::__nm_zero();
let mut r_98: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut v_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut v_100: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut v_101: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_102: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
let mut r_103: Arc<Vec<Tstrata_types_StateNeed>> = Arc::new(Vec::new());
t_2 = cp_1.f_1.clone();
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_103 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
v_3 = __f0.clone();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
v_4 = __f0.clone();
v_5 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
v_6 = __f0.clone();
v_7 = __f1.clone();
v_8 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
v_11 = __f0.clone();
v_12 = __f1.clone();
v_13 = __f2.clone();
v_14 = __f3.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
v_15 = __f0.clone();
v_16 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
v_17 = __f0.clone();
v_18 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
v_19 = __f0.clone();
v_20 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
v_21 = __f0.clone();
v_22 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
v_23 = __f0.clone();
v_24 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
v_25 = __f0.clone();
v_26 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
v_27 = __f0.clone();
v_28 = __f1.clone();
v_29 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C11(__f0) => {
v_30 = __f0.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C12(__f0) => {
v_31 = __f0.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
v_32 = __f0.clone();
v_33 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
v_34 = __f0.clone();
v_35 = __f1.clone();
v_36 = __f2.clone();
v_37 = __f3.clone();
t_38 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_3.clone(), v_34.clone(), v_35);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_60 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_39 = __f0.clone();
t_40 = k_std_map_entries_53c3aff2(v_36);
t_41 = v_39.f_6.clone();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.transition.refine_needs");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = t_43.f_1.clone();
t_48 = k_strata_kernel_types_Value_is_null_1f043704(t_47);
t_49 = ((t_48) ^ (1u8));
if (t_49) != 0 {
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_51 = t_43.f_0.clone();
t_52 = t_43.f_1.clone();
r_55 = k_std_map_insert_a112722b_u(t_50, t_42, t_51, t_52);
} else {
t_53 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_54 = t_43.f_0.clone();
r_55 = k_std_map_remove_2e3a8cee_u(t_53, t_42, t_54);
}
t_42 = r_55;
t_44 = (t_44).wrapping_add(1u64);
}
x_56 = t_42;
x_57 = k_std_set_empty_e303dcfe();
t_58 = v_3.f_5.clone();
t_59 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(t_58, x_57, v_34, x_56);
r_60 = k_std_set_elements_51b64cf8(t_59);
}
_ => {
__nm_trap();
}
}
}
r_102 = r_60;
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
v_61 = __f0.clone();
v_62 = __f1.clone();
v_63 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
v_64 = __f0.clone();
v_65 = __f1.clone();
v_66 = __f2.clone();
v_67 = __f3.clone();
v_68 = __f4.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
v_69 = __f0.clone();
v_70 = __f1.clone();
v_71 = __f2.clone();
v_72 = __f3.clone();
v_73 = __f4.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
v_74 = __f0.clone();
v_75 = __f1.clone();
v_76 = __f2.clone();
r_102 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_3, v_74, v_75);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
v_77 = __f0.clone();
t_78 = v_3.f_0.clone();
r_102 = k_strata_kernel_ledger_intent_needs_b95cc166_u(t_78, v_77);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
v_79 = __f0.clone();
t_80 = v_3.f_0.clone();
r_102 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(t_80, v_79);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
v_81 = __f0.clone();
v_82 = __f1.clone();
r_102 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_81, v_82);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
v_83 = __f0.clone();
v_84 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
v_85 = __f0.clone();
v_86 = __f1.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
v_87 = __f0.clone();
v_88 = __f1.clone();
v_89 = __f2.clone();
t_90 = k_strata_kernel_holds_intent_of_c57e0e9d(v_87);
r_102 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, t_90);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
v_91 = __f0.clone();
v_92 = __f1.clone();
v_93 = __f2.clone();
v_94 = __f3.clone();
t_95 = v_3.f_5.clone();
t_96 = k_strata_kernel_holds_needs_of_f44f386c_u(t_95, v_91);
{ let __nm_s = t_96;
match &*__nm_s.v {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_98 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
v_97 = __f0.clone();
r_98 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, v_97);
}
_ => {
__nm_trap();
}
}
}
r_102 = r_98;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
v_99 = __f0.clone();
v_100 = __f1.clone();
v_101 = __f2.clone();
r_102 = Arc::new(Vec::<Tstrata_types_StateNeed>::new());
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
return r_103;
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_world_World_aggregate_6bc9652f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_0(mut cp_6: Tstrata_kernel_world_World, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_world_World_aggregate_6bc9652f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_1(mut cp_2: Tstrata_kernel_world_World, mut cp_5: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: Tstrata_types_TenantId = Tstrata_types_TenantId::__nm_zero();
let mut t_4: Tstrata_types_State = Tstrata_types_State::__nm_zero();
t_3 = a0.f_0.clone();
t_4 = k_strata_kernel_world_World_state_187bb2af_u(cp_2, t_3);
return k_strata_kernel_aggregates_run_aae142fb_u(t_4, cp_5, a0);
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<str> { k_strata_kernel_world_World_tenant_hash_a419df17_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<str>>) };
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17_l_0(mut cp_2: Tstrata_kernel_world_World, mut a0: Tstrata_types_TenantId) -> Arc<str> {
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantState| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>);
let mut t_3: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_5d3037b4 = Tstd_Map_5d3037b4::__nm_zero();
let mut t_5: Tstd_Option_6085bea9 = Tstd_Option_6085bea9::__nm_zero();
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantState_92d187fb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_4 = cp_2.f_0.clone();
t_5 = k_std_map_get_ed2bccf9_u(t_3, t_4, a0);
t_6 = k_strata_kernel_json_option_e916e3b3_u(t_1, t_5);
return k_strata_kernel_canon_hash_of_d98d0076(t_6);
}

