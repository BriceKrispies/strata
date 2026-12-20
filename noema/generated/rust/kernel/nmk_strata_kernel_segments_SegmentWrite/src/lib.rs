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

