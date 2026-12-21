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
use nmk_strata_kernel_append_only::*;
use nmk_strata_kernel_automation::*;
use nmk_strata_kernel_debug_cyc::*;
use nmk_strata_kernel_intent::*;
use nmk_strata_kernel_model::*;
use nmk_strata_kernel_normalise::*;
use nmk_strata_kernel_products::*;
use nmk_strata_kernel_state::*;
use nmk_strata_kernel_types::*;
use nmk_strata_kernel_ui::*;
use nmk_strata_types_1::*;
use nmk_strata_types_2::*;

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstd_Tuple2_f875893f { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f>) };
}

fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2__nm_init() -> Tstrata_types_Result_8b9d1c78 {
return Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2() -> Tstrata_types_Result_8b9d1c78 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2, k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
let mut t_2: Tstrata_types_Result_8b9d1c78;
let mut r_186: Tstd_Tuple2_f875893f;
t_2 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(cp_1.clone(), a0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b9d1c78::C0(__f0) => {
r_186 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o0(cp_1, a0);
}
__nm_Tstrata_types_Result_8b9d1c78::C1(__f0) => {
let mut v_184: Tstrata_kernel_segments_WriteConflict;
let mut t_185: Tstrata_types_Result_8b9d1c78;
v_184 = __f0;
t_185 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_184)) };
r_186 = Tstd_Tuple2_f875893f { f_0: t_185, f_1: cp_1 };
}
_ => {
__nm_trap();
}
}
}
return r_186;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
let mut t_4: Tstrata_types_Result_8b9d1c78;
let mut t_5: Tstrata_kernel_segments_SegmentTables;
let mut t_7: u64;
let mut t_8: u64;
let mut t_17: Tstrata_kernel_segments_SegmentTables;
let mut t_19: u64;
let mut t_20: u64;
let mut t_60: Tstrata_kernel_segments_SegmentTables;
let mut t_62: u64;
let mut t_63: u64;
let mut t_96: Tstrata_kernel_segments_SegmentTables;
let mut t_98: u64;
let mut t_99: u64;
let mut t_117: Tstrata_kernel_segments_SegmentTables;
let mut t_119: u64;
let mut t_120: u64;
let mut t_134: Tstrata_kernel_segments_SegmentTables;
let mut t_136: u64;
let mut t_137: u64;
let mut t_158: Tstrata_kernel_segments_SegmentTables;
let mut t_160: u64;
let mut t_161: u64;
let mut t_165: Tstrata_kernel_segments_SegmentTables;
let mut t_167: u64;
let mut t_168: u64;
let mut t_177: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_178: Tstrata_kernel_segments_SegmentTables;
let mut r_182: u64;
let mut t_183: Tstrata_kernel_segments_SegmentTables;
let mut r_186: Tstd_Tuple2_f875893f;
t_4 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2();
t_5 = cp_1;
t_7 = 0u64;
t_8 = (a0.f_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_6: Tstrata_kernel_segments_Segment;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_156801cc;
let mut r_14: u64;
let mut t_15: Tstrata_kernel_segments_Segment;
let mut t_16: Tstd_Map_4e3826ac;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a0.f_3[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_8ed3a841_u(t_11, t_5.f_0.clone(), t_6.f_0.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_14 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_13: Tstrata_kernel_segments_Segment;
v_13 = __f0;
r_14 = v_13.f_12;
}
_ => {
__nm_trap();
}
}
}
t_15 = Tstrata_kernel_segments_Segment { f_0: t_6.f_0.clone(), f_1: t_6.f_1, f_2: t_6.f_2, f_3: t_6.f_3, f_4: t_6.f_4, f_5: t_6.f_5, f_6: t_6.f_6, f_7: t_6.f_7, f_8: t_6.f_8, f_9: t_6.f_9, f_10: t_6.f_10, f_11: t_6.f_11, f_12: r_14, f_13: t_6.f_13 };
t_16 = k_std_map_insert_73906b2b_u(t_10, t_5.f_0, t_6.f_0, t_15);
t_5 = Tstrata_kernel_segments_SegmentTables { f_0: t_16, f_1: t_5.f_1, f_2: t_5.f_2, f_3: t_5.f_3, f_4: t_5.f_4, f_5: t_5.f_5, f_6: t_5.f_6 };
t_7 = (t_7).wrapping_add(1u64);
}
t_17 = t_5;
t_19 = 0u64;
t_20 = (a0.f_4.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_18: Tstrata_types_SegmentId;
let mut t_22: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Map_4e3826ac;
let mut t_24: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_26: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_27: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_32: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>;
let mut t_33: Arc<Vec<Tstd_Tuple2_e9b0dce8>>;
let mut t_34: Arc<Vec<Tstd_Tuple2_e9b0dce8>>;
let mut t_35: Tstd_Map_f61abbab;
let mut t_36: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_38: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_44: Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>;
let mut t_45: Arc<Vec<Tstd_Tuple2_c7fbaf3f>>;
let mut t_46: Arc<Vec<Tstd_Tuple2_c7fbaf3f>>;
let mut t_47: Tstd_Map_e1df743a;
let mut t_48: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_49: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_56: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>;
let mut t_57: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_58: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_59: Tstd_Map_7d548e85;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = a0.f_4[__nm_ix(t_19)].clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_23 = k_std_map_remove_163b928a_u(t_22, t_17.f_0, t_18.clone());
t_24 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_25 = k_std_Tuple2_cmp_4dab94eb(t_24);
t_26 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_27 = (&*(t_25))(t_26);
t_32 = { let __c0 = t_18.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e9b0dce8| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_28(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>) };
t_33 = k_std_map_entries_b132876b(t_17.f_1);
t_34 = k_std_array_filter_0e0a20b9_u(t_32, t_33);
t_35 = k_std_map_of_entries_5d6362fe_u(t_27, t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_37 = k_std_Tuple2_cmp_4dab94eb(t_36);
t_38 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_39 = (&*(t_37))(t_38);
t_44 = { let __c0 = t_18.clone(); (Arc::new(move |_a0: Tstd_Tuple2_c7fbaf3f| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>) };
t_45 = k_std_map_entries_3d9ce219(t_17.f_2);
t_46 = k_std_array_filter_b369f956_u(t_44, t_45);
t_47 = k_std_map_of_entries_890e4939_u(t_39, t_46);
t_48 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_49 = k_std_Tuple2_cmp_f6ab4395(t_48);
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = (&*(t_49))(t_50);
t_56 = { let __c0 = t_18; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_52(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_57 = k_std_map_entries_cd9bc3ee(t_17.f_3);
t_58 = k_std_array_filter_bb260ee4_u(t_56, t_57);
t_59 = k_std_map_of_entries_08d7a924_u(t_51, t_58);
t_17 = Tstrata_kernel_segments_SegmentTables { f_0: t_23, f_1: t_35, f_2: t_47, f_3: t_59, f_4: t_17.f_4, f_5: t_17.f_5, f_6: t_17.f_6 };
t_19 = (t_19).wrapping_add(1u64);
}
t_60 = t_17;
t_62 = 0u64;
t_63 = (a0.f_5.len() as u64);
'l_L_64: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_61: Tstrata_kernel_segments_MembershipChange;
let mut t_65: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_66: Tstd_Option_156801cc;
let mut r_83: Tstd_Map_4e3826ac;
let mut r_95: Tstd_Map_f61abbab;
if ((((t_62) >= (t_63)) as u8)) != 0 {
break 'l_L_64;
} else {
}
t_61 = a0.f_5[__nm_ix(t_62)].clone();
t_65 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_66 = k_std_map_get_8ed3a841_u(t_65, t_60.f_0.clone(), t_61.f_0.clone());
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_83 = t_60.f_0.clone();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_67: Tstrata_kernel_segments_Segment;
v_67 = __f0;
r_83 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o1(v_67, t_61.clone(), t_60.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_61.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_95 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o3(t_61, t_60.clone());
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut v_89: Tstrata_kernel_segments_Membership;
v_89 = __f0.clone();
r_95 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o4(t_61, t_60.clone(), v_89);
}
_ => {
__nm_trap();
}
}
}
t_60 = Tstrata_kernel_segments_SegmentTables { f_0: r_83, f_1: r_95, f_2: t_60.f_2, f_3: t_60.f_3, f_4: t_60.f_4, f_5: t_60.f_5, f_6: t_60.f_6 };
t_62 = (t_62).wrapping_add(1u64);
}
t_96 = t_60;
t_98 = 0u64;
t_99 = (a0.f_6.len() as u64);
'l_L_100: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_97: Tstrata_kernel_segments_WakeChange;
let mut r_116: Tstrata_kernel_segments_SegmentTables;
if ((((t_98) >= (t_99)) as u8)) != 0 {
break 'l_L_100;
} else {
}
t_97 = a0.f_6[__nm_ix(t_98)].clone();
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_WakeChange::C0(__f0) => {
let mut v_101: Tstrata_kernel_segments_Wake;
v_101 = __f0;
r_116 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o5(v_101, t_96);
}
__nm_Tstrata_kernel_segments_WakeChange::C1(__f0, __f1) => {
let mut v_108: Tstrata_types_SegmentId;
let mut v_109: Tstrata_types_PrincipalId;
v_108 = __f0;
v_109 = __f1;
r_116 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o6(v_108, v_109, t_96);
}
_ => {
__nm_trap();
}
}
}
t_96 = r_116;
t_98 = (t_98).wrapping_add(1u64);
}
t_117 = t_96;
t_119 = 0u64;
t_120 = (a0.f_7.len() as u64);
'l_L_121: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_118: Tstrata_types_SegmentId;
let mut t_122: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_123: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_130: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>;
let mut t_131: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_132: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_133: Tstd_Map_7d548e85;
if ((((t_119) >= (t_120)) as u8)) != 0 {
break 'l_L_121;
} else {
}
t_118 = a0.f_7[__nm_ix(t_119)].clone();
t_122 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_123 = k_std_Tuple2_cmp_f6ab4395(t_122);
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = (&*(t_123))(t_124);
t_130 = { let __c0 = t_118; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_126(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_131 = k_std_map_entries_cd9bc3ee(t_117.f_3);
t_132 = k_std_array_filter_bb260ee4_u(t_130, t_131);
t_133 = k_std_map_of_entries_08d7a924_u(t_125, t_132);
t_117 = Tstrata_kernel_segments_SegmentTables { f_0: t_117.f_0, f_1: t_117.f_1, f_2: t_117.f_2, f_3: t_133, f_4: t_117.f_4, f_5: t_117.f_5, f_6: t_117.f_6 };
t_119 = (t_119).wrapping_add(1u64);
}
t_134 = t_117;
t_136 = 0u64;
t_137 = (a0.f_8.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_135: Tstrata_kernel_segments_BatchChange;
let mut r_157: Tstrata_kernel_segments_SegmentTables;
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = a0.f_8[__nm_ix(t_136)].clone();
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_BatchChange::C0(__f0) => {
let mut v_139: Tstrata_kernel_segments_Batch;
v_139 = __f0;
r_157 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o2(t_134, v_139);
}
__nm_Tstrata_kernel_segments_BatchChange::C1(__f0, __f1) => {
let mut v_149: Tstrata_types_SegmentId;
let mut v_150: Arc<String>;
v_149 = __f0;
v_150 = __f1;
r_157 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o7(v_149, v_150, t_134);
}
_ => {
__nm_trap();
}
}
}
t_134 = r_157;
t_136 = (t_136).wrapping_add(1u64);
}
t_158 = t_134;
t_160 = 0u64;
t_161 = (a0.f_9.len() as u64);
'l_L_162: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_159: Tstrata_types_PrincipalId;
let mut t_163: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_164: Tstd_Set_129b97bf;
if ((((t_160) >= (t_161)) as u8)) != 0 {
break 'l_L_162;
} else {
}
t_159 = a0.f_9[__nm_ix(t_160)].clone();
t_163 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_164 = k_std_set_insert_76d61f50_u(t_163, t_158.f_4, t_159);
t_158 = Tstrata_kernel_segments_SegmentTables { f_0: t_158.f_0, f_1: t_158.f_1, f_2: t_158.f_2, f_3: t_158.f_3, f_4: t_164, f_5: t_158.f_5, f_6: t_158.f_6 };
t_160 = (t_160).wrapping_add(1u64);
}
t_165 = t_158;
t_167 = 0u64;
t_168 = (a0.f_10.len() as u64);
'l_L_169: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_166: Tstd_Tuple2_34d9bee5;
let mut t_170: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_171: Tstd_Option_156801cc;
let mut r_176: Tstd_Map_4e3826ac;
if ((((t_167) >= (t_168)) as u8)) != 0 {
break 'l_L_169;
} else {
}
t_166 = a0.f_10[__nm_ix(t_167)].clone();
t_170 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_171 = k_std_map_get_8ed3a841_u(t_170, t_165.f_0.clone(), t_166.f_0.clone());
{ let __nm_s = t_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_176 = t_165.f_0;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_172: Tstrata_kernel_segments_Segment;
v_172 = __f0;
r_176 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o8(t_166, v_172, t_165.clone());
}
_ => {
__nm_trap();
}
}
}
t_165 = Tstrata_kernel_segments_SegmentTables { f_0: r_176, f_1: t_165.f_1, f_2: t_165.f_2, f_3: t_165.f_3, f_4: t_165.f_4, f_5: t_165.f_5, f_6: t_165.f_6 };
t_167 = (t_167).wrapping_add(1u64);
}
t_177 = k_std_array_concat_7cbc7642_u(t_165.f_5, a0.f_2);
t_178 = Tstrata_kernel_segments_SegmentTables { f_0: t_165.f_0, f_1: t_165.f_1, f_2: t_165.f_2, f_3: t_165.f_3, f_4: t_165.f_4, f_5: t_177, f_6: t_165.f_6 };
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe3950::C0 => {
r_182 = t_178.f_6;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
let mut v_179: Tstd_Tuple2_e9b2764b;
v_179 = __f0;
r_182 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o9(t_178.clone(), v_179);
}
_ => {
__nm_trap();
}
}
}
t_183 = Tstrata_kernel_segments_SegmentTables { f_0: t_178.f_0, f_1: t_178.f_1, f_2: t_178.f_2, f_3: t_178.f_3, f_4: t_178.f_4, f_5: t_178.f_5, f_6: r_182 };
r_186 = Tstd_Tuple2_f875893f { f_0: t_4, f_1: t_183 };
return r_186;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o1(mut v_67: Tstrata_kernel_segments_Segment, mut t_61: Tstrata_kernel_segments_MembershipChange, mut t_60: Tstrata_kernel_segments_SegmentTables) -> Tstd_Map_4e3826ac {
let mut t_68: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_69: Big;
let mut r_76: Big;
let mut x_77: Big;
let mut t_78: Big;
let mut t_79: u8;
let mut r_80: Big;
let mut t_81: u64;
let mut t_82: Tstrata_kernel_segments_Segment;
let mut r_83: Tstd_Map_4e3826ac;
t_68 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_69 = __nm_bofu(((v_67.f_12) as u128));
{ let __nm_s = t_61.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
let mut r_71: Big;
{ let __nm_s = t_61.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
r_71 = Big::S(0i64);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
r_71 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
r_76 = r_71;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut r_75: Big;
{ let __nm_s = t_61.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
let mut t_73: Big;
t_73 = Big::S(1i64);
r_75 = __nm_bneg(t_73);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
r_75 = Big::S(0i64);
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
x_77 = __nm_badd(t_69, r_76);
t_78 = Big::S(0i64);
t_79 = __nm_blt(x_77.clone(), t_78);
if (t_79) != 0 {
r_80 = Big::S(0i64);
} else {
r_80 = x_77;
}
if (((__nm_blt(r_80.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_80.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.apply", &*{"u64 out of range"});
} else {
}
t_81 = ((__nm_btos(r_80)) as u64);
t_82 = Tstrata_kernel_segments_Segment { f_0: v_67.f_0, f_1: v_67.f_1, f_2: v_67.f_2, f_3: v_67.f_3, f_4: v_67.f_4, f_5: v_67.f_5, f_6: v_67.f_6, f_7: v_67.f_7, f_8: v_67.f_8, f_9: v_67.f_9, f_10: v_67.f_10, f_11: v_67.f_11, f_12: t_81, f_13: v_67.f_13 };
r_83 = k_std_map_insert_73906b2b_u(t_68, t_60.f_0, t_61.f_0, t_82);
return r_83;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o2(mut t_134: Tstrata_kernel_segments_SegmentTables, mut v_139: Tstrata_kernel_segments_Batch) -> Tstrata_kernel_segments_SegmentTables {
let mut t_140: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_141: u8;
let mut r_148: Tstd_Map_7d548e85;
let mut r_157: Tstrata_kernel_segments_SegmentTables;
t_140 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_141 = k_std_map_has_414f7b2e_u(t_140, t_134.f_0.clone(), v_139.f_0.clone());
if (t_141) != 0 {
let mut t_142: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_143: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_144: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_145: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_146: Arc<String>;
let mut t_147: Tstd_Tuple2_1d799ad8;
t_142 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_143 = k_std_Tuple2_cmp_f6ab4395(t_142);
t_144 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_145 = (&*(t_143))(t_144);
t_146 = k_strata_kernel_segments_BatchScope_key_9f4db964(v_139.f_1.clone());
t_147 = Tstd_Tuple2_1d799ad8 { f_0: v_139.f_0.clone(), f_1: t_146 };
r_148 = k_std_map_insert_6f2c3a77_u(t_145, t_134.f_3, t_147, v_139);
} else {
r_148 = t_134.f_3;
}
r_157 = Tstrata_kernel_segments_SegmentTables { f_0: t_134.f_0, f_1: t_134.f_1, f_2: t_134.f_2, f_3: r_148, f_4: t_134.f_4, f_5: t_134.f_5, f_6: t_134.f_6 };
return r_157;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o3(mut t_61: Tstrata_kernel_segments_MembershipChange, mut t_60: Tstrata_kernel_segments_SegmentTables) -> Tstd_Map_f61abbab {
let mut t_84: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_85: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_86: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_87: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_88: Tstd_Tuple2_8b48a8ec;
let mut r_95: Tstd_Map_f61abbab;
t_84 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_85 = k_std_Tuple2_cmp_4dab94eb(t_84);
t_86 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_87 = (&*(t_85))(t_86);
t_88 = Tstd_Tuple2_8b48a8ec { f_0: t_61.f_0, f_1: t_61.f_1 };
r_95 = k_std_map_remove_89fdfbc4_u(t_87, t_60.f_1, t_88);
return r_95;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o4(mut t_61: Tstrata_kernel_segments_MembershipChange, mut t_60: Tstrata_kernel_segments_SegmentTables, mut v_89: Tstrata_kernel_segments_Membership) -> Tstd_Map_f61abbab {
let mut t_90: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_92: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_93: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_94: Tstd_Tuple2_8b48a8ec;
let mut r_95: Tstd_Map_f61abbab;
t_90 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_91 = k_std_Tuple2_cmp_4dab94eb(t_90);
t_92 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_93 = (&*(t_91))(t_92);
t_94 = Tstd_Tuple2_8b48a8ec { f_0: t_61.f_0, f_1: t_61.f_1 };
r_95 = k_std_map_insert_a0145e2a_u(t_93, t_60.f_1, t_94, v_89);
return r_95;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o5(mut v_101: Tstrata_kernel_segments_Wake, mut t_96: Tstrata_kernel_segments_SegmentTables) -> Tstrata_kernel_segments_SegmentTables {
let mut t_102: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_103: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_104: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_105: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_106: Tstd_Tuple2_8b48a8ec;
let mut t_107: Tstd_Map_e1df743a;
let mut r_116: Tstrata_kernel_segments_SegmentTables;
t_102 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_103 = k_std_Tuple2_cmp_4dab94eb(t_102);
t_104 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_105 = (&*(t_103))(t_104);
t_106 = Tstd_Tuple2_8b48a8ec { f_0: v_101.f_0, f_1: v_101.f_1 };
t_107 = k_std_map_insert_c8027baf_u(t_105, t_96.f_2, t_106, v_101.f_2);
r_116 = Tstrata_kernel_segments_SegmentTables { f_0: t_96.f_0, f_1: t_96.f_1, f_2: t_107, f_3: t_96.f_3, f_4: t_96.f_4, f_5: t_96.f_5, f_6: t_96.f_6 };
return r_116;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o6(mut v_108: Tstrata_types_SegmentId, mut v_109: Tstrata_types_PrincipalId, mut t_96: Tstrata_kernel_segments_SegmentTables) -> Tstrata_kernel_segments_SegmentTables {
let mut t_110: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_111: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_112: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_113: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_114: Tstd_Tuple2_8b48a8ec;
let mut t_115: Tstd_Map_e1df743a;
let mut r_116: Tstrata_kernel_segments_SegmentTables;
t_110 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_111 = k_std_Tuple2_cmp_4dab94eb(t_110);
t_112 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_113 = (&*(t_111))(t_112);
t_114 = Tstd_Tuple2_8b48a8ec { f_0: v_108, f_1: v_109 };
t_115 = k_std_map_remove_ae2d84cd_u(t_113, t_96.f_2, t_114);
r_116 = Tstrata_kernel_segments_SegmentTables { f_0: t_96.f_0, f_1: t_96.f_1, f_2: t_115, f_3: t_96.f_3, f_4: t_96.f_4, f_5: t_96.f_5, f_6: t_96.f_6 };
return r_116;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o7(mut v_149: Tstrata_types_SegmentId, mut v_150: Arc<String>, mut t_134: Tstrata_kernel_segments_SegmentTables) -> Tstrata_kernel_segments_SegmentTables {
let mut t_151: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_152: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_153: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_154: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_155: Tstd_Tuple2_1d799ad8;
let mut t_156: Tstd_Map_7d548e85;
let mut r_157: Tstrata_kernel_segments_SegmentTables;
t_151 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_152 = k_std_Tuple2_cmp_f6ab4395(t_151);
t_153 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_154 = (&*(t_152))(t_153);
t_155 = Tstd_Tuple2_1d799ad8 { f_0: v_149, f_1: v_150 };
t_156 = k_std_map_remove_1b464019_u(t_154, t_134.f_3, t_155);
r_157 = Tstrata_kernel_segments_SegmentTables { f_0: t_134.f_0, f_1: t_134.f_1, f_2: t_134.f_2, f_3: t_156, f_4: t_134.f_4, f_5: t_134.f_5, f_6: t_134.f_6 };
return r_157;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o8(mut t_166: Tstd_Tuple2_34d9bee5, mut v_172: Tstrata_kernel_segments_Segment, mut t_165: Tstrata_kernel_segments_SegmentTables) -> Tstd_Map_4e3826ac {
let mut t_173: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_174: Tstd_Option_b2614e51;
let mut t_175: Tstrata_kernel_segments_Segment;
let mut r_176: Tstd_Map_4e3826ac;
t_173 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_174 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_166.f_1)) };
t_175 = Tstrata_kernel_segments_Segment { f_0: v_172.f_0, f_1: v_172.f_1, f_2: v_172.f_2, f_3: v_172.f_3, f_4: v_172.f_4, f_5: v_172.f_5, f_6: v_172.f_6, f_7: v_172.f_7, f_8: v_172.f_8, f_9: v_172.f_9, f_10: v_172.f_10, f_11: v_172.f_11, f_12: v_172.f_12, f_13: t_174 };
r_176 = k_std_map_insert_73906b2b_u(t_173, t_165.f_0, t_166.f_0, t_175);
return r_176;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0_o9(mut t_178: Tstrata_kernel_segments_SegmentTables, mut v_179: Tstd_Tuple2_e9b2764b) -> u64 {
let mut t_180: u8;
let mut r_181: u64;
let mut r_182: u64;
t_180 = (((t_178.f_6.clone()) < (v_179.f_1.clone())) as u8);
if (t_180) != 0 {
r_181 = v_179.f_1;
} else {
r_181 = t_178.f_6;
}
r_182 = r_181;
return r_182;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_126(mut cp_128: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_127: Tstrata_types_SegmentId;
let mut t_129: u8;
t_127 = a0.f_0.f_0;
t_129 = k_strata_types_SegmentId_eq_70eafeff_u(t_127, cp_128);
return ((t_129) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_28(mut cp_30: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_e9b0dce8) -> u8 {
let mut t_29: Tstrata_types_SegmentId;
let mut t_31: u8;
t_29 = a0.f_0.f_0;
t_31 = k_strata_types_SegmentId_eq_70eafeff_u(t_29, cp_30);
return ((t_31) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_40(mut cp_42: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_c7fbaf3f) -> u8 {
let mut t_41: Tstrata_types_SegmentId;
let mut t_43: u8;
t_41 = a0.f_0.f_0;
t_43 = k_strata_types_SegmentId_eq_70eafeff_u(t_41, cp_42);
return ((t_43) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_52(mut cp_54: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_53: Tstrata_types_SegmentId;
let mut t_55: u8;
t_53 = a0.f_0.f_0;
t_55 = k_strata_types_SegmentId_eq_70eafeff_u(t_53, cp_54);
return ((t_55) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
let mut t_0: Tstrata_types_Result_8b9d1c78;
let mut r_184: Tstd_Tuple2_f875893f;
t_0 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8b9d1c78::C0(__f0) => {
r_184 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o0(a0, a1);
}
__nm_Tstrata_types_Result_8b9d1c78::C1(__f0) => {
let mut v_182: Tstrata_kernel_segments_WriteConflict;
let mut t_183: Tstrata_types_Result_8b9d1c78;
v_182 = __f0;
t_183 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_182)) };
r_184 = Tstd_Tuple2_f875893f { f_0: t_183, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_184;
}

fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6__nm_init() -> Tstrata_types_Result_8b9d1c78 {
return Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6() -> Tstrata_types_Result_8b9d1c78 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6, k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_124(mut cp_126: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_125: Tstrata_types_SegmentId;
let mut t_127: u8;
t_125 = a0.f_0.f_0;
t_127 = k_strata_types_SegmentId_eq_70eafeff_u(t_125, cp_126);
return ((t_127) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_26(mut cp_28: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_e9b0dce8) -> u8 {
let mut t_27: Tstrata_types_SegmentId;
let mut t_29: u8;
t_27 = a0.f_0.f_0;
t_29 = k_strata_types_SegmentId_eq_70eafeff_u(t_27, cp_28);
return ((t_29) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_38(mut cp_40: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_c7fbaf3f) -> u8 {
let mut t_39: Tstrata_types_SegmentId;
let mut t_41: u8;
t_39 = a0.f_0.f_0;
t_41 = k_strata_types_SegmentId_eq_70eafeff_u(t_39, cp_40);
return ((t_41) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_50(mut cp_52: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_51: Tstrata_types_SegmentId;
let mut t_53: u8;
t_51 = a0.f_0.f_0;
t_53 = k_strata_types_SegmentId_eq_70eafeff_u(t_51, cp_52);
return ((t_53) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o0(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
let mut t_2: Tstrata_types_Result_8b9d1c78;
let mut t_3: Tstrata_kernel_segments_SegmentTables;
let mut t_5: u64;
let mut t_6: u64;
let mut t_15: Tstrata_kernel_segments_SegmentTables;
let mut t_17: u64;
let mut t_18: u64;
let mut t_58: Tstrata_kernel_segments_SegmentTables;
let mut t_60: u64;
let mut t_61: u64;
let mut t_94: Tstrata_kernel_segments_SegmentTables;
let mut t_96: u64;
let mut t_97: u64;
let mut t_115: Tstrata_kernel_segments_SegmentTables;
let mut t_117: u64;
let mut t_118: u64;
let mut t_132: Tstrata_kernel_segments_SegmentTables;
let mut t_134: u64;
let mut t_135: u64;
let mut t_156: Tstrata_kernel_segments_SegmentTables;
let mut t_158: u64;
let mut t_159: u64;
let mut t_163: Tstrata_kernel_segments_SegmentTables;
let mut t_165: u64;
let mut t_166: u64;
let mut t_175: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_176: Tstrata_kernel_segments_SegmentTables;
let mut r_180: u64;
let mut t_181: Tstrata_kernel_segments_SegmentTables;
let mut r_184: Tstd_Tuple2_f875893f;
t_2 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6();
t_3 = a0;
t_5 = 0u64;
t_6 = (a1.f_3.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_4: Tstrata_kernel_segments_Segment;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Option_156801cc;
let mut r_12: u64;
let mut t_13: Tstrata_kernel_segments_Segment;
let mut t_14: Tstd_Map_4e3826ac;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1.f_3[__nm_ix(t_5)].clone();
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_9 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_8ed3a841_u(t_9, t_3.f_0.clone(), t_4.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_12 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_11: Tstrata_kernel_segments_Segment;
v_11 = __f0;
r_12 = v_11.f_12;
}
_ => {
__nm_trap();
}
}
}
t_13 = Tstrata_kernel_segments_Segment { f_0: t_4.f_0.clone(), f_1: t_4.f_1, f_2: t_4.f_2, f_3: t_4.f_3, f_4: t_4.f_4, f_5: t_4.f_5, f_6: t_4.f_6, f_7: t_4.f_7, f_8: t_4.f_8, f_9: t_4.f_9, f_10: t_4.f_10, f_11: t_4.f_11, f_12: r_12, f_13: t_4.f_13 };
t_14 = k_std_map_insert_73906b2b_u(t_8, t_3.f_0, t_4.f_0, t_13);
t_3 = Tstrata_kernel_segments_SegmentTables { f_0: t_14, f_1: t_3.f_1, f_2: t_3.f_2, f_3: t_3.f_3, f_4: t_3.f_4, f_5: t_3.f_5, f_6: t_3.f_6 };
t_5 = (t_5).wrapping_add(1u64);
}
t_15 = t_3;
t_17 = 0u64;
t_18 = (a1.f_4.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_16: Tstrata_types_SegmentId;
let mut t_20: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_21: Tstd_Map_4e3826ac;
let mut t_22: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_23: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_30: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>;
let mut t_31: Arc<Vec<Tstd_Tuple2_e9b0dce8>>;
let mut t_32: Arc<Vec<Tstd_Tuple2_e9b0dce8>>;
let mut t_33: Tstd_Map_f61abbab;
let mut t_34: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>;
let mut t_43: Arc<Vec<Tstd_Tuple2_c7fbaf3f>>;
let mut t_44: Arc<Vec<Tstd_Tuple2_c7fbaf3f>>;
let mut t_45: Tstd_Map_e1df743a;
let mut t_46: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_47: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>;
let mut t_55: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_56: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_57: Tstd_Map_7d548e85;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = a1.f_4[__nm_ix(t_17)].clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_21 = k_std_map_remove_163b928a_u(t_20, t_15.f_0, t_16.clone());
t_22 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_23 = k_std_Tuple2_cmp_4dab94eb(t_22);
t_24 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_25 = (&*(t_23))(t_24);
t_30 = { let __c0 = t_16.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e9b0dce8| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_26(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>) };
t_31 = k_std_map_entries_b132876b(t_15.f_1);
t_32 = k_std_array_filter_0e0a20b9_u(t_30, t_31);
t_33 = k_std_map_of_entries_5d6362fe_u(t_25, t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_35 = k_std_Tuple2_cmp_4dab94eb(t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_37 = (&*(t_35))(t_36);
t_42 = { let __c0 = t_16.clone(); (Arc::new(move |_a0: Tstd_Tuple2_c7fbaf3f| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_38(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>) };
t_43 = k_std_map_entries_3d9ce219(t_15.f_2);
t_44 = k_std_array_filter_b369f956_u(t_42, t_43);
t_45 = k_std_map_of_entries_890e4939_u(t_37, t_44);
t_46 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_47 = k_std_Tuple2_cmp_f6ab4395(t_46);
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = (&*(t_47))(t_48);
t_54 = { let __c0 = t_16; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_50(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_55 = k_std_map_entries_cd9bc3ee(t_15.f_3);
t_56 = k_std_array_filter_bb260ee4_u(t_54, t_55);
t_57 = k_std_map_of_entries_08d7a924_u(t_49, t_56);
t_15 = Tstrata_kernel_segments_SegmentTables { f_0: t_21, f_1: t_33, f_2: t_45, f_3: t_57, f_4: t_15.f_4, f_5: t_15.f_5, f_6: t_15.f_6 };
t_17 = (t_17).wrapping_add(1u64);
}
t_58 = t_15;
t_60 = 0u64;
t_61 = (a1.f_5.len() as u64);
'l_L_62: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_59: Tstrata_kernel_segments_MembershipChange;
let mut t_63: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_64: Tstd_Option_156801cc;
let mut r_81: Tstd_Map_4e3826ac;
let mut r_93: Tstd_Map_f61abbab;
if ((((t_60) >= (t_61)) as u8)) != 0 {
break 'l_L_62;
} else {
}
t_59 = a1.f_5[__nm_ix(t_60)].clone();
t_63 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_64 = k_std_map_get_8ed3a841_u(t_63, t_58.f_0.clone(), t_59.f_0.clone());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_81 = t_58.f_0.clone();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_65: Tstrata_kernel_segments_Segment;
v_65 = __f0;
r_81 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o1(v_65, t_59.clone(), t_58.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = t_59.f_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_93 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o3(t_59, t_58.clone());
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut v_87: Tstrata_kernel_segments_Membership;
v_87 = __f0.clone();
r_93 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o4(t_59, t_58.clone(), v_87);
}
_ => {
__nm_trap();
}
}
}
t_58 = Tstrata_kernel_segments_SegmentTables { f_0: r_81, f_1: r_93, f_2: t_58.f_2, f_3: t_58.f_3, f_4: t_58.f_4, f_5: t_58.f_5, f_6: t_58.f_6 };
t_60 = (t_60).wrapping_add(1u64);
}
t_94 = t_58;
t_96 = 0u64;
t_97 = (a1.f_6.len() as u64);
'l_L_98: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_95: Tstrata_kernel_segments_WakeChange;
let mut r_114: Tstrata_kernel_segments_SegmentTables;
if ((((t_96) >= (t_97)) as u8)) != 0 {
break 'l_L_98;
} else {
}
t_95 = a1.f_6[__nm_ix(t_96)].clone();
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_WakeChange::C0(__f0) => {
let mut v_99: Tstrata_kernel_segments_Wake;
v_99 = __f0;
r_114 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o5(v_99, t_94);
}
__nm_Tstrata_kernel_segments_WakeChange::C1(__f0, __f1) => {
let mut v_106: Tstrata_types_SegmentId;
let mut v_107: Tstrata_types_PrincipalId;
v_106 = __f0;
v_107 = __f1;
r_114 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o6(v_106, v_107, t_94);
}
_ => {
__nm_trap();
}
}
}
t_94 = r_114;
t_96 = (t_96).wrapping_add(1u64);
}
t_115 = t_94;
t_117 = 0u64;
t_118 = (a1.f_7.len() as u64);
'l_L_119: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_116: Tstrata_types_SegmentId;
let mut t_120: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_121: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_123: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_128: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>;
let mut t_129: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_130: Arc<Vec<Tstd_Tuple2_a59ed162>>;
let mut t_131: Tstd_Map_7d548e85;
if ((((t_117) >= (t_118)) as u8)) != 0 {
break 'l_L_119;
} else {
}
t_116 = a1.f_7[__nm_ix(t_117)].clone();
t_120 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_121 = k_std_Tuple2_cmp_f6ab4395(t_120);
t_122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_123 = (&*(t_121))(t_122);
t_128 = { let __c0 = t_116; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_124(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_129 = k_std_map_entries_cd9bc3ee(t_115.f_3);
t_130 = k_std_array_filter_bb260ee4_u(t_128, t_129);
t_131 = k_std_map_of_entries_08d7a924_u(t_123, t_130);
t_115 = Tstrata_kernel_segments_SegmentTables { f_0: t_115.f_0, f_1: t_115.f_1, f_2: t_115.f_2, f_3: t_131, f_4: t_115.f_4, f_5: t_115.f_5, f_6: t_115.f_6 };
t_117 = (t_117).wrapping_add(1u64);
}
t_132 = t_115;
t_134 = 0u64;
t_135 = (a1.f_8.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_133: Tstrata_kernel_segments_BatchChange;
let mut r_155: Tstrata_kernel_segments_SegmentTables;
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = a1.f_8[__nm_ix(t_134)].clone();
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_BatchChange::C0(__f0) => {
let mut v_137: Tstrata_kernel_segments_Batch;
v_137 = __f0;
r_155 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o2(t_132, v_137);
}
__nm_Tstrata_kernel_segments_BatchChange::C1(__f0, __f1) => {
let mut v_147: Tstrata_types_SegmentId;
let mut v_148: Arc<String>;
v_147 = __f0;
v_148 = __f1;
r_155 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o7(v_147, v_148, t_132);
}
_ => {
__nm_trap();
}
}
}
t_132 = r_155;
t_134 = (t_134).wrapping_add(1u64);
}
t_156 = t_132;
t_158 = 0u64;
t_159 = (a1.f_9.len() as u64);
'l_L_160: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_157: Tstrata_types_PrincipalId;
let mut t_161: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_162: Tstd_Set_129b97bf;
if ((((t_158) >= (t_159)) as u8)) != 0 {
break 'l_L_160;
} else {
}
t_157 = a1.f_9[__nm_ix(t_158)].clone();
t_161 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_162 = k_std_set_insert_76d61f50_u(t_161, t_156.f_4, t_157);
t_156 = Tstrata_kernel_segments_SegmentTables { f_0: t_156.f_0, f_1: t_156.f_1, f_2: t_156.f_2, f_3: t_156.f_3, f_4: t_162, f_5: t_156.f_5, f_6: t_156.f_6 };
t_158 = (t_158).wrapping_add(1u64);
}
t_163 = t_156;
t_165 = 0u64;
t_166 = (a1.f_10.len() as u64);
'l_L_167: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
let mut t_164: Tstd_Tuple2_34d9bee5;
let mut t_168: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_169: Tstd_Option_156801cc;
let mut r_174: Tstd_Map_4e3826ac;
if ((((t_165) >= (t_166)) as u8)) != 0 {
break 'l_L_167;
} else {
}
t_164 = a1.f_10[__nm_ix(t_165)].clone();
t_168 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_169 = k_std_map_get_8ed3a841_u(t_168, t_163.f_0.clone(), t_164.f_0.clone());
{ let __nm_s = t_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_174 = t_163.f_0;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_170: Tstrata_kernel_segments_Segment;
v_170 = __f0;
r_174 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o8(t_164, v_170, t_163.clone());
}
_ => {
__nm_trap();
}
}
}
t_163 = Tstrata_kernel_segments_SegmentTables { f_0: r_174, f_1: t_163.f_1, f_2: t_163.f_2, f_3: t_163.f_3, f_4: t_163.f_4, f_5: t_163.f_5, f_6: t_163.f_6 };
t_165 = (t_165).wrapping_add(1u64);
}
t_175 = k_std_array_concat_7cbc7642_u(t_163.f_5, a1.f_2);
t_176 = Tstrata_kernel_segments_SegmentTables { f_0: t_163.f_0, f_1: t_163.f_1, f_2: t_163.f_2, f_3: t_163.f_3, f_4: t_163.f_4, f_5: t_175, f_6: t_163.f_6 };
{ let __nm_s = a1.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_52fe3950::C0 => {
r_180 = t_176.f_6;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
let mut v_177: Tstd_Tuple2_e9b2764b;
v_177 = __f0;
r_180 = k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o9(t_176.clone(), v_177);
}
_ => {
__nm_trap();
}
}
}
t_181 = Tstrata_kernel_segments_SegmentTables { f_0: t_176.f_0, f_1: t_176.f_1, f_2: t_176.f_2, f_3: t_176.f_3, f_4: t_176.f_4, f_5: t_176.f_5, f_6: r_180 };
r_184 = Tstd_Tuple2_f875893f { f_0: t_2, f_1: t_181 };
return r_184;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o1(mut v_65: Tstrata_kernel_segments_Segment, mut t_59: Tstrata_kernel_segments_MembershipChange, mut t_58: Tstrata_kernel_segments_SegmentTables) -> Tstd_Map_4e3826ac {
let mut t_66: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_67: Big;
let mut r_74: Big;
let mut x_75: Big;
let mut t_76: Big;
let mut t_77: u8;
let mut r_78: Big;
let mut t_79: u64;
let mut t_80: Tstrata_kernel_segments_Segment;
let mut r_81: Tstd_Map_4e3826ac;
t_66 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_67 = __nm_bofu(((v_65.f_12) as u128));
{ let __nm_s = t_59.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
let mut r_69: Big;
{ let __nm_s = t_59.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
r_69 = Big::S(0i64);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
r_69 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
r_74 = r_69;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut r_73: Big;
{ let __nm_s = t_59.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
let mut t_71: Big;
t_71 = Big::S(1i64);
r_73 = __nm_bneg(t_71);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
r_73 = Big::S(0i64);
}
_ => {
__nm_trap();
}
}
}
r_74 = r_73;
}
_ => {
__nm_trap();
}
}
}
x_75 = __nm_badd(t_67, r_74);
t_76 = Big::S(0i64);
t_77 = __nm_blt(x_75.clone(), t_76);
if (t_77) != 0 {
r_78 = Big::S(0i64);
} else {
r_78 = x_75;
}
if (((__nm_blt(r_78.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_78.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.apply", &*{"u64 out of range"});
} else {
}
t_79 = ((__nm_btos(r_78)) as u64);
t_80 = Tstrata_kernel_segments_Segment { f_0: v_65.f_0, f_1: v_65.f_1, f_2: v_65.f_2, f_3: v_65.f_3, f_4: v_65.f_4, f_5: v_65.f_5, f_6: v_65.f_6, f_7: v_65.f_7, f_8: v_65.f_8, f_9: v_65.f_9, f_10: v_65.f_10, f_11: v_65.f_11, f_12: t_79, f_13: v_65.f_13 };
r_81 = k_std_map_insert_73906b2b_u(t_66, t_58.f_0, t_59.f_0, t_80);
return r_81;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o2(mut t_132: Tstrata_kernel_segments_SegmentTables, mut v_137: Tstrata_kernel_segments_Batch) -> Tstrata_kernel_segments_SegmentTables {
let mut t_138: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_139: u8;
let mut r_146: Tstd_Map_7d548e85;
let mut r_155: Tstrata_kernel_segments_SegmentTables;
t_138 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_139 = k_std_map_has_414f7b2e_u(t_138, t_132.f_0.clone(), v_137.f_0.clone());
if (t_139) != 0 {
let mut t_140: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_141: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_143: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_144: Arc<String>;
let mut t_145: Tstd_Tuple2_1d799ad8;
t_140 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_141 = k_std_Tuple2_cmp_f6ab4395(t_140);
t_142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_143 = (&*(t_141))(t_142);
t_144 = k_strata_kernel_segments_BatchScope_key_9f4db964(v_137.f_1.clone());
t_145 = Tstd_Tuple2_1d799ad8 { f_0: v_137.f_0.clone(), f_1: t_144 };
r_146 = k_std_map_insert_6f2c3a77_u(t_143, t_132.f_3, t_145, v_137);
} else {
r_146 = t_132.f_3;
}
r_155 = Tstrata_kernel_segments_SegmentTables { f_0: t_132.f_0, f_1: t_132.f_1, f_2: t_132.f_2, f_3: r_146, f_4: t_132.f_4, f_5: t_132.f_5, f_6: t_132.f_6 };
return r_155;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o3(mut t_59: Tstrata_kernel_segments_MembershipChange, mut t_58: Tstrata_kernel_segments_SegmentTables) -> Tstd_Map_f61abbab {
let mut t_82: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_83: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_84: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_85: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_86: Tstd_Tuple2_8b48a8ec;
let mut r_93: Tstd_Map_f61abbab;
t_82 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_83 = k_std_Tuple2_cmp_4dab94eb(t_82);
t_84 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_85 = (&*(t_83))(t_84);
t_86 = Tstd_Tuple2_8b48a8ec { f_0: t_59.f_0, f_1: t_59.f_1 };
r_93 = k_std_map_remove_89fdfbc4_u(t_85, t_58.f_1, t_86);
return r_93;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o4(mut t_59: Tstrata_kernel_segments_MembershipChange, mut t_58: Tstrata_kernel_segments_SegmentTables, mut v_87: Tstrata_kernel_segments_Membership) -> Tstd_Map_f61abbab {
let mut t_88: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_89: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_90: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_91: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_92: Tstd_Tuple2_8b48a8ec;
let mut r_93: Tstd_Map_f61abbab;
t_88 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_89 = k_std_Tuple2_cmp_4dab94eb(t_88);
t_90 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_91 = (&*(t_89))(t_90);
t_92 = Tstd_Tuple2_8b48a8ec { f_0: t_59.f_0, f_1: t_59.f_1 };
r_93 = k_std_map_insert_a0145e2a_u(t_91, t_58.f_1, t_92, v_87);
return r_93;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o5(mut v_99: Tstrata_kernel_segments_Wake, mut t_94: Tstrata_kernel_segments_SegmentTables) -> Tstrata_kernel_segments_SegmentTables {
let mut t_100: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_101: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_102: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_103: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_104: Tstd_Tuple2_8b48a8ec;
let mut t_105: Tstd_Map_e1df743a;
let mut r_114: Tstrata_kernel_segments_SegmentTables;
t_100 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_101 = k_std_Tuple2_cmp_4dab94eb(t_100);
t_102 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_103 = (&*(t_101))(t_102);
t_104 = Tstd_Tuple2_8b48a8ec { f_0: v_99.f_0, f_1: v_99.f_1 };
t_105 = k_std_map_insert_c8027baf_u(t_103, t_94.f_2, t_104, v_99.f_2);
r_114 = Tstrata_kernel_segments_SegmentTables { f_0: t_94.f_0, f_1: t_94.f_1, f_2: t_105, f_3: t_94.f_3, f_4: t_94.f_4, f_5: t_94.f_5, f_6: t_94.f_6 };
return r_114;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o6(mut v_106: Tstrata_types_SegmentId, mut v_107: Tstrata_types_PrincipalId, mut t_94: Tstrata_kernel_segments_SegmentTables) -> Tstrata_kernel_segments_SegmentTables {
let mut t_108: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_109: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_110: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_111: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_112: Tstd_Tuple2_8b48a8ec;
let mut t_113: Tstd_Map_e1df743a;
let mut r_114: Tstrata_kernel_segments_SegmentTables;
t_108 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_109 = k_std_Tuple2_cmp_4dab94eb(t_108);
t_110 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_111 = (&*(t_109))(t_110);
t_112 = Tstd_Tuple2_8b48a8ec { f_0: v_106, f_1: v_107 };
t_113 = k_std_map_remove_ae2d84cd_u(t_111, t_94.f_2, t_112);
r_114 = Tstrata_kernel_segments_SegmentTables { f_0: t_94.f_0, f_1: t_94.f_1, f_2: t_113, f_3: t_94.f_3, f_4: t_94.f_4, f_5: t_94.f_5, f_6: t_94.f_6 };
return r_114;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o7(mut v_147: Tstrata_types_SegmentId, mut v_148: Arc<String>, mut t_132: Tstrata_kernel_segments_SegmentTables) -> Tstrata_kernel_segments_SegmentTables {
let mut t_149: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_150: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>;
let mut t_151: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_152: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>;
let mut t_153: Tstd_Tuple2_1d799ad8;
let mut t_154: Tstd_Map_7d548e85;
let mut r_155: Tstrata_kernel_segments_SegmentTables;
t_149 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_150 = k_std_Tuple2_cmp_f6ab4395(t_149);
t_151 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_152 = (&*(t_150))(t_151);
t_153 = Tstd_Tuple2_1d799ad8 { f_0: v_147, f_1: v_148 };
t_154 = k_std_map_remove_1b464019_u(t_152, t_132.f_3, t_153);
r_155 = Tstrata_kernel_segments_SegmentTables { f_0: t_132.f_0, f_1: t_132.f_1, f_2: t_132.f_2, f_3: t_154, f_4: t_132.f_4, f_5: t_132.f_5, f_6: t_132.f_6 };
return r_155;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o8(mut t_164: Tstd_Tuple2_34d9bee5, mut v_170: Tstrata_kernel_segments_Segment, mut t_163: Tstrata_kernel_segments_SegmentTables) -> Tstd_Map_4e3826ac {
let mut t_171: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_172: Tstd_Option_b2614e51;
let mut t_173: Tstrata_kernel_segments_Segment;
let mut r_174: Tstd_Map_4e3826ac;
t_171 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_172 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_164.f_1)) };
t_173 = Tstrata_kernel_segments_Segment { f_0: v_170.f_0, f_1: v_170.f_1, f_2: v_170.f_2, f_3: v_170.f_3, f_4: v_170.f_4, f_5: v_170.f_5, f_6: v_170.f_6, f_7: v_170.f_7, f_8: v_170.f_8, f_9: v_170.f_9, f_10: v_170.f_10, f_11: v_170.f_11, f_12: v_170.f_12, f_13: t_172 };
r_174 = k_std_map_insert_73906b2b_u(t_171, t_163.f_0, t_164.f_0, t_173);
return r_174;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_o9(mut t_176: Tstrata_kernel_segments_SegmentTables, mut v_177: Tstd_Tuple2_e9b2764b) -> u64 {
let mut t_178: u8;
let mut r_179: u64;
let mut r_180: u64;
t_178 = (((t_176.f_6.clone()) < (v_177.f_1.clone())) as u8);
if (t_178) != 0 {
r_179 = v_177.f_1;
} else {
r_179 = t_176.f_6;
}
r_180 = r_179;
return r_180;
}

pub fn k_strata_kernel_segments_SegmentTables_cat_670e44e8(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return k_std_map_values_488a60e1(a0.f_0);
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstrata_types_Result_8b9d1c78 { k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78>) };
}

fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34__nm_init() -> Tstrata_types_Result_8b9d1c78 {
return Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34() -> Tstrata_types_Result_8b9d1c78 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34, k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
let mut t_2: Arc<Vec<Tstd_Tuple2_c648422f>>;
let mut t_3: Tstd_Option_e5ee5a06;
let mut t_4: Tstd_Option_e5ee5a06;
let mut t_6: u64;
let mut t_7: u64;
let mut x_31: Tstd_Option_e5ee5a06;
let mut r_161: Tstrata_types_Result_8b9d1c78;
t_2 = k_std_map_entries_3845c0df(a0.f_0.clone());
t_3 = __nm_cc995f67edd365aa2();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_5: Tstd_Tuple2_c648422f;
let mut r_30: Tstd_Option_e5ee5a06;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_30 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o0(cp_1.clone(), t_5);
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_29: Tstrata_kernel_segments_WriteConflict;
v_29 = __f0;
r_30 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_30;
t_6 = (t_6).wrapping_add(1u64);
}
x_31 = t_4;
{ let __nm_s = x_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_161 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o1(a0, cp_1);
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_160: Tstrata_kernel_segments_WriteConflict;
v_160 = __f0;
r_161 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_160)) };
}
_ => {
__nm_trap();
}
}
}
return r_161;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut t_5: Tstd_Tuple2_c648422f) -> Tstd_Option_e5ee5a06 {
let mut t_9: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_10: Tstd_Option_156801cc;
let mut r_12: Tstd_Option_dc91a3d8;
let mut x_13: Tstd_Option_dc91a3d8;
let mut t_14: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>;
let mut t_15: u8;
let mut r_28: Tstd_Option_e5ee5a06;
let mut r_30: Tstd_Option_e5ee5a06;
t_9 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_8ed3a841_u(t_9, cp_1.f_0, t_5.f_0.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_12 = __nm_c80391f55008301ea();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_11: Tstrata_kernel_segments_Segment;
v_11 = __f0;
r_12 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_11.f_4)) };
}
_ => {
__nm_trap();
}
}
}
x_13 = r_12;
t_14 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> u8> { k_std_eq_u64_3c6fe15f(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>) };
t_15 = k_std_Option_eq_9945b480_u(t_14, x_13.clone(), t_5.f_1.clone());
if (t_15) != 0 {
r_28 = __nm_cc995f67edd365aa2();
} else {
let mut t_16: Tstrata_types_Uuid;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Tstrata_kernel_segments_WriteConflict;
t_16 = t_5.f_0.f_0;
t_17 = k_strata_kernel_debug_types_Uuid_92683a93(t_16);
t_18 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_c8c442a3_u(t_18, x_13);
t_20 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_21 = k_strata_kernel_debug_option_c8c442a3_u(t_20, t_5.f_1);
t_22 = __nm_cat(__nm_t4a35164f25ac9066(), &*{t_21});
t_23 = __nm_cat(t_19, &*{t_22});
t_24 = __nm_cat(__nm_tcb4133389033c370(), &*{t_23});
t_25 = __nm_cat(t_17, &*{t_24});
t_26 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{t_25});
t_27 = Tstrata_kernel_segments_WriteConflict { f_0: t_26 };
r_28 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_27)) };
}
r_30 = r_28;
return r_30;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o1(mut a0: Tstrata_kernel_segments_SegmentWrite, mut cp_1: Tstrata_kernel_segments_SegmentTables) -> Tstrata_types_Result_8b9d1c78 {
let mut t_32: Tstd_Option_e5ee5a06;
let mut t_33: Tstd_Option_e5ee5a06;
let mut t_35: u64;
let mut t_36: u64;
let mut x_57: Tstd_Option_e5ee5a06;
let mut r_159: Tstrata_types_Result_8b9d1c78;
let mut r_161: Tstrata_types_Result_8b9d1c78;
t_32 = __nm_cc995f67edd365aa2();
t_33 = t_32;
t_35 = 0u64;
t_36 = (a0.f_5.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_34: Tstrata_kernel_segments_MembershipChange;
let mut r_56: Tstd_Option_e5ee5a06;
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = a0.f_5[__nm_ix(t_35)].clone();
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_56 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o2(t_34, cp_1.clone());
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_55: Tstrata_kernel_segments_WriteConflict;
v_55 = __f0;
r_56 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_55)) };
}
_ => {
__nm_trap();
}
}
}
t_33 = r_56;
t_35 = (t_35).wrapping_add(1u64);
}
x_57 = t_33;
{ let __nm_s = x_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_159 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o3(a0, cp_1);
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_158: Tstrata_kernel_segments_WriteConflict;
v_158 = __f0;
r_159 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_158)) };
}
_ => {
__nm_trap();
}
}
}
r_161 = r_159;
return r_161;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o2(mut t_34: Tstrata_kernel_segments_MembershipChange, mut cp_1: Tstrata_kernel_segments_SegmentTables) -> Tstd_Option_e5ee5a06 {
let mut x_38: Tstd_Tuple2_8b48a8ec;
let mut t_39: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_41: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_43: Tstd_Option_083e88ae;
let mut t_44: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>;
let mut t_45: u8;
let mut r_54: Tstd_Option_e5ee5a06;
let mut r_56: Tstd_Option_e5ee5a06;
x_38 = Tstd_Tuple2_8b48a8ec { f_0: t_34.f_0.clone(), f_1: t_34.f_1.clone() };
t_39 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_40 = k_std_Tuple2_cmp_4dab94eb(t_39);
t_41 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_42 = (&*(t_40))(t_41);
x_43 = k_std_map_get_3c6714a7_u(t_42, cp_1.f_1, x_38);
t_44 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_45 = k_std_Option_eq_730f7d7b_u(t_44, x_43, t_34.f_2);
if (t_45) != 0 {
r_54 = __nm_cc995f67edd365aa2();
} else {
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Uuid;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Tstrata_kernel_segments_WriteConflict;
t_46 = t_34.f_1.f_0;
t_47 = t_34.f_0.f_0;
t_48 = k_strata_kernel_debug_types_Uuid_92683a93(t_47);
t_49 = __nm_cat(t_48, &*{" changed since it was read"});
t_50 = __nm_cat(__nm_tf733874387632d22(), &*{t_49});
t_51 = __nm_cat(t_46, &*{t_50});
t_52 = __nm_cat(__nm_te956c325725574be(), &*{t_51});
t_53 = Tstrata_kernel_segments_WriteConflict { f_0: t_52 };
r_54 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_53)) };
}
r_56 = r_54;
return r_56;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o3(mut a0: Tstrata_kernel_segments_SegmentWrite, mut cp_1: Tstrata_kernel_segments_SegmentTables) -> Tstrata_types_Result_8b9d1c78 {
let mut r_157: Tstrata_types_Result_8b9d1c78;
let mut r_159: Tstrata_types_Result_8b9d1c78;
{ let __nm_s = a0.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_157 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o4(a0, cp_1);
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
let mut v_102: Tstd_Tuple2_e9b2764b;
v_102 = __f0.clone();
r_157 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o5(cp_1, v_102, a0);
}
_ => {
__nm_trap();
}
}
}
r_159 = r_157;
return r_159;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o4(mut a0: Tstrata_kernel_segments_SegmentWrite, mut cp_1: Tstrata_kernel_segments_SegmentTables) -> Tstrata_types_Result_8b9d1c78 {
let mut t_58: Tstd_Option_e5ee5a06;
let mut t_59: Tstd_Option_e5ee5a06;
let mut t_61: u64;
let mut t_62: u64;
let mut x_99: Tstd_Option_e5ee5a06;
let mut r_101: Tstrata_types_Result_8b9d1c78;
let mut r_157: Tstrata_types_Result_8b9d1c78;
t_58 = __nm_cc995f67edd365aa2();
t_59 = t_58;
t_61 = 0u64;
t_62 = (a0.f_1.len() as u64);
'l_L_63: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_60: Tstrata_kernel_segments_Seen;
let mut r_98: Tstd_Option_e5ee5a06;
if ((((t_61) >= (t_62)) as u8)) != 0 {
break 'l_L_63;
} else {
}
t_60 = a0.f_1[__nm_ix(t_61)].clone();
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
let mut x_64: Tstd_Tuple2_8b48a8ec;
let mut t_65: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_66: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_67: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_68: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_69: Tstd_Option_083e88ae;
let mut t_70: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_71: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_72: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_73: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_74: Tstd_Option_b2614e51;
let mut t_75: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>;
let mut t_76: u8;
let mut r_96: Tstd_Option_e5ee5a06;
x_64 = Tstd_Tuple2_8b48a8ec { f_0: t_60.f_0.clone(), f_1: t_60.f_1.clone() };
t_65 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_66 = k_std_Tuple2_cmp_4dab94eb(t_65);
t_67 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_68 = (&*(t_66))(t_67);
x_69 = k_std_map_get_3c6714a7_u(t_68, cp_1.f_1.clone(), x_64.clone());
t_70 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_71 = k_std_Tuple2_cmp_4dab94eb(t_70);
t_72 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_73 = (&*(t_71))(t_72);
x_74 = k_std_map_get_ddb72bdb_u(t_73, cp_1.f_2.clone(), x_64);
t_75 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_76 = k_std_Option_eq_730f7d7b_u(t_75, x_69, t_60.f_2);
if (t_76) != 0 {
let mut t_77: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>;
let mut t_78: u8;
let mut r_87: Tstd_Option_e5ee5a06;
t_77 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_78 = k_std_Option_eq_39d8a494_u(t_77, x_74, t_60.f_3);
if (t_78) != 0 {
r_87 = __nm_cc995f67edd365aa2();
} else {
let mut t_79: Arc<String>;
let mut t_80: Tstrata_types_Uuid;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Tstrata_kernel_segments_WriteConflict;
t_79 = t_60.f_1.f_0;
t_80 = t_60.f_0.f_0;
t_81 = k_strata_kernel_debug_types_Uuid_92683a93(t_80);
t_82 = __nm_cat(t_81, &*{" changed since they were read"});
t_83 = __nm_cat(__nm_tf733874387632d22(), &*{t_82});
t_84 = __nm_cat(t_79, &*{t_83});
t_85 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_84});
t_86 = Tstrata_kernel_segments_WriteConflict { f_0: t_85 };
r_87 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_86)) };
}
r_96 = r_87;
} else {
let mut t_88: Arc<String>;
let mut t_89: Tstrata_types_Uuid;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_kernel_segments_WriteConflict;
t_88 = t_60.f_1.f_0;
t_89 = t_60.f_0.f_0;
t_90 = k_strata_kernel_debug_types_Uuid_92683a93(t_89);
t_91 = __nm_cat(t_90, &*{" changed since they were read"});
t_92 = __nm_cat(__nm_tf733874387632d22(), &*{t_91});
t_93 = __nm_cat(t_88, &*{t_92});
t_94 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_93});
t_95 = Tstrata_kernel_segments_WriteConflict { f_0: t_94 };
r_96 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_95)) };
}
r_98 = r_96;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_97: Tstrata_kernel_segments_WriteConflict;
v_97 = __f0;
r_98 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_97)) };
}
_ => {
__nm_trap();
}
}
}
t_59 = r_98;
t_61 = (t_61).wrapping_add(1u64);
}
x_99 = t_59;
{ let __nm_s = x_99;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_101 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34();
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_100: Tstrata_kernel_segments_WriteConflict;
v_100 = __f0;
r_101 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_100)) };
}
_ => {
__nm_trap();
}
}
}
r_157 = r_101;
return r_157;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0_o5(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut v_102: Tstd_Tuple2_e9b2764b, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
let mut t_103: u8;
let mut r_156: Tstrata_types_Result_8b9d1c78;
let mut r_157: Tstrata_types_Result_8b9d1c78;
t_103 = (((cp_1.f_6.clone()) == (v_102.f_0.clone())) as u8);
if (t_103) != 0 {
let mut t_104: Tstd_Option_e5ee5a06;
let mut t_105: Tstd_Option_e5ee5a06;
let mut t_107: u64;
let mut t_108: u64;
let mut x_145: Tstd_Option_e5ee5a06;
let mut r_147: Tstrata_types_Result_8b9d1c78;
t_104 = __nm_cc995f67edd365aa2();
t_105 = t_104;
t_107 = 0u64;
t_108 = (a0.f_1.len() as u64);
'l_L_109: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_106: Tstrata_kernel_segments_Seen;
let mut r_144: Tstd_Option_e5ee5a06;
if ((((t_107) >= (t_108)) as u8)) != 0 {
break 'l_L_109;
} else {
}
t_106 = a0.f_1[__nm_ix(t_107)].clone();
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
let mut x_110: Tstd_Tuple2_8b48a8ec;
let mut t_111: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_112: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_113: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_114: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_115: Tstd_Option_083e88ae;
let mut t_116: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_117: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_118: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_119: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_120: Tstd_Option_b2614e51;
let mut t_121: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>;
let mut t_122: u8;
let mut r_142: Tstd_Option_e5ee5a06;
x_110 = Tstd_Tuple2_8b48a8ec { f_0: t_106.f_0.clone(), f_1: t_106.f_1.clone() };
t_111 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_112 = k_std_Tuple2_cmp_4dab94eb(t_111);
t_113 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_114 = (&*(t_112))(t_113);
x_115 = k_std_map_get_3c6714a7_u(t_114, cp_1.f_1.clone(), x_110.clone());
t_116 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_117 = k_std_Tuple2_cmp_4dab94eb(t_116);
t_118 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_119 = (&*(t_117))(t_118);
x_120 = k_std_map_get_ddb72bdb_u(t_119, cp_1.f_2.clone(), x_110);
t_121 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_122 = k_std_Option_eq_730f7d7b_u(t_121, x_115, t_106.f_2);
if (t_122) != 0 {
let mut t_123: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>;
let mut t_124: u8;
let mut r_133: Tstd_Option_e5ee5a06;
t_123 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_124 = k_std_Option_eq_39d8a494_u(t_123, x_120, t_106.f_3);
if (t_124) != 0 {
r_133 = __nm_cc995f67edd365aa2();
} else {
let mut t_125: Arc<String>;
let mut t_126: Tstrata_types_Uuid;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Tstrata_kernel_segments_WriteConflict;
t_125 = t_106.f_1.f_0;
t_126 = t_106.f_0.f_0;
t_127 = k_strata_kernel_debug_types_Uuid_92683a93(t_126);
t_128 = __nm_cat(t_127, &*{" changed since they were read"});
t_129 = __nm_cat(__nm_tf733874387632d22(), &*{t_128});
t_130 = __nm_cat(t_125, &*{t_129});
t_131 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_130});
t_132 = Tstrata_kernel_segments_WriteConflict { f_0: t_131 };
r_133 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_132)) };
}
r_142 = r_133;
} else {
let mut t_134: Arc<String>;
let mut t_135: Tstrata_types_Uuid;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Tstrata_kernel_segments_WriteConflict;
t_134 = t_106.f_1.f_0;
t_135 = t_106.f_0.f_0;
t_136 = k_strata_kernel_debug_types_Uuid_92683a93(t_135);
t_137 = __nm_cat(t_136, &*{" changed since they were read"});
t_138 = __nm_cat(__nm_tf733874387632d22(), &*{t_137});
t_139 = __nm_cat(t_134, &*{t_138});
t_140 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_139});
t_141 = Tstrata_kernel_segments_WriteConflict { f_0: t_140 };
r_142 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_141)) };
}
r_144 = r_142;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_143: Tstrata_kernel_segments_WriteConflict;
v_143 = __f0;
r_144 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
t_105 = r_144;
t_107 = (t_107).wrapping_add(1u64);
}
x_145 = t_105;
{ let __nm_s = x_145;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_147 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34();
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_146: Tstrata_kernel_segments_WriteConflict;
v_146 = __f0;
r_147 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_146)) };
}
_ => {
__nm_trap();
}
}
}
r_156 = r_147;
} else {
let mut t_148: Big;
let mut t_149: Arc<String>;
let mut t_150: Big;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Arc<String>;
let mut t_155: Tstrata_kernel_segments_WriteConflict;
t_148 = __nm_bofu(((cp_1.f_6) as u128));
t_149 = __nm_bdec(t_148);
t_150 = __nm_bofu(((v_102.f_0) as u128));
t_151 = __nm_bdec(t_150);
t_152 = __nm_cat(__nm_t4a35164f25ac9066(), &*{t_151});
t_153 = __nm_cat(t_149, &*{t_152});
t_154 = __nm_cat(__nm_t4b1b8b6478abffc0(), &*{t_153});
t_155 = Tstrata_kernel_segments_WriteConflict { f_0: t_154 };
r_156 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(t_155)) };
}
r_157 = r_156;
return r_157;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
let mut t_0: Arc<Vec<Tstd_Tuple2_c648422f>>;
let mut t_1: Tstd_Option_e5ee5a06;
let mut t_2: Tstd_Option_e5ee5a06;
let mut t_4: u64;
let mut t_5: u64;
let mut x_29: Tstd_Option_e5ee5a06;
let mut r_159: Tstrata_types_Result_8b9d1c78;
t_0 = k_std_map_entries_3845c0df(a1.f_0.clone());
t_1 = __nm_cc995f67edd365aa2();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_3: Tstd_Tuple2_c648422f;
let mut r_28: Tstd_Option_e5ee5a06;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_28 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o0(a0.clone(), t_3);
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_27: Tstrata_kernel_segments_WriteConflict;
v_27 = __f0;
r_28 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_28;
t_4 = (t_4).wrapping_add(1u64);
}
x_29 = t_2;
{ let __nm_s = x_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_159 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o1(a1, a0);
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_158: Tstrata_kernel_segments_WriteConflict;
v_158 = __f0;
r_159 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_158)) };
}
_ => {
__nm_trap();
}
}
}
return r_159;
}

fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5__nm_init() -> Tstrata_types_Result_8b9d1c78 {
return Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5() -> Tstrata_types_Result_8b9d1c78 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5, k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o0(mut a0: Tstrata_kernel_segments_SegmentTables, mut t_3: Tstd_Tuple2_c648422f) -> Tstd_Option_e5ee5a06 {
let mut t_7: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_8: Tstd_Option_156801cc;
let mut r_10: Tstd_Option_dc91a3d8;
let mut x_11: Tstd_Option_dc91a3d8;
let mut t_12: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>;
let mut t_13: u8;
let mut r_26: Tstd_Option_e5ee5a06;
let mut r_28: Tstd_Option_e5ee5a06;
t_7 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_8ed3a841_u(t_7, a0.f_0, t_3.f_0.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_10 = __nm_c80391f55008301ea();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_9: Tstrata_kernel_segments_Segment;
v_9 = __f0;
r_10 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_9.f_4)) };
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
t_12 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> u8> { k_std_eq_u64_3c6fe15f(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>) };
t_13 = k_std_Option_eq_9945b480_u(t_12, x_11.clone(), t_3.f_1.clone());
if (t_13) != 0 {
r_26 = __nm_cc995f67edd365aa2();
} else {
let mut t_14: Tstrata_types_Uuid;
let mut t_15: Arc<String>;
let mut t_16: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(u64) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Arc<String>;
let mut t_25: Tstrata_kernel_segments_WriteConflict;
t_14 = t_3.f_0.f_0;
t_15 = k_strata_kernel_debug_types_Uuid_92683a93(t_14);
t_16 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_17 = k_strata_kernel_debug_option_c8c442a3_u(t_16, x_11);
t_18 = { (Arc::new(move |_a0: u64| -> Arc<String> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<String>>) };
t_19 = k_strata_kernel_debug_option_c8c442a3_u(t_18, t_3.f_1);
t_20 = __nm_cat(__nm_t4a35164f25ac9066(), &*{t_19});
t_21 = __nm_cat(t_17, &*{t_20});
t_22 = __nm_cat(__nm_tcb4133389033c370(), &*{t_21});
t_23 = __nm_cat(t_15, &*{t_22});
t_24 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{t_23});
t_25 = Tstrata_kernel_segments_WriteConflict { f_0: t_24 };
r_26 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_25)) };
}
r_28 = r_26;
return r_28;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o1(mut a1: Tstrata_kernel_segments_SegmentWrite, mut a0: Tstrata_kernel_segments_SegmentTables) -> Tstrata_types_Result_8b9d1c78 {
let mut t_30: Tstd_Option_e5ee5a06;
let mut t_31: Tstd_Option_e5ee5a06;
let mut t_33: u64;
let mut t_34: u64;
let mut x_55: Tstd_Option_e5ee5a06;
let mut r_157: Tstrata_types_Result_8b9d1c78;
let mut r_159: Tstrata_types_Result_8b9d1c78;
t_30 = __nm_cc995f67edd365aa2();
t_31 = t_30;
t_33 = 0u64;
t_34 = (a1.f_5.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_32: Tstrata_kernel_segments_MembershipChange;
let mut r_54: Tstd_Option_e5ee5a06;
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = a1.f_5[__nm_ix(t_33)].clone();
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_54 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o2(t_32, a0.clone());
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_53: Tstrata_kernel_segments_WriteConflict;
v_53 = __f0;
r_54 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_53)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = r_54;
t_33 = (t_33).wrapping_add(1u64);
}
x_55 = t_31;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_157 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o3(a1, a0);
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_156: Tstrata_kernel_segments_WriteConflict;
v_156 = __f0;
r_157 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_156)) };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_157;
return r_159;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o2(mut t_32: Tstrata_kernel_segments_MembershipChange, mut a0: Tstrata_kernel_segments_SegmentTables) -> Tstd_Option_e5ee5a06 {
let mut x_36: Tstd_Tuple2_8b48a8ec;
let mut t_37: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_38: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_41: Tstd_Option_083e88ae;
let mut t_42: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>;
let mut t_43: u8;
let mut r_52: Tstd_Option_e5ee5a06;
let mut r_54: Tstd_Option_e5ee5a06;
x_36 = Tstd_Tuple2_8b48a8ec { f_0: t_32.f_0.clone(), f_1: t_32.f_1.clone() };
t_37 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_38 = k_std_Tuple2_cmp_4dab94eb(t_37);
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_40 = (&*(t_38))(t_39);
x_41 = k_std_map_get_3c6714a7_u(t_40, a0.f_1, x_36);
t_42 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_43 = k_std_Option_eq_730f7d7b_u(t_42, x_41, t_32.f_2);
if (t_43) != 0 {
r_52 = __nm_cc995f67edd365aa2();
} else {
let mut t_44: Arc<String>;
let mut t_45: Tstrata_types_Uuid;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstrata_kernel_segments_WriteConflict;
t_44 = t_32.f_1.f_0;
t_45 = t_32.f_0.f_0;
t_46 = k_strata_kernel_debug_types_Uuid_92683a93(t_45);
t_47 = __nm_cat(t_46, &*{" changed since it was read"});
t_48 = __nm_cat(__nm_tf733874387632d22(), &*{t_47});
t_49 = __nm_cat(t_44, &*{t_48});
t_50 = __nm_cat(__nm_te956c325725574be(), &*{t_49});
t_51 = Tstrata_kernel_segments_WriteConflict { f_0: t_50 };
r_52 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_51)) };
}
r_54 = r_52;
return r_54;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o3(mut a1: Tstrata_kernel_segments_SegmentWrite, mut a0: Tstrata_kernel_segments_SegmentTables) -> Tstrata_types_Result_8b9d1c78 {
let mut r_155: Tstrata_types_Result_8b9d1c78;
let mut r_157: Tstrata_types_Result_8b9d1c78;
{ let __nm_s = a1.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_155 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o4(a1, a0);
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
let mut v_100: Tstd_Tuple2_e9b2764b;
v_100 = __f0.clone();
r_155 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o5(a0, v_100, a1);
}
_ => {
__nm_trap();
}
}
}
r_157 = r_155;
return r_157;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o4(mut a1: Tstrata_kernel_segments_SegmentWrite, mut a0: Tstrata_kernel_segments_SegmentTables) -> Tstrata_types_Result_8b9d1c78 {
let mut t_56: Tstd_Option_e5ee5a06;
let mut t_57: Tstd_Option_e5ee5a06;
let mut t_59: u64;
let mut t_60: u64;
let mut x_97: Tstd_Option_e5ee5a06;
let mut r_99: Tstrata_types_Result_8b9d1c78;
let mut r_155: Tstrata_types_Result_8b9d1c78;
t_56 = __nm_cc995f67edd365aa2();
t_57 = t_56;
t_59 = 0u64;
t_60 = (a1.f_1.len() as u64);
'l_L_61: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_58: Tstrata_kernel_segments_Seen;
let mut r_96: Tstd_Option_e5ee5a06;
if ((((t_59) >= (t_60)) as u8)) != 0 {
break 'l_L_61;
} else {
}
t_58 = a1.f_1[__nm_ix(t_59)].clone();
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
let mut x_62: Tstd_Tuple2_8b48a8ec;
let mut t_63: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_64: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_65: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_66: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_67: Tstd_Option_083e88ae;
let mut t_68: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_69: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_70: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_71: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_72: Tstd_Option_b2614e51;
let mut t_73: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>;
let mut t_74: u8;
let mut r_94: Tstd_Option_e5ee5a06;
x_62 = Tstd_Tuple2_8b48a8ec { f_0: t_58.f_0.clone(), f_1: t_58.f_1.clone() };
t_63 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_64 = k_std_Tuple2_cmp_4dab94eb(t_63);
t_65 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_66 = (&*(t_64))(t_65);
x_67 = k_std_map_get_3c6714a7_u(t_66, a0.f_1.clone(), x_62.clone());
t_68 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_69 = k_std_Tuple2_cmp_4dab94eb(t_68);
t_70 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_71 = (&*(t_69))(t_70);
x_72 = k_std_map_get_ddb72bdb_u(t_71, a0.f_2.clone(), x_62);
t_73 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_74 = k_std_Option_eq_730f7d7b_u(t_73, x_67, t_58.f_2);
if (t_74) != 0 {
let mut t_75: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>;
let mut t_76: u8;
let mut r_85: Tstd_Option_e5ee5a06;
t_75 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_76 = k_std_Option_eq_39d8a494_u(t_75, x_72, t_58.f_3);
if (t_76) != 0 {
r_85 = __nm_cc995f67edd365aa2();
} else {
let mut t_77: Arc<String>;
let mut t_78: Tstrata_types_Uuid;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_kernel_segments_WriteConflict;
t_77 = t_58.f_1.f_0;
t_78 = t_58.f_0.f_0;
t_79 = k_strata_kernel_debug_types_Uuid_92683a93(t_78);
t_80 = __nm_cat(t_79, &*{" changed since they were read"});
t_81 = __nm_cat(__nm_tf733874387632d22(), &*{t_80});
t_82 = __nm_cat(t_77, &*{t_81});
t_83 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_82});
t_84 = Tstrata_kernel_segments_WriteConflict { f_0: t_83 };
r_85 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_84)) };
}
r_94 = r_85;
} else {
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_Uuid;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut t_91: Arc<String>;
let mut t_92: Arc<String>;
let mut t_93: Tstrata_kernel_segments_WriteConflict;
t_86 = t_58.f_1.f_0;
t_87 = t_58.f_0.f_0;
t_88 = k_strata_kernel_debug_types_Uuid_92683a93(t_87);
t_89 = __nm_cat(t_88, &*{" changed since they were read"});
t_90 = __nm_cat(__nm_tf733874387632d22(), &*{t_89});
t_91 = __nm_cat(t_86, &*{t_90});
t_92 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_91});
t_93 = Tstrata_kernel_segments_WriteConflict { f_0: t_92 };
r_94 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_93)) };
}
r_96 = r_94;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_95: Tstrata_kernel_segments_WriteConflict;
v_95 = __f0;
r_96 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_95)) };
}
_ => {
__nm_trap();
}
}
}
t_57 = r_96;
t_59 = (t_59).wrapping_add(1u64);
}
x_97 = t_57;
{ let __nm_s = x_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_99 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5();
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_98: Tstrata_kernel_segments_WriteConflict;
v_98 = __f0;
r_99 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_98)) };
}
_ => {
__nm_trap();
}
}
}
r_155 = r_99;
return r_155;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_o5(mut a0: Tstrata_kernel_segments_SegmentTables, mut v_100: Tstd_Tuple2_e9b2764b, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
let mut t_101: u8;
let mut r_154: Tstrata_types_Result_8b9d1c78;
let mut r_155: Tstrata_types_Result_8b9d1c78;
t_101 = (((a0.f_6.clone()) == (v_100.f_0.clone())) as u8);
if (t_101) != 0 {
let mut t_102: Tstd_Option_e5ee5a06;
let mut t_103: Tstd_Option_e5ee5a06;
let mut t_105: u64;
let mut t_106: u64;
let mut x_143: Tstd_Option_e5ee5a06;
let mut r_145: Tstrata_types_Result_8b9d1c78;
t_102 = __nm_cc995f67edd365aa2();
t_103 = t_102;
t_105 = 0u64;
t_106 = (a1.f_1.len() as u64);
'l_L_107: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
let mut t_104: Tstrata_kernel_segments_Seen;
let mut r_142: Tstd_Option_e5ee5a06;
if ((((t_105) >= (t_106)) as u8)) != 0 {
break 'l_L_107;
} else {
}
t_104 = a1.f_1[__nm_ix(t_105)].clone();
{ let __nm_s = t_103;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
let mut x_108: Tstd_Tuple2_8b48a8ec;
let mut t_109: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_110: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_111: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_112: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_113: Tstd_Option_083e88ae;
let mut t_114: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_115: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_116: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_117: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_118: Tstd_Option_b2614e51;
let mut t_119: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>;
let mut t_120: u8;
let mut r_140: Tstd_Option_e5ee5a06;
x_108 = Tstd_Tuple2_8b48a8ec { f_0: t_104.f_0.clone(), f_1: t_104.f_1.clone() };
t_109 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_110 = k_std_Tuple2_cmp_4dab94eb(t_109);
t_111 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_112 = (&*(t_110))(t_111);
x_113 = k_std_map_get_3c6714a7_u(t_112, a0.f_1.clone(), x_108.clone());
t_114 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_115 = k_std_Tuple2_cmp_4dab94eb(t_114);
t_116 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_117 = (&*(t_115))(t_116);
x_118 = k_std_map_get_ddb72bdb_u(t_117, a0.f_2.clone(), x_108);
t_119 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_120 = k_std_Option_eq_730f7d7b_u(t_119, x_113, t_104.f_2);
if (t_120) != 0 {
let mut t_121: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>;
let mut t_122: u8;
let mut r_131: Tstd_Option_e5ee5a06;
t_121 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_122 = k_std_Option_eq_39d8a494_u(t_121, x_118, t_104.f_3);
if (t_122) != 0 {
r_131 = __nm_cc995f67edd365aa2();
} else {
let mut t_123: Arc<String>;
let mut t_124: Tstrata_types_Uuid;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Tstrata_kernel_segments_WriteConflict;
t_123 = t_104.f_1.f_0;
t_124 = t_104.f_0.f_0;
t_125 = k_strata_kernel_debug_types_Uuid_92683a93(t_124);
t_126 = __nm_cat(t_125, &*{" changed since they were read"});
t_127 = __nm_cat(__nm_tf733874387632d22(), &*{t_126});
t_128 = __nm_cat(t_123, &*{t_127});
t_129 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_128});
t_130 = Tstrata_kernel_segments_WriteConflict { f_0: t_129 };
r_131 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_130)) };
}
r_140 = r_131;
} else {
let mut t_132: Arc<String>;
let mut t_133: Tstrata_types_Uuid;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Tstrata_kernel_segments_WriteConflict;
t_132 = t_104.f_1.f_0;
t_133 = t_104.f_0.f_0;
t_134 = k_strata_kernel_debug_types_Uuid_92683a93(t_133);
t_135 = __nm_cat(t_134, &*{" changed since they were read"});
t_136 = __nm_cat(__nm_tf733874387632d22(), &*{t_135});
t_137 = __nm_cat(t_132, &*{t_136});
t_138 = __nm_cat(__nm_t4b4c0a2adc1ffbc3(), &*{t_137});
t_139 = Tstrata_kernel_segments_WriteConflict { f_0: t_138 };
r_140 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_139)) };
}
r_142 = r_140;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_141: Tstrata_kernel_segments_WriteConflict;
v_141 = __f0;
r_142 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
t_103 = r_142;
t_105 = (t_105).wrapping_add(1u64);
}
x_143 = t_103;
{ let __nm_s = x_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_145 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5();
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
let mut v_144: Tstrata_kernel_segments_WriteConflict;
v_144 = __f0;
r_145 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_144)) };
}
_ => {
__nm_trap();
}
}
}
r_154 = r_145;
} else {
let mut t_146: Big;
let mut t_147: Arc<String>;
let mut t_148: Big;
let mut t_149: Arc<String>;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Tstrata_kernel_segments_WriteConflict;
t_146 = __nm_bofu(((a0.f_6) as u128));
t_147 = __nm_bdec(t_146);
t_148 = __nm_bofu(((v_100.f_0) as u128));
t_149 = __nm_bdec(t_148);
t_150 = __nm_cat(__nm_t4a35164f25ac9066(), &*{t_149});
t_151 = __nm_cat(t_147, &*{t_150});
t_152 = __nm_cat(__nm_t4b1b8b6478abffc0(), &*{t_151});
t_153 = Tstrata_kernel_segments_WriteConflict { f_0: t_152 };
r_154 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(t_153)) };
}
r_155 = r_154;
return r_155;
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>>) };
}

