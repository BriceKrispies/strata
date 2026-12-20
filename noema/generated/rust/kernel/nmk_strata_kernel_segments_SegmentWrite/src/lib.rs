#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmk_rt::*;
use nmk_std::*;
use nmk_std_array::*;
use nmk_std_char_cyc::*;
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
use nmk_strata_kernel_agents_cyc_9::*;
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_blocks::*;
use nmk_strata_kernel_canon::*;
use nmk_strata_kernel_capabilities::*;
use nmk_strata_kernel_debug_cyc_1::*;
use nmk_strata_kernel_debug_cyc_2::*;
use nmk_strata_kernel_declared_types::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_json::*;
use nmk_strata_kernel_json_de::*;
use nmk_strata_kernel_json_decodes::*;
use nmk_strata_kernel_json_str::*;
use nmk_strata_kernel_json_types_1::*;
use nmk_strata_kernel_ledger_chain::*;
use nmk_strata_kernel_limits::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_query_plan::*;
use nmk_strata_kernel_search::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_templates::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;
use nmk_strata_types_3::*;

pub fn k_strata_kernel_segments_SegmentWrite_is_e_7d350312(mut a0: Tstrata_kernel_segments_SegmentWrite) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: u8 = 0u8;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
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
let mut t_23: u8 = 0u8;
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u8 = 0u8;
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u8 = 0u8;
let mut v_30: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_31: u8 = 0u8;
let mut t_32: u8 = 0u8;
let mut t_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: u8 = 0u8;
let mut t_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
t_0 = __nm_bofu(((({a0.f_1}.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
t_3 = __nm_bofu(((({a0.f_2}.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
t_6 = __nm_bofu(((({a0.f_3}.len() as u64)) as u128));
t_7 = Big::S(0i64);
t_8 = __nm_beq(t_6, t_7);
t_9 = __nm_bofu(((({a0.f_4}.len() as u64)) as u128));
t_10 = Big::S(0i64);
t_11 = __nm_beq(t_9, t_10);
t_12 = __nm_bofu(((({a0.f_5}.len() as u64)) as u128));
t_13 = Big::S(0i64);
t_14 = __nm_beq(t_12, t_13);
t_15 = __nm_bofu(((({a0.f_6}.len() as u64)) as u128));
t_16 = Big::S(0i64);
t_17 = __nm_beq(t_15, t_16);
t_18 = __nm_bofu(((({a0.f_7}.len() as u64)) as u128));
t_19 = Big::S(0i64);
t_20 = __nm_beq(t_18, t_19);
t_21 = __nm_bofu(((({a0.f_8}.len() as u64)) as u128));
t_22 = Big::S(0i64);
t_23 = __nm_beq(t_21, t_22);
t_24 = __nm_bofu(((({a0.f_9}.len() as u64)) as u128));
t_25 = Big::S(0i64);
t_26 = __nm_beq(t_24, t_25);
t_27 = __nm_bofu(((({a0.f_10}.len() as u64)) as u128));
t_28 = Big::S(0i64);
t_29 = __nm_beq(t_27, t_28);
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe3950::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_30 = __f0;
r_31 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_32 = ((t_29) & (r_31));
t_33 = ((t_26) & (t_32));
t_34 = ((t_23) & (t_33));
t_35 = ((t_20) & (t_34));
t_36 = ((t_17) & (t_35));
t_37 = ((t_14) & (t_36));
t_38 = ((t_11) & (t_37));
t_39 = ((t_8) & (t_38));
t_40 = ((t_5) & (t_39));
return ((t_2) & (t_40));
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4(mut a0: Tstrata_kernel_segments_SegmentWrite) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite>) };
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_l_0(mut cp_1: Tstrata_kernel_segments_SegmentWrite, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_2: Arc<Vec<Tstd_Tuple2_c648422f>> = Arc::new(Vec::new());
let mut t_3: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_4: Tstd_Tuple2_c648422f = Tstd_Tuple2_c648422f::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_9: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut r_11: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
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
let mut v_22: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_23: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_2 = k_std_map_entries_3845c0df(a0.f_0);
t_3 = cp_1.f_0;
t_5 = 0u64;
t_6 = (t_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.SegmentWrite.merge");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_2[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_9 = k_std_map_has_44c3bb35_u(t_8, t_3.clone(), t_4.f_0.clone());
if (t_9) != 0 {
r_11 = t_3;
} else {
t_10 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
r_11 = k_std_map_insert_7ddb8aa8_u(t_10, t_3, t_4.f_0, t_4.f_1);
}
t_3 = r_11;
t_5 = (t_5).wrapping_add(1u64);
}
t_12 = k_std_array_concat_214f5834_u(cp_1.f_1, a0.f_1);
t_13 = k_std_array_concat_7cbc7642_u(cp_1.f_2, a0.f_2);
t_14 = k_std_array_concat_3b74f0db_u(cp_1.f_3, a0.f_3);
t_15 = k_std_array_concat_9449527d_u(cp_1.f_4, a0.f_4);
t_16 = k_std_array_concat_128e5b09_u(cp_1.f_5, a0.f_5);
t_17 = k_std_array_concat_ecc93a56_u(cp_1.f_6, a0.f_6);
t_18 = k_std_array_concat_9449527d_u(cp_1.f_7, a0.f_7);
t_19 = k_std_array_concat_61b16e83_u(cp_1.f_8, a0.f_8);
t_20 = k_std_array_concat_14a561e9_u(cp_1.f_9, a0.f_9);
t_21 = k_std_array_concat_3298c26e_u(cp_1.f_10, a0.f_10);
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_23 = cp_1.f_11;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_22 = __f0.clone();
r_23 = a0.f_11;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_segments_SegmentWrite { f_0: t_3, f_1: t_12, f_2: t_13, f_3: t_14, f_4: t_15, f_5: t_16, f_6: t_17, f_7: t_18, f_8: t_19, f_9: t_20, f_10: t_21, f_11: r_23 };
}

pub fn k_strata_kernel_segments_SegmentWrite_merg_8f21a5c4_u(mut a0: Tstrata_kernel_segments_SegmentWrite, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Arc<Vec<Tstd_Tuple2_c648422f>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_2: Tstd_Tuple2_c648422f = Tstd_Tuple2_c648422f::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_7: u8 = 0u8;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut r_9: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_14: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_15: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_16: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_17: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_19: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut v_20: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut r_21: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
t_0 = k_std_map_entries_3845c0df(a1.f_0);
t_1 = a0.f_0;
t_3 = 0u64;
t_4 = (t_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.SegmentWrite.merge");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = t_0[__nm_ix(t_3)].clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_7 = k_std_map_has_44c3bb35_u(t_6, t_1.clone(), t_2.f_0.clone());
if (t_7) != 0 {
r_9 = t_1;
} else {
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
r_9 = k_std_map_insert_7ddb8aa8_u(t_8, t_1, t_2.f_0, t_2.f_1);
}
t_1 = r_9;
t_3 = (t_3).wrapping_add(1u64);
}
t_10 = k_std_array_concat_214f5834_u(a0.f_1, a1.f_1);
t_11 = k_std_array_concat_7cbc7642_u(a0.f_2, a1.f_2);
t_12 = k_std_array_concat_3b74f0db_u(a0.f_3, a1.f_3);
t_13 = k_std_array_concat_9449527d_u(a0.f_4, a1.f_4);
t_14 = k_std_array_concat_128e5b09_u(a0.f_5, a1.f_5);
t_15 = k_std_array_concat_ecc93a56_u(a0.f_6, a1.f_6);
t_16 = k_std_array_concat_9449527d_u(a0.f_7, a1.f_7);
t_17 = k_std_array_concat_61b16e83_u(a0.f_8, a1.f_8);
t_18 = k_std_array_concat_14a561e9_u(a0.f_9, a1.f_9);
t_19 = k_std_array_concat_3298c26e_u(a0.f_10, a1.f_10);
{ let __nm_s = a1.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_21 = a0.f_11;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_20 = __f0.clone();
r_21 = a1.f_11;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_kernel_segments_SegmentWrite { f_0: t_1, f_1: t_10, f_2: t_11, f_3: t_12, f_4: t_13, f_5: t_14, f_6: t_15, f_7: t_16, f_8: t_17, f_9: t_18, f_10: t_19, f_11: r_21 };
}