fn k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527__nm_init() -> Arc<Vec<Tstd_Tuple2_1bd63e95>> {
return Arc::new(Vec::<Tstd_Tuple2_1bd63e95>::new());
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527() -> Arc<Vec<Tstd_Tuple2_1bd63e95>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527, k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527__nm_init)) }

fn k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Wake>::new());
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4() -> Arc<Vec<Tstrata_kernel_segments_Wake>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4, k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_0(mut cp_42: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>> {
return { let __c0 = cp_42; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_1(mut cp_40: Tstrata_kernel_segments_SegmentTables, mut cp_41: Tstrata_types_SegmentId, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>> {
return { let __c0 = cp_40; let __c1 = cp_41; let __c2 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstrata_kernel_segments_Wake>> { k_strata_kernel_segments_SegmentTables_due_39d139b2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_l_2(mut cp_3: Tstrata_kernel_segments_SegmentTables, mut cp_16: Tstrata_types_SegmentId, mut cp_18: Tstrata_types_Timestamp, mut a0: Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>;
let mut t_5: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>>;
let mut t_6: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_7: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>;
let mut t_8: Arc<Vec<Tstd_Tuple2_c7fbaf3f>>;
let mut t_9: Arc<Vec<Tstd_Tuple2_1bd63e95>>;
let mut t_10: Arc<Vec<Tstd_Tuple2_1bd63e95>>;
let mut t_12: u64;
let mut t_13: u64;
let mut t_29: Tstd_Map_ea03e5d9;
let mut t_30: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_31: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_32: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_34: u64;
let mut t_35: u64;
t_4 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering> { k_strata_types_Timestamp_cmp_e930263a(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>) };
t_5 = k_std_Tuple2_cmp_96cdc9bb(t_4);
t_6 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_7 = (&*(t_5))(t_6);
t_8 = k_std_map_entries_3d9ce219(cp_3.f_2);
t_9 = k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527();
t_10 = t_9;
t_12 = 0u64;
t_13 = (t_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
let mut t_11: Tstd_Tuple2_c7fbaf3f;
let mut t_15: Tstrata_types_SegmentId;
let mut t_17: u8;
let mut t_19: Tstd_Ordering;
let mut r_20: u8;
let mut t_21: u8;
let mut r_28: Arc<Vec<Tstd_Tuple2_1bd63e95>>;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = t_8[__nm_ix(t_12)].clone();
t_15 = t_11.f_0.f_0.clone();
t_17 = k_strata_types_SegmentId_eq_70eafeff_u(t_15, cp_16.clone());
t_19 = k_strata_types_Timestamp_cmp_e930263a_u(t_11.f_1.clone(), cp_18.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_20 = 0u8;
}
_ => {
r_20 = 1u8;
}
}
}
t_21 = ((t_17) & (r_20));
if (t_21) != 0 {
let mut t_22: Tstrata_types_PrincipalId;
let mut t_23: Tstd_Tuple2_c10e9fdf;
let mut t_24: Tstrata_types_SegmentId;
let mut t_25: Tstrata_types_PrincipalId;
let mut t_26: Tstrata_kernel_segments_Wake;
let mut t_27: Tstd_Tuple2_1bd63e95;
t_22 = t_11.f_0.f_1.clone();
t_23 = Tstd_Tuple2_c10e9fdf { f_0: t_11.f_1.clone(), f_1: t_22 };
t_24 = t_11.f_0.f_0.clone();
t_25 = t_11.f_0.f_1;
t_26 = Tstrata_kernel_segments_Wake { f_0: t_24, f_1: t_25, f_2: t_11.f_1 };
t_27 = Tstd_Tuple2_1bd63e95 { f_0: t_23, f_1: t_26 };
r_28 = { let mut __t = t_10; let __v = t_27; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_28 = t_10;
}
t_10 = r_28;
t_12 = (t_12).wrapping_add(1u64);
}
t_29 = k_std_map_of_entries_25392e16_u(t_7, t_10);
t_30 = k_std_map_values_e28ff545(t_29);
t_31 = k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
let mut t_33: Tstrata_kernel_segments_Wake;
let mut t_37: Big;
let mut t_38: u8;
let mut r_39: Arc<Vec<Tstrata_kernel_segments_Wake>>;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
t_37 = __nm_bofu((((t_32.len() as u64)) as u128));
t_38 = __nm_blt(t_37, a0.clone());
if (t_38) != 0 {
r_39 = { let mut __t = t_32; let __v = t_33; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_39 = t_32;
}
t_32 = r_39;
t_34 = (t_34).wrapping_add(1u64);
}
return t_32;
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_SegmentId, mut a2: Tstrata_types_Timestamp, mut a3: Big) -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
let mut t_0: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>;
let mut t_1: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_3: Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Arc<dyn Fn(Tstd_Tuple2_c10e9fdf) -> Tstd_Ordering>>;
let mut t_4: Arc<Vec<Tstd_Tuple2_c7fbaf3f>>;
let mut t_5: Arc<Vec<Tstd_Tuple2_1bd63e95>>;
let mut t_6: Arc<Vec<Tstd_Tuple2_1bd63e95>>;
let mut t_8: u64;
let mut t_9: u64;
let mut t_23: Tstd_Map_ea03e5d9;
let mut t_24: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_25: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_26: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_28: u64;
let mut t_29: u64;
t_0 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering> { k_strata_types_Timestamp_cmp_e930263a(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Ordering>>) };
t_1 = k_std_Tuple2_cmp_96cdc9bb(t_0);
t_2 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_3 = (&*(t_1))(t_2);
t_4 = k_std_map_entries_3d9ce219(a0.f_2);
t_5 = k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
let mut t_7: Tstd_Tuple2_c7fbaf3f;
let mut t_11: Tstrata_types_SegmentId;
let mut t_12: u8;
let mut t_13: Tstd_Ordering;
let mut r_14: u8;
let mut t_15: u8;
let mut r_22: Arc<Vec<Tstd_Tuple2_1bd63e95>>;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = t_7.f_0.f_0.clone();
t_12 = k_strata_types_SegmentId_eq_70eafeff_u(t_11, a1.clone());
t_13 = k_strata_types_Timestamp_cmp_e930263a_u(t_7.f_1.clone(), a2.clone());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_14 = 0u8;
}
_ => {
r_14 = 1u8;
}
}
}
t_15 = ((t_12) & (r_14));
if (t_15) != 0 {
let mut t_16: Tstrata_types_PrincipalId;
let mut t_17: Tstd_Tuple2_c10e9fdf;
let mut t_18: Tstrata_types_SegmentId;
let mut t_19: Tstrata_types_PrincipalId;
let mut t_20: Tstrata_kernel_segments_Wake;
let mut t_21: Tstd_Tuple2_1bd63e95;
t_16 = t_7.f_0.f_1.clone();
t_17 = Tstd_Tuple2_c10e9fdf { f_0: t_7.f_1.clone(), f_1: t_16 };
t_18 = t_7.f_0.f_0.clone();
t_19 = t_7.f_0.f_1;
t_20 = Tstrata_kernel_segments_Wake { f_0: t_18, f_1: t_19, f_2: t_7.f_1 };
t_21 = Tstd_Tuple2_1bd63e95 { f_0: t_17, f_1: t_20 };
r_22 = { let mut __t = t_6; let __v = t_21; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_22 = t_6;
}
t_6 = r_22;
t_8 = (t_8).wrapping_add(1u64);
}
t_23 = k_std_map_of_entries_25392e16_u(t_3, t_6);
t_24 = k_std_map_values_e28ff545(t_23);
t_25 = k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949();
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.SegmentTables.due");
let mut t_27: Tstrata_kernel_segments_Wake;
let mut t_31: Big;
let mut t_32: u8;
let mut r_33: Arc<Vec<Tstrata_kernel_segments_Wake>>;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_24[__nm_ix(t_28)].clone();
t_31 = __nm_bofu((((t_26.len() as u64)) as u128));
t_32 = __nm_blt(t_31, a3.clone());
if (t_32) != 0 {
r_33 = { let mut __t = t_26; let __v = t_27; __nm_push("strata.kernel.segments.SegmentTables.due", &mut __t, __v); __t };
} else {
r_33 = t_26;
}
t_26 = r_33;
t_28 = (t_28).wrapping_add(1u64);
}
return t_26;
}

fn k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf__nm_init() -> Arc<Vec<Tstd_Tuple2_1bd63e95>> {
return Arc::new(Vec::<Tstd_Tuple2_1bd63e95>::new());
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf() -> Arc<Vec<Tstd_Tuple2_1bd63e95>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf, k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf__nm_init)) }

fn k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Wake>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Wake>::new());
}

pub fn k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949() -> Arc<Vec<Tstrata_kernel_segments_Wake>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949, k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>> { k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>>) };
}

fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54__nm_init() -> Tstd_Tuple2_695b2d58 {
let mut t_0: Big;
let mut t_1: Arc<Vec<Tstd_Tuple2_38149f98>>;
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstd_Tuple2_38149f98>::new());
return Tstd_Tuple2_695b2d58 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54() -> Tstd_Tuple2_695b2d58 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54, k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_0(mut cp_24: Tstrata_kernel_segments_SegmentTables, mut a0: u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>> {
return { let __c0 = cp_24; let __c1 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstd_Tuple2_38149f98>> { k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_1(mut cp_2: Tstrata_kernel_segments_SegmentTables, mut cp_11: u64, mut a0: Big) -> Arc<Vec<Tstd_Tuple2_38149f98>> {
let mut t_3: Tstd_Tuple2_695b2d58;
let mut t_4: Tstd_Tuple2_695b2d58;
let mut t_6: u64;
let mut t_7: u64;
t_3 = k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54();
t_4 = t_3;
t_6 = 0u64;
t_7 = (cp_2.f_5.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.SegmentTables.events_after");
let mut t_5: Tstrata_kernel_segments_SegmentEvent;
let mut t_9: Big;
let mut t_10: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u64;
let mut t_15: u8;
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: u8;
let mut r_23: Arc<Vec<Tstd_Tuple2_38149f98>>;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = cp_2.f_5[__nm_ix(t_6)].clone();
t_9 = Big::S(1i64);
t_10 = __nm_badd(t_4.f_0.clone(), t_9);
t_12 = Big::S(1i64);
t_13 = __nm_badd(t_4.f_0.clone(), t_12);
if (((__nm_blt(t_13.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_13.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*{"u64 out of range"});
} else {
}
t_14 = ((__nm_btos(t_13)) as u64);
t_15 = (((cp_11) < (t_14)) as u8);
t_16 = __nm_bofu((((t_4.f_1.len() as u64)) as u128));
t_17 = __nm_blt(t_16, a0.clone());
t_18 = ((t_15) & (t_17));
if (t_18) != 0 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u64;
let mut t_22: Tstd_Tuple2_38149f98;
t_19 = Big::S(1i64);
t_20 = __nm_badd(t_4.f_0, t_19);
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_20.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*{"u64 out of range"});
} else {
}
t_21 = ((__nm_btos(t_20)) as u64);
t_22 = Tstd_Tuple2_38149f98 { f_0: t_21, f_1: t_5 };
r_23 = { let mut __t = t_4.f_1; let __v = t_22; __nm_push("strata.kernel.segments.SegmentTables.events_after", &mut __t, __v); __t };
} else {
r_23 = t_4.f_1;
}
t_4 = Tstd_Tuple2_695b2d58 { f_0: t_10, f_1: r_23 };
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_1;
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: u64, mut a2: Big) -> Arc<Vec<Tstd_Tuple2_38149f98>> {
let mut t_0: Tstd_Tuple2_695b2d58;
let mut t_1: Tstd_Tuple2_695b2d58;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_5.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segments.SegmentTables.events_after");
let mut t_2: Tstrata_kernel_segments_SegmentEvent;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u64;
let mut t_11: u8;
let mut t_12: Big;
let mut t_13: u8;
let mut t_14: u8;
let mut r_19: Arc<Vec<Tstd_Tuple2_38149f98>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_5[__nm_ix(t_3)].clone();
t_6 = Big::S(1i64);
t_7 = __nm_badd(t_1.f_0.clone(), t_6);
t_8 = Big::S(1i64);
t_9 = __nm_badd(t_1.f_0.clone(), t_8);
if (((__nm_blt(t_9.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_9.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*{"u64 out of range"});
} else {
}
t_10 = ((__nm_btos(t_9)) as u64);
t_11 = (((a1) < (t_10)) as u8);
t_12 = __nm_bofu((((t_1.f_1.len() as u64)) as u128));
t_13 = __nm_blt(t_12, a2.clone());
t_14 = ((t_11) & (t_13));
if (t_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u64;
let mut t_18: Tstd_Tuple2_38149f98;
t_15 = Big::S(1i64);
t_16 = __nm_badd(t_1.f_0, t_15);
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_16.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*{"u64 out of range"});
} else {
}
t_17 = ((__nm_btos(t_16)) as u64);
t_18 = Tstd_Tuple2_38149f98 { f_0: t_17, f_1: t_2 };
r_19 = { let mut __t = t_1.f_1; let __v = t_18; __nm_push("strata.kernel.segments.SegmentTables.events_after", &mut __t, __v); __t };
} else {
r_19 = t_1.f_1;
}
t_1 = Tstd_Tuple2_695b2d58 { f_0: t_7, f_1: r_19 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1.f_1;
}

fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa__nm_init() -> Tstd_Tuple2_695b2d58 {
let mut t_0: Big;
let mut t_1: Arc<Vec<Tstd_Tuple2_38149f98>>;
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstd_Tuple2_38149f98>::new());
return Tstd_Tuple2_695b2d58 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa() -> Tstd_Tuple2_695b2d58 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa, k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<Vec<Tstrata_kernel_segments_Membership>> { k_strata_kernel_segments_SegmentTables_mem_74f366df_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_4: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>;
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Membership>>;
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_SegmentTables_mem_74f366df_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_5 = k_std_map_values_6e76d91f(cp_1.f_1);
return k_std_array_filter_3cda37ee_u(t_4, t_5);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_l_2(mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_3);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_PrincipalId) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_2: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>;
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Membership>>;
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_SegmentTables_mem_74f366df_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_3 = k_std_map_values_6e76d91f(a0.f_1);
return k_std_array_filter_3cda37ee_u(t_2, t_3);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_74f366df_u_l_0(mut cp_1: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_1);
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>>) };
}

fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346() -> Arc<Vec<Tstrata_kernel_segments_Membership>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346, k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_0(mut cp_27: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>> {
return { let __c0 = cp_27; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_1e1b3699| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_1(mut cp_25: Tstrata_kernel_segments_SegmentTables, mut cp_26: Tstrata_types_SegmentId, mut a0: Tstd_Option_1e1b3699) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>> {
return { let __c0 = cp_25; let __c1 = cp_26; let __c2 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstrata_kernel_segments_Membership>> { k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_l_2(mut cp_3: Tstrata_kernel_segments_SegmentTables, mut cp_12: Tstrata_types_SegmentId, mut cp_14: Tstd_Option_1e1b3699, mut a0: Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_4: Arc<Vec<Tstd_Tuple2_e9b0dce8>>;
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_8: u64;
let mut t_9: u64;
t_4 = k_std_map_entries_b132876b(cp_3.f_1);
t_5 = k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.segments.SegmentTables.members_after");
let mut t_7: Tstd_Tuple2_e9b0dce8;
let mut t_11: Tstrata_types_SegmentId;
let mut t_13: u8;
let mut r_19: u8;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut t_23: u8;
let mut r_24: Arc<Vec<Tstrata_kernel_segments_Membership>>;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = t_7.f_0.f_0.clone();
t_13 = k_strata_types_SegmentId_eq_70eafeff_u(t_11, cp_12.clone());
{ let __nm_s = cp_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_19 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_15: Tstrata_types_PrincipalId;
let mut t_16: Tstrata_types_PrincipalId;
let mut t_17: Tstd_Ordering;
let mut r_18: u8;
v_15 = __f0.clone();
t_16 = t_7.f_0.f_1;
t_17 = k_strata_types_PrincipalId_cmp_9022100c_u(t_16, v_15);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_18 = 1u8;
}
_ => {
r_18 = 0u8;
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
t_20 = __nm_bofu((((t_6.len() as u64)) as u128));
t_21 = __nm_blt(t_20, a0.clone());
t_22 = ((r_19) & (t_21));
t_23 = ((t_13) & (t_22));
if (t_23) != 0 {
r_24 = { let mut __t = t_6; let __v = t_7.f_1; __nm_push("strata.kernel.segments.SegmentTables.members_after", &mut __t, __v); __t };
} else {
r_24 = t_6;
}
t_6 = r_24;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_types_SegmentId, mut a2: Tstd_Option_1e1b3699, mut a3: Big) -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
let mut t_0: Arc<Vec<Tstd_Tuple2_e9b0dce8>>;
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_std_map_entries_b132876b(a0.f_1);
t_1 = k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.segments.SegmentTables.members_after");
let mut t_3: Tstd_Tuple2_e9b0dce8;
let mut t_7: Tstrata_types_SegmentId;
let mut t_8: u8;
let mut r_13: u8;
let mut t_14: Big;
let mut t_15: u8;
let mut t_16: u8;
let mut t_17: u8;
let mut r_18: Arc<Vec<Tstrata_kernel_segments_Membership>>;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.f_0.clone();
t_8 = k_strata_types_SegmentId_eq_70eafeff_u(t_7, a1.clone());
{ let __nm_s = a2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_13 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_9: Tstrata_types_PrincipalId;
let mut t_10: Tstrata_types_PrincipalId;
let mut t_11: Tstd_Ordering;
let mut r_12: u8;
v_9 = __f0.clone();
t_10 = t_3.f_0.f_1;
t_11 = k_strata_types_PrincipalId_cmp_9022100c_u(t_10, v_9);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_12 = 1u8;
}
_ => {
r_12 = 0u8;
}
}
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
t_14 = __nm_bofu((((t_2.len() as u64)) as u128));
t_15 = __nm_blt(t_14, a3.clone());
t_16 = ((r_13) & (t_15));
t_17 = ((t_8) & (t_16));
if (t_17) != 0 {
r_18 = { let mut __t = t_2; let __v = t_3.f_1; __nm_push("strata.kernel.segments.SegmentTables.members_after", &mut __t, __v); __t };
} else {
r_18 = t_2;
}
t_2 = r_18;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Membership>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Membership>::new());
}

pub fn k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90() -> Arc<Vec<Tstrata_kernel_segments_Membership>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90, k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90__nm_init)) }

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_8b48a8ec>>| -> Tstrata_kernel_segments_Rows { k_strata_kernel_segments_SegmentTables_row_862ec45c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows>) };
}

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows {
let mut t_2: Tstd_Set_f609819e;
let mut t_3: Tstd_Map_f61abbab;
let mut t_4: Tstd_Map_e1df743a;
let mut t_5: Tstd_Set_129b97bf;
let mut t_6: Tstrata_kernel_segments_Rows;
let mut t_7: Tstrata_kernel_segments_Rows;
let mut t_9: u64;
let mut t_10: u64;
t_2 = k_std_set_empty_dfc58152();
t_3 = k_std_map_empty_a91645f9();
t_4 = k_std_map_empty_b0a92980();
t_5 = k_std_set_empty_f826041f();
t_6 = Tstrata_kernel_segments_Rows { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.SegmentTables.rows");
let mut t_8: Tstd_Tuple2_8b48a8ec;
let mut t_12: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_16: Tstd_Set_f609819e;
let mut t_17: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_18: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_21: Tstd_Option_083e88ae;
let mut r_27: Tstd_Map_f61abbab;
let mut t_28: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_29: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_31: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_32: Tstd_Option_b2614e51;
let mut r_38: Tstd_Map_e1df743a;
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_40: u8;
let mut r_42: Tstd_Set_129b97bf;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_13 = k_std_Tuple2_cmp_4dab94eb(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_15 = (&*(t_13))(t_14);
t_16 = k_std_set_insert_0b86739c_u(t_15, t_7.f_0, t_8.clone());
t_17 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_18 = k_std_Tuple2_cmp_4dab94eb(t_17);
t_19 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_20 = (&*(t_18))(t_19);
t_21 = k_std_map_get_3c6714a7_u(t_20, cp_1.f_1.clone(), t_8.clone());
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
r_27 = t_7.f_1;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut v_22: Tstrata_kernel_segments_Membership;
let mut t_23: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_26: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_24 = k_std_Tuple2_cmp_4dab94eb(t_23);
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_26 = (&*(t_24))(t_25);
r_27 = k_std_map_insert_a0145e2a_u(t_26, t_7.f_1, t_8.clone(), v_22);
}
_ => {
__nm_trap();
}
}
}
t_28 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_29 = k_std_Tuple2_cmp_4dab94eb(t_28);
t_30 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_31 = (&*(t_29))(t_30);
t_32 = k_std_map_get_ddb72bdb_u(t_31, cp_1.f_2.clone(), t_8.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_38 = t_7.f_2;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_33: Tstrata_types_Timestamp;
let mut t_34: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_36: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
v_33 = __f0;
t_34 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_35 = k_std_Tuple2_cmp_4dab94eb(t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_37 = (&*(t_35))(t_36);
r_38 = k_std_map_insert_c8027baf_u(t_37, t_7.f_2, t_8.clone(), v_33);
}
_ => {
__nm_trap();
}
}
}
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_40 = k_std_set_has_f7dc0dff_u(t_39, cp_1.f_4.clone(), t_8.f_1.clone());
if (t_40) != 0 {
let mut t_41: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_41 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_42 = k_std_set_insert_76d61f50_u(t_41, t_7.f_3, t_8.f_1);
} else {
r_42 = t_7.f_3;
}
t_7 = Tstrata_kernel_segments_Rows { f_0: t_16, f_1: r_27, f_2: r_38, f_3: r_42 };
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows {
let mut t_0: Tstd_Set_f609819e;
let mut t_1: Tstd_Map_f61abbab;
let mut t_2: Tstd_Map_e1df743a;
let mut t_3: Tstd_Set_129b97bf;
let mut t_4: Tstrata_kernel_segments_Rows;
let mut t_5: Tstrata_kernel_segments_Rows;
let mut t_7: u64;
let mut t_8: u64;
t_0 = k_std_set_empty_dfc58152();
t_1 = k_std_map_empty_a91645f9();
t_2 = k_std_map_empty_b0a92980();
t_3 = k_std_set_empty_f826041f();
t_4 = Tstrata_kernel_segments_Rows { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3 };
t_5 = t_4;
t_7 = 0u64;
t_8 = (a1.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.SegmentTables.rows");
let mut t_6: Tstd_Tuple2_8b48a8ec;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_14: Tstd_Set_f609819e;
let mut t_15: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_16: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_17: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_18: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_19: Tstd_Option_083e88ae;
let mut r_25: Tstd_Map_f61abbab;
let mut t_26: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_27: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_28: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_29: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_30: Tstd_Option_b2614e51;
let mut r_36: Tstd_Map_e1df743a;
let mut t_37: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_38: u8;
let mut r_40: Tstd_Set_129b97bf;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_11 = k_std_Tuple2_cmp_4dab94eb(t_10);
t_12 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_13 = (&*(t_11))(t_12);
t_14 = k_std_set_insert_0b86739c_u(t_13, t_5.f_0, t_6.clone());
t_15 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_16 = k_std_Tuple2_cmp_4dab94eb(t_15);
t_17 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_18 = (&*(t_16))(t_17);
t_19 = k_std_map_get_3c6714a7_u(t_18, a0.f_1.clone(), t_6.clone());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
r_25 = t_5.f_1;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut v_20: Tstrata_kernel_segments_Membership;
let mut t_21: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_22: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_23: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_22 = k_std_Tuple2_cmp_4dab94eb(t_21);
t_23 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_24 = (&*(t_22))(t_23);
r_25 = k_std_map_insert_a0145e2a_u(t_24, t_5.f_1, t_6.clone(), v_20);
}
_ => {
__nm_trap();
}
}
}
t_26 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_27 = k_std_Tuple2_cmp_4dab94eb(t_26);
t_28 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_29 = (&*(t_27))(t_28);
t_30 = k_std_map_get_ddb72bdb_u(t_29, a0.f_2.clone(), t_6.clone());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_36 = t_5.f_2;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_31: Tstrata_types_Timestamp;
let mut t_32: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_33: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_34: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_33 = k_std_Tuple2_cmp_4dab94eb(t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_35 = (&*(t_33))(t_34);
r_36 = k_std_map_insert_c8027baf_u(t_35, t_5.f_2, t_6.clone(), v_31);
}
_ => {
__nm_trap();
}
}
}
t_37 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_38 = k_std_set_has_f7dc0dff_u(t_37, a0.f_4.clone(), t_6.f_1.clone());
if (t_38) != 0 {
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_40 = k_std_set_insert_76d61f50_u(t_39, t_5.f_3, t_6.f_1);
} else {
r_40 = t_5.f_3;
}
t_5 = Tstrata_kernel_segments_Rows { f_0: t_14, f_1: r_25, f_2: r_36, f_3: r_40 };
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

struct __nm_Ks {
__nm_c80391f55008301ea: std::cell::RefCell<Option<Tstd_Option_dc91a3d8>>,
__nm_cc995f67edd365aa2: std::cell::RefCell<Option<Tstd_Option_e5ee5a06>>,
__nm_t1c3c8f40de219f9f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a35164f25ac9066: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4b1b8b6478abffc0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4b4c0a2adc1ffbc3: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcb4133389033c370: std::cell::RefCell<Option<Arc<String>>>,
__nm_te956c325725574be: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf733874387632d22: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2: std::cell::RefCell<Option<Tstrata_types_Result_8b9d1c78>>,
k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6: std::cell::RefCell<Option<Tstrata_types_Result_8b9d1c78>>,
k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34: std::cell::RefCell<Option<Tstrata_types_Result_8b9d1c78>>,
k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5: std::cell::RefCell<Option<Tstrata_types_Result_8b9d1c78>>,
k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_1bd63e95>>>>,
k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Wake>>>>,
k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_1bd63e95>>>>,
k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Wake>>>>,
k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54: std::cell::RefCell<Option<Tstd_Tuple2_695b2d58>>,
k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa: std::cell::RefCell<Option<Tstd_Tuple2_695b2d58>>,
k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Membership>>>>,
k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Membership>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c80391f55008301ea: std::cell::RefCell::new(None), __nm_cc995f67edd365aa2: std::cell::RefCell::new(None), __nm_t1c3c8f40de219f9f: std::cell::RefCell::new(None), __nm_t4a35164f25ac9066: std::cell::RefCell::new(None), __nm_t4b1b8b6478abffc0: std::cell::RefCell::new(None), __nm_t4b4c0a2adc1ffbc3: std::cell::RefCell::new(None), __nm_tcb4133389033c370: std::cell::RefCell::new(None), __nm_te956c325725574be: std::cell::RefCell::new(None), __nm_tf733874387632d22: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_app_ee9100c2_k098f26b2: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_k32bdb7c6: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_che_8a2f0b22_k28af9a34: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u_k3b8977c5: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_due_39d139b2_k5e9ca527: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_due_39d139b2_kcfa59db4: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k1319dfdf: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_due_39d139b2_u_k82697949: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_eve_0615ee61_k44389f54: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_eve_0615ee61_u_kca9a3afa: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_mem_ccf07813_kcbeb3346: std::cell::RefCell::new(None), k_strata_kernel_segments_SegmentTables_mem_ccf07813_u_kc698ff90: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c80391f55008301ea() -> Tstd_Option_dc91a3d8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c80391f55008301ea, || Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) }
#[inline]
fn __nm_cc995f67edd365aa2() -> Tstd_Option_e5ee5a06 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc995f67edd365aa2, || Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) })) }
#[inline]
fn __nm_t1c3c8f40de219f9f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1c3c8f40de219f9f, || Arc::new(String::from("segment ")))) }
#[inline]
fn __nm_t4a35164f25ac9066() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a35164f25ac9066, || Arc::new(String::from(", the decision saw ")))) }
#[inline]
fn __nm_t4b1b8b6478abffc0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4b1b8b6478abffc0, || Arc::new(String::from("the event log is handed on up to ")))) }
#[inline]
fn __nm_t4b4c0a2adc1ffbc3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4b4c0a2adc1ffbc3, || Arc::new(String::from("the rows of ")))) }
#[inline]
fn __nm_tcb4133389033c370() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcb4133389033c370, || Arc::new(String::from(" is at version ")))) }
#[inline]
fn __nm_te956c325725574be() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te956c325725574be, || Arc::new(String::from("the membership of ")))) }
#[inline]
fn __nm_tf733874387632d22() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf733874387632d22, || Arc::new(String::from(" in ")))) }

