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

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstd_Tuple2_f875893f { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f>) };
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
let mut t_2: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_3: u8 = 0u8;
let mut t_4: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut t_5: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_11: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_13: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_14: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_15: u64 = 0u64;
let mut t_16: u64 = 0u64;
let mut t_18: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_20: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_21: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_23: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_24: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_25: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_26: u64 = 0u64;
let mut t_27: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_28: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_29: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_30: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_31: u64 = 0u64;
let mut t_32: u64 = 0u64;
let mut t_34: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_36: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_37: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_39: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_e9b0dce8| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>);
let mut t_47: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_48: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_49: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_50: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_53: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_54: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_60: Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_c7fbaf3f| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>);
let mut t_61: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_62: Arc<Vec<Tstd_Tuple2_c7fbaf3f>> = Arc::new(Vec::new());
let mut t_63: Arc<Vec<Tstd_Tuple2_c7fbaf3f>> = Arc::new(Vec::new());
let mut t_64: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_65: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_67: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_68: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_74: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_a59ed162| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>);
let mut t_75: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_76: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_77: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_78: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_79: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_80: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_81: u64 = 0u64;
let mut t_82: u64 = 0u64;
let mut t_84: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_85: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_86: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_87: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_88: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_90: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_91: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_92: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: u64 = 0u64;
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut t_99: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_100: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_101: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_102: u8 = 0u8;
let mut t_103: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_104: u64 = 0u64;
let mut t_105: Big = Big::default();
let mut t_106: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_107: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut v_108: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_109: Big = Big::default();
let mut v_110: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_111: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_112: Big = Big::default();
let mut v_113: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_114: Big = Big::default();
let mut r_115: Big = Big::default();
let mut x_116: Big = Big::default();
let mut t_117: Big = Big::default();
let mut t_118: u8 = 0u8;
let mut r_119: Big = Big::default();
let mut t_120: u64 = 0u64;
let mut t_121: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_122: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_123: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_124: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_125: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_126: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_127: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_128: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_129: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_130: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_131: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_132: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut v_133: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_134: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_135: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_136: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_137: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_138: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_141: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut r_142: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_143: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_144: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_145: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_146: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_147: u64 = 0u64;
let mut t_148: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_149: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_150: u64 = 0u64;
let mut t_151: u64 = 0u64;
let mut v_153: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_154: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_155: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_156: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_157: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_158: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_159: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_160: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_161: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_162: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_163: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_164: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_165: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_166: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_167: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_168: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_169: u64 = 0u64;
let mut v_170: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_171: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_172: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_173: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_174: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_175: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_176: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_177: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_178: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_179: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_180: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_181: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_182: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_183: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_184: u64 = 0u64;
let mut r_185: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_186: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_187: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_188: u64 = 0u64;
let mut t_189: u64 = 0u64;
let mut t_191: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_192: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_193: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_194: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_200: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_a59ed162| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>);
let mut t_201: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_202: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_203: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_204: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_205: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_206: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_207: u64 = 0u64;
let mut t_208: u64 = 0u64;
let mut v_210: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_211: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_212: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_213: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_214: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_215: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_216: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_217: u8 = 0u8;
let mut t_218: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_219: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_220: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_221: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_222: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_223: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_224: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_225: Arc<str> = Arc::<str>::from("");
let mut t_226: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut r_227: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_228: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_229: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_230: u64 = 0u64;
let mut v_231: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_234: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_235: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_236: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_237: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_238: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_239: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_240: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_241: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_242: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_243: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_244: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_245: u64 = 0u64;
let mut r_246: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_247: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_248: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_249: u64 = 0u64;
let mut t_250: u64 = 0u64;
let mut t_252: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_253: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_254: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_255: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_256: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_257: u64 = 0u64;
let mut t_258: u64 = 0u64;
let mut t_260: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_261: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_262: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_263: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_264: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_265: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_266: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_267: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_268: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_269: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_270: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_271: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_272: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_273: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_274: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_275: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_276: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_277: u64 = 0u64;
let mut t_278: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_279: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_280: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_281: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_282: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut v_283: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut t_284: u64 = 0u64;
let mut t_285: u64 = 0u64;
let mut t_286: u8 = 0u8;
let mut r_287: u64 = 0u64;
let mut r_288: u64 = 0u64;
let mut t_289: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut v_290: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut t_291: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut r_292: Tstd_Tuple2_f875893f = Tstd_Tuple2_f875893f::__nm_zero();
t_2 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(cp_1.clone(), a0.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8b9d1c78::C0(__f0) => {
v_3 = __f0.clone();
t_4 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
t_5 = a0.f_10.clone();
t_6 = a0.f_9.clone();
t_7 = a0.f_8.clone();
t_8 = a0.f_7.clone();
t_9 = a0.f_6.clone();
t_10 = a0.f_5.clone();
t_11 = a0.f_4.clone();
t_12 = a0.f_3.clone();
t_13 = cp_1;
t_15 = 0u64;
t_16 = (t_12.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_12[__nm_ix(t_15)].clone();
t_18 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_19 = t_13.f_0.clone();
t_20 = t_14.f_0.clone();
t_21 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_22 = t_13.f_0.clone();
t_23 = t_14.f_0.clone();
t_24 = k_std_map_get_8ed3a841_u(t_21, t_22, t_23);
{ let __nm_s = t_24;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_26 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_25 = __f0.clone();
r_26 = v_25.f_12.clone();
}
_ => {
__nm_trap();
}
}
}
t_27 = Tstrata_kernel_segments_Segment { f_12: r_26, ..t_14 };
t_28 = k_std_map_insert_73906b2b_u(t_18, t_19, t_20, t_27);
t_13 = Tstrata_kernel_segments_SegmentTables { f_0: t_28, ..t_13 };
t_15 = (t_15).wrapping_add(1u64);
}
t_29 = t_13;
t_31 = 0u64;
t_32 = (t_11.len() as u64);
'l_L_33: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = t_11[__nm_ix(t_31)].clone();
t_34 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_35 = t_29.f_0.clone();
t_36 = k_std_map_remove_163b928a_u(t_34, t_35, t_30.clone());
t_37 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_38 = k_std_Tuple2_cmp_4dab94eb(t_37);
t_39 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_40 = (&*(t_38))(t_39);
t_46 = { let __c0 = t_30.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e9b0dce8| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_41(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>) };
t_47 = t_29.f_1.clone();
t_48 = k_std_map_entries_b132876b(t_47);
t_49 = k_std_array_filter_0e0a20b9_u(t_46, t_48);
t_50 = k_std_map_of_entries_5d6362fe_u(t_40, t_49);
t_51 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_52 = k_std_Tuple2_cmp_4dab94eb(t_51);
t_53 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_54 = (&*(t_52))(t_53);
t_60 = { let __c0 = t_30.clone(); (Arc::new(move |_a0: Tstd_Tuple2_c7fbaf3f| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_55(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>) };
t_61 = t_29.f_2.clone();
t_62 = k_std_map_entries_3d9ce219(t_61);
t_63 = k_std_array_filter_b369f956_u(t_60, t_62);
t_64 = k_std_map_of_entries_890e4939_u(t_54, t_63);
t_65 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_66 = k_std_Tuple2_cmp_f6ab4395(t_65);
t_67 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_68 = (&*(t_66))(t_67);
t_74 = { let __c0 = t_30; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_69(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_75 = t_29.f_3.clone();
t_76 = k_std_map_entries_cd9bc3ee(t_75);
t_77 = k_std_array_filter_bb260ee4_u(t_74, t_76);
t_78 = k_std_map_of_entries_08d7a924_u(t_68, t_77);
t_29 = Tstrata_kernel_segments_SegmentTables { f_0: t_36, f_1: t_50, f_2: t_64, f_3: t_78, ..t_29 };
t_31 = (t_31).wrapping_add(1u64);
}
t_79 = t_29;
t_81 = 0u64;
t_82 = (t_10.len() as u64);
'l_L_83: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_81) >= (t_82)) as u8)) != 0 {
break 'l_L_83;
} else {
}
t_80 = t_10[__nm_ix(t_81)].clone();
t_84 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_85 = t_79.f_0.clone();
t_86 = t_80.f_0.clone();
t_87 = k_std_map_get_8ed3a841_u(t_84, t_85, t_86);
{ let __nm_s = t_87;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_123 = t_79.f_0.clone();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_88 = __f0.clone();
t_89 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_90 = t_79.f_0.clone();
t_91 = t_80.f_0.clone();
t_92 = v_88.f_0.clone();
t_93 = v_88.f_1.clone();
t_94 = v_88.f_2.clone();
t_95 = v_88.f_3.clone();
t_96 = v_88.f_4.clone();
t_97 = v_88.f_5.clone();
t_98 = v_88.f_6.clone();
t_99 = v_88.f_7.clone();
t_100 = v_88.f_8.clone();
t_101 = v_88.f_9.clone();
t_102 = v_88.f_10.clone();
t_103 = v_88.f_11.clone();
t_104 = v_88.f_12.clone();
t_105 = __nm_bofu(((t_104) as u128));
t_106 = t_80.f_2.clone();
{ let __nm_s = t_106;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
t_107 = t_80.f_3.clone();
{ let __nm_s = t_107;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_109 = Big::S(0i64);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_108 = __f0.clone();
r_109 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
r_115 = r_109;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_110 = __f0.clone();
t_111 = t_80.f_3.clone();
{ let __nm_s = t_111;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
t_112 = Big::S(1i64);
r_114 = __nm_bneg(t_112);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_113 = __f0.clone();
r_114 = Big::S(0i64);
}
_ => {
__nm_trap();
}
}
}
r_115 = r_114;
}
_ => {
__nm_trap();
}
}
}
x_116 = __nm_badd(t_105, r_115);
t_117 = Big::S(0i64);
t_118 = __nm_blt(x_116.clone(), t_117);
if (t_118) != 0 {
r_119 = Big::S(0i64);
} else {
r_119 = x_116;
}
if (((__nm_blt(r_119.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_119.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.apply", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_120 = ((__nm_btos(r_119)) as u64);
t_121 = v_88.f_13.clone();
t_122 = Tstrata_kernel_segments_Segment { f_0: t_92, f_1: t_93, f_2: t_94, f_3: t_95, f_4: t_96, f_5: t_97, f_6: t_98, f_7: t_99, f_8: t_100, f_9: t_101, f_10: t_102, f_11: t_103, f_12: t_120, f_13: t_121 };
r_123 = k_std_map_insert_73906b2b_u(t_89, t_90, t_91, t_122);
}
_ => {
__nm_trap();
}
}
}
t_124 = t_80.f_3.clone();
{ let __nm_s = t_124;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
t_125 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_126 = k_std_Tuple2_cmp_4dab94eb(t_125);
t_127 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_128 = (&*(t_126))(t_127);
t_129 = t_79.f_1.clone();
t_130 = t_80.f_0.clone();
t_131 = t_80.f_1.clone();
t_132 = Tstd_Tuple2_8b48a8ec { f_0: t_130, f_1: t_131 };
r_142 = k_std_map_remove_89fdfbc4_u(t_128, t_129, t_132);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_133 = __f0.clone();
t_134 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_135 = k_std_Tuple2_cmp_4dab94eb(t_134);
t_136 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_137 = (&*(t_135))(t_136);
t_138 = t_79.f_1.clone();
t_139 = t_80.f_0.clone();
t_140 = t_80.f_1.clone();
t_141 = Tstd_Tuple2_8b48a8ec { f_0: t_139, f_1: t_140 };
r_142 = k_std_map_insert_a0145e2a_u(t_137, t_138, t_141, v_133);
}
_ => {
__nm_trap();
}
}
}
t_143 = t_79.f_2.clone();
t_144 = t_79.f_3.clone();
t_145 = t_79.f_4.clone();
t_146 = t_79.f_5.clone();
t_147 = t_79.f_6.clone();
t_79 = Tstrata_kernel_segments_SegmentTables { f_0: r_123, f_1: r_142, f_2: t_143, f_3: t_144, f_4: t_145, f_5: t_146, f_6: t_147 };
t_81 = (t_81).wrapping_add(1u64);
}
t_148 = t_79;
t_150 = 0u64;
t_151 = (t_9.len() as u64);
'l_L_152: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_150) >= (t_151)) as u8)) != 0 {
break 'l_L_152;
} else {
}
t_149 = t_9[__nm_ix(t_150)].clone();
{ let __nm_s = t_149;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_WakeChange::C0(__f0) => {
v_153 = __f0.clone();
t_154 = t_148.f_0.clone();
t_155 = t_148.f_1.clone();
t_156 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_157 = k_std_Tuple2_cmp_4dab94eb(t_156);
t_158 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_159 = (&*(t_157))(t_158);
t_160 = t_148.f_2.clone();
t_161 = v_153.f_0.clone();
t_162 = v_153.f_1.clone();
t_163 = Tstd_Tuple2_8b48a8ec { f_0: t_161, f_1: t_162 };
t_164 = v_153.f_2.clone();
t_165 = k_std_map_insert_c8027baf_u(t_159, t_160, t_163, t_164);
t_166 = t_148.f_3.clone();
t_167 = t_148.f_4.clone();
t_168 = t_148.f_5.clone();
t_169 = t_148.f_6.clone();
r_185 = Tstrata_kernel_segments_SegmentTables { f_0: t_154, f_1: t_155, f_2: t_165, f_3: t_166, f_4: t_167, f_5: t_168, f_6: t_169 };
}
__nm_Tstrata_kernel_segments_WakeChange::C1(__f0, __f1) => {
v_170 = __f0.clone();
v_171 = __f1.clone();
t_172 = t_148.f_0.clone();
t_173 = t_148.f_1.clone();
t_174 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_175 = k_std_Tuple2_cmp_4dab94eb(t_174);
t_176 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_177 = (&*(t_175))(t_176);
t_178 = t_148.f_2.clone();
t_179 = Tstd_Tuple2_8b48a8ec { f_0: v_170, f_1: v_171 };
t_180 = k_std_map_remove_ae2d84cd_u(t_177, t_178, t_179);
t_181 = t_148.f_3.clone();
t_182 = t_148.f_4.clone();
t_183 = t_148.f_5.clone();
t_184 = t_148.f_6.clone();
r_185 = Tstrata_kernel_segments_SegmentTables { f_0: t_172, f_1: t_173, f_2: t_180, f_3: t_181, f_4: t_182, f_5: t_183, f_6: t_184 };
}
_ => {
__nm_trap();
}
}
}
t_148 = r_185;
t_150 = (t_150).wrapping_add(1u64);
}
t_186 = t_148;
t_188 = 0u64;
t_189 = (t_8.len() as u64);
'l_L_190: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_188) >= (t_189)) as u8)) != 0 {
break 'l_L_190;
} else {
}
t_187 = t_8[__nm_ix(t_188)].clone();
t_191 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_192 = k_std_Tuple2_cmp_f6ab4395(t_191);
t_193 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_194 = (&*(t_192))(t_193);
t_200 = { let __c0 = t_187; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_195(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_201 = t_186.f_3.clone();
t_202 = k_std_map_entries_cd9bc3ee(t_201);
t_203 = k_std_array_filter_bb260ee4_u(t_200, t_202);
t_204 = k_std_map_of_entries_08d7a924_u(t_194, t_203);
t_186 = Tstrata_kernel_segments_SegmentTables { f_3: t_204, ..t_186 };
t_188 = (t_188).wrapping_add(1u64);
}
t_205 = t_186;
t_207 = 0u64;
t_208 = (t_7.len() as u64);
'l_L_209: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_207) >= (t_208)) as u8)) != 0 {
break 'l_L_209;
} else {
}
t_206 = t_7[__nm_ix(t_207)].clone();
{ let __nm_s = t_206;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchChange::C0(__f0) => {
v_210 = __f0.clone();
t_211 = t_205.f_0.clone();
t_212 = t_205.f_1.clone();
t_213 = t_205.f_2.clone();
t_214 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_215 = t_205.f_0.clone();
t_216 = v_210.f_0.clone();
t_217 = k_std_map_has_414f7b2e_u(t_214, t_215, t_216);
if (t_217) != 0 {
t_218 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_219 = k_std_Tuple2_cmp_f6ab4395(t_218);
t_220 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_221 = (&*(t_219))(t_220);
t_222 = t_205.f_3.clone();
t_223 = v_210.f_0.clone();
t_224 = v_210.f_1.clone();
t_225 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_224);
t_226 = Tstd_Tuple2_1d799ad8 { f_0: t_223, f_1: t_225 };
r_227 = k_std_map_insert_6f2c3a77_u(t_221, t_222, t_226, v_210);
} else {
r_227 = t_205.f_3.clone();
}
t_228 = t_205.f_4.clone();
t_229 = t_205.f_5.clone();
t_230 = t_205.f_6.clone();
r_246 = Tstrata_kernel_segments_SegmentTables { f_0: t_211, f_1: t_212, f_2: t_213, f_3: r_227, f_4: t_228, f_5: t_229, f_6: t_230 };
}
__nm_Tstrata_kernel_segments_BatchChange::C1(__f0, __f1) => {
v_231 = __f0.clone();
v_232 = __f1.clone();
t_233 = t_205.f_0.clone();
t_234 = t_205.f_1.clone();
t_235 = t_205.f_2.clone();
t_236 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_237 = k_std_Tuple2_cmp_f6ab4395(t_236);
t_238 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_239 = (&*(t_237))(t_238);
t_240 = t_205.f_3.clone();
t_241 = Tstd_Tuple2_1d799ad8 { f_0: v_231, f_1: v_232 };
t_242 = k_std_map_remove_1b464019_u(t_239, t_240, t_241);
t_243 = t_205.f_4.clone();
t_244 = t_205.f_5.clone();
t_245 = t_205.f_6.clone();
r_246 = Tstrata_kernel_segments_SegmentTables { f_0: t_233, f_1: t_234, f_2: t_235, f_3: t_242, f_4: t_243, f_5: t_244, f_6: t_245 };
}
_ => {
__nm_trap();
}
}
}
t_205 = r_246;
t_207 = (t_207).wrapping_add(1u64);
}
t_247 = t_205;
t_249 = 0u64;
t_250 = (t_6.len() as u64);
'l_L_251: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_249) >= (t_250)) as u8)) != 0 {
break 'l_L_251;
} else {
}
t_248 = t_6[__nm_ix(t_249)].clone();
t_252 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_253 = t_247.f_4.clone();
t_254 = k_std_set_insert_76d61f50_u(t_252, t_253, t_248);
t_247 = Tstrata_kernel_segments_SegmentTables { f_4: t_254, ..t_247 };
t_249 = (t_249).wrapping_add(1u64);
}
t_255 = t_247;
t_257 = 0u64;
t_258 = (t_5.len() as u64);
'l_L_259: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_257) >= (t_258)) as u8)) != 0 {
break 'l_L_259;
} else {
}
t_256 = t_5[__nm_ix(t_257)].clone();
t_260 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_261 = t_255.f_0.clone();
t_262 = t_256.f_0.clone();
t_263 = k_std_map_get_8ed3a841_u(t_260, t_261, t_262);
{ let __nm_s = t_263;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_271 = t_255.f_0.clone();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_264 = __f0.clone();
t_265 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_266 = t_255.f_0.clone();
t_267 = t_256.f_0.clone();
t_268 = t_256.f_1.clone();
t_269 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_268)) };
t_270 = Tstrata_kernel_segments_Segment { f_13: t_269, ..v_264 };
r_271 = k_std_map_insert_73906b2b_u(t_265, t_266, t_267, t_270);
}
_ => {
__nm_trap();
}
}
}
t_272 = t_255.f_1.clone();
t_273 = t_255.f_2.clone();
t_274 = t_255.f_3.clone();
t_275 = t_255.f_4.clone();
t_276 = t_255.f_5.clone();
t_277 = t_255.f_6.clone();
t_255 = Tstrata_kernel_segments_SegmentTables { f_0: r_271, f_1: t_272, f_2: t_273, f_3: t_274, f_4: t_275, f_5: t_276, f_6: t_277 };
t_257 = (t_257).wrapping_add(1u64);
}
t_278 = t_255.f_5.clone();
t_279 = a0.f_2.clone();
t_280 = k_std_array_concat_7cbc7642_u(t_278, t_279);
t_281 = Tstrata_kernel_segments_SegmentTables { f_5: t_280, ..t_255 };
t_282 = a0.f_11.clone();
{ let __nm_s = t_282;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_288 = t_281.f_6.clone();
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_283 = __f0.clone();
t_284 = t_281.f_6.clone();
t_285 = v_283.f_1.clone();
t_286 = (((t_284) < (t_285)) as u8);
if (t_286) != 0 {
r_287 = v_283.f_1.clone();
} else {
r_287 = t_281.f_6.clone();
}
r_288 = r_287;
}
_ => {
__nm_trap();
}
}
}
t_289 = Tstrata_kernel_segments_SegmentTables { f_6: r_288, ..t_281 };
r_292 = Tstd_Tuple2_f875893f { f_0: t_4, f_1: t_289 };
}
__nm_Tstrata_types_Result_8b9d1c78::C1(__f0) => {
v_290 = __f0.clone();
t_291 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_290)) };
r_292 = Tstd_Tuple2_f875893f { f_0: t_291, f_1: cp_1 };
}
_ => {
__nm_trap();
}
}
}
return r_292;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_195(mut cp_198: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_196: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_197: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_199: u8 = 0u8;
t_196 = a0.f_0.clone();
t_197 = t_196.f_0.clone();
t_199 = k_strata_types_SegmentId_eq_70eafeff_u(t_197, cp_198);
return ((t_199) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_41(mut cp_44: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_e9b0dce8) -> u8 {
let mut t_42: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_43: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_45: u8 = 0u8;
t_42 = a0.f_0.clone();
t_43 = t_42.f_0.clone();
t_45 = k_strata_types_SegmentId_eq_70eafeff_u(t_43, cp_44);
return ((t_45) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_55(mut cp_58: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_c7fbaf3f) -> u8 {
let mut t_56: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_57: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_59: u8 = 0u8;
t_56 = a0.f_0.clone();
t_57 = t_56.f_0.clone();
t_59 = k_strata_types_SegmentId_eq_70eafeff_u(t_57, cp_58);
return ((t_59) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_l_69(mut cp_72: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_70: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_71: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_73: u8 = 0u8;
t_70 = a0.f_0.clone();
t_71 = t_70.f_0.clone();
t_73 = k_strata_types_SegmentId_eq_70eafeff_u(t_71, cp_72);
return ((t_73) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstd_Tuple2_f875893f {
let mut t_0: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_1: u8 = 0u8;
let mut t_2: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_34d9bee5>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Tstrata_types_PrincipalId>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_7: Arc<Vec<Tstrata_kernel_segments_WakeChange>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_9: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_10: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_11: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_12: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_13: u64 = 0u64;
let mut t_14: u64 = 0u64;
let mut t_16: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_18: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_19: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_23: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_24: u64 = 0u64;
let mut t_25: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_26: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_27: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_28: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut t_32: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_34: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_36: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_37: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_38: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_e9b0dce8| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>);
let mut t_45: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_46: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_47: Arc<Vec<Tstd_Tuple2_e9b0dce8>> = Arc::new(Vec::new());
let mut t_48: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_51: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_58: Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_c7fbaf3f| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>);
let mut t_59: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_60: Arc<Vec<Tstd_Tuple2_c7fbaf3f>> = Arc::new(Vec::new());
let mut t_61: Arc<Vec<Tstd_Tuple2_c7fbaf3f>> = Arc::new(Vec::new());
let mut t_62: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_63: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_64: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_65: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_66: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_a59ed162| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>);
let mut t_73: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_74: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_75: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_76: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_77: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_78: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_79: u64 = 0u64;
let mut t_80: u64 = 0u64;
let mut t_82: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_83: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_84: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_85: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_86: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_88: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_89: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_90: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_93: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_94: u64 = 0u64;
let mut t_95: u8 = 0u8;
let mut t_96: u8 = 0u8;
let mut t_97: Tstd_Option_e029f5cd = Tstd_Option_e029f5cd::__nm_zero();
let mut t_98: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_99: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_102: u64 = 0u64;
let mut t_103: Big = Big::default();
let mut t_104: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_105: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut v_106: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_107: Big = Big::default();
let mut v_108: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_109: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_110: Big = Big::default();
let mut v_111: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut r_112: Big = Big::default();
let mut r_113: Big = Big::default();
let mut x_114: Big = Big::default();
let mut t_115: Big = Big::default();
let mut t_116: u8 = 0u8;
let mut r_117: Big = Big::default();
let mut t_118: u64 = 0u64;
let mut t_119: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_120: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_121: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_122: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_123: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_124: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_125: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_126: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_127: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_128: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_129: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_130: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut v_131: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_132: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_133: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_134: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_135: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_136: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_137: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_138: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_139: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut r_140: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_141: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_142: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_143: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_144: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_145: u64 = 0u64;
let mut t_146: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_147: Tstrata_kernel_segments_WakeChange = Tstrata_kernel_segments_WakeChange::__nm_zero();
let mut t_148: u64 = 0u64;
let mut t_149: u64 = 0u64;
let mut v_151: Tstrata_kernel_segments_Wake = Tstrata_kernel_segments_Wake::__nm_zero();
let mut t_152: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_153: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_154: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_155: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_156: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_157: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_158: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_159: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_160: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_161: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_162: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_163: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_164: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_165: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_166: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_167: u64 = 0u64;
let mut v_168: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_169: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_170: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_171: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_172: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_173: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_174: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_175: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_176: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_177: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_178: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_179: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_180: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_181: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_182: u64 = 0u64;
let mut r_183: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_184: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_185: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_186: u64 = 0u64;
let mut t_187: u64 = 0u64;
let mut t_189: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_190: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_191: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_192: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_198: Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_a59ed162| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>);
let mut t_199: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_200: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_201: Arc<Vec<Tstd_Tuple2_a59ed162>> = Arc::new(Vec::new());
let mut t_202: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_203: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_204: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_205: u64 = 0u64;
let mut t_206: u64 = 0u64;
let mut v_208: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_209: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_210: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_211: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_212: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_213: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_214: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_215: u8 = 0u8;
let mut t_216: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_217: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_218: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_219: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_220: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_221: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_222: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_223: Arc<str> = Arc::<str>::from("");
let mut t_224: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut r_225: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_226: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_227: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_228: u64 = 0u64;
let mut v_229: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut v_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_232: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_233: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_234: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_235: Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>>);
let mut t_236: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_237: Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_1d799ad8| -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Arc<dyn Fn(Tstd_Tuple2_1d799ad8) -> Tstd_Ordering>>);
let mut t_238: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_239: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_240: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_241: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_242: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_243: u64 = 0u64;
let mut r_244: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_245: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_246: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_247: u64 = 0u64;
let mut t_248: u64 = 0u64;
let mut t_250: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_251: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_252: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_253: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_254: Tstd_Tuple2_34d9bee5 = Tstd_Tuple2_34d9bee5::__nm_zero();
let mut t_255: u64 = 0u64;
let mut t_256: u64 = 0u64;
let mut t_258: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_259: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_260: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_261: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_262: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_263: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_264: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_265: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_266: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_267: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_268: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut r_269: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_270: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_271: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_272: Tstd_Map_7d548e85 = Tstd_Map_7d548e85::__nm_zero();
let mut t_273: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_274: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_275: u64 = 0u64;
let mut t_276: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_277: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_278: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_279: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut t_280: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut v_281: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut t_282: u64 = 0u64;
let mut t_283: u64 = 0u64;
let mut t_284: u8 = 0u8;
let mut r_285: u64 = 0u64;
let mut r_286: u64 = 0u64;
let mut t_287: Tstrata_kernel_segments_SegmentTables = Tstrata_kernel_segments_SegmentTables::__nm_zero();
let mut v_288: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut t_289: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut r_290: Tstd_Tuple2_f875893f = Tstd_Tuple2_f875893f::__nm_zero();
t_0 = k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(a0.clone(), a1.clone());
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_8b9d1c78::C0(__f0) => {
v_1 = __f0.clone();
t_2 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
t_3 = a1.f_10.clone();
t_4 = a1.f_9.clone();
t_5 = a1.f_8.clone();
t_6 = a1.f_7.clone();
t_7 = a1.f_6.clone();
t_8 = a1.f_5.clone();
t_9 = a1.f_4.clone();
t_10 = a1.f_3.clone();
t_11 = a0;
t_13 = 0u64;
t_14 = (t_10.len() as u64);
'l_L_15: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_13) >= (t_14)) as u8)) != 0 {
break 'l_L_15;
} else {
}
t_12 = t_10[__nm_ix(t_13)].clone();
t_16 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_17 = t_11.f_0.clone();
t_18 = t_12.f_0.clone();
t_19 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_20 = t_11.f_0.clone();
t_21 = t_12.f_0.clone();
t_22 = k_std_map_get_8ed3a841_u(t_19, t_20, t_21);
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_24 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_23 = __f0.clone();
r_24 = v_23.f_12.clone();
}
_ => {
__nm_trap();
}
}
}
t_25 = Tstrata_kernel_segments_Segment { f_12: r_24, ..t_12 };
t_26 = k_std_map_insert_73906b2b_u(t_16, t_17, t_18, t_25);
t_11 = Tstrata_kernel_segments_SegmentTables { f_0: t_26, ..t_11 };
t_13 = (t_13).wrapping_add(1u64);
}
t_27 = t_11;
t_29 = 0u64;
t_30 = (t_9.len() as u64);
'l_L_31: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_9[__nm_ix(t_29)].clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_33 = t_27.f_0.clone();
t_34 = k_std_map_remove_163b928a_u(t_32, t_33, t_28.clone());
t_35 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_36 = k_std_Tuple2_cmp_4dab94eb(t_35);
t_37 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_38 = (&*(t_36))(t_37);
t_44 = { let __c0 = t_28.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e9b0dce8| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_39(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e9b0dce8) -> u8>) };
t_45 = t_27.f_1.clone();
t_46 = k_std_map_entries_b132876b(t_45);
t_47 = k_std_array_filter_0e0a20b9_u(t_44, t_46);
t_48 = k_std_map_of_entries_5d6362fe_u(t_38, t_47);
t_49 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_50 = k_std_Tuple2_cmp_4dab94eb(t_49);
t_51 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_52 = (&*(t_50))(t_51);
t_58 = { let __c0 = t_28.clone(); (Arc::new(move |_a0: Tstd_Tuple2_c7fbaf3f| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_53(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_c7fbaf3f) -> u8>) };
t_59 = t_27.f_2.clone();
t_60 = k_std_map_entries_3d9ce219(t_59);
t_61 = k_std_array_filter_b369f956_u(t_58, t_60);
t_62 = k_std_map_of_entries_890e4939_u(t_52, t_61);
t_63 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_64 = k_std_Tuple2_cmp_f6ab4395(t_63);
t_65 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_66 = (&*(t_64))(t_65);
t_72 = { let __c0 = t_28; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_67(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_73 = t_27.f_3.clone();
t_74 = k_std_map_entries_cd9bc3ee(t_73);
t_75 = k_std_array_filter_bb260ee4_u(t_72, t_74);
t_76 = k_std_map_of_entries_08d7a924_u(t_66, t_75);
t_27 = Tstrata_kernel_segments_SegmentTables { f_0: t_34, f_1: t_48, f_2: t_62, f_3: t_76, ..t_27 };
t_29 = (t_29).wrapping_add(1u64);
}
t_77 = t_27;
t_79 = 0u64;
t_80 = (t_8.len() as u64);
'l_L_81: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_79) >= (t_80)) as u8)) != 0 {
break 'l_L_81;
} else {
}
t_78 = t_8[__nm_ix(t_79)].clone();
t_82 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_83 = t_77.f_0.clone();
t_84 = t_78.f_0.clone();
t_85 = k_std_map_get_8ed3a841_u(t_82, t_83, t_84);
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_121 = t_77.f_0.clone();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_86 = __f0.clone();
t_87 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_88 = t_77.f_0.clone();
t_89 = t_78.f_0.clone();
t_90 = v_86.f_0.clone();
t_91 = v_86.f_1.clone();
t_92 = v_86.f_2.clone();
t_93 = v_86.f_3.clone();
t_94 = v_86.f_4.clone();
t_95 = v_86.f_5.clone();
t_96 = v_86.f_6.clone();
t_97 = v_86.f_7.clone();
t_98 = v_86.f_8.clone();
t_99 = v_86.f_9.clone();
t_100 = v_86.f_10.clone();
t_101 = v_86.f_11.clone();
t_102 = v_86.f_12.clone();
t_103 = __nm_bofu(((t_102) as u128));
t_104 = t_78.f_2.clone();
{ let __nm_s = t_104;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
t_105 = t_78.f_3.clone();
{ let __nm_s = t_105;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_107 = Big::S(0i64);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_106 = __f0.clone();
r_107 = Big::S(1i64);
}
_ => {
__nm_trap();
}
}
}
r_113 = r_107;
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_108 = __f0.clone();
t_109 = t_78.f_3.clone();
{ let __nm_s = t_109;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
t_110 = Big::S(1i64);
r_112 = __nm_bneg(t_110);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_111 = __f0.clone();
r_112 = Big::S(0i64);
}
_ => {
__nm_trap();
}
}
}
r_113 = r_112;
}
_ => {
__nm_trap();
}
}
}
x_114 = __nm_badd(t_103, r_113);
t_115 = Big::S(0i64);
t_116 = __nm_blt(x_114.clone(), t_115);
if (t_116) != 0 {
r_117 = Big::S(0i64);
} else {
r_117 = x_114;
}
if (((__nm_blt(r_117.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), r_117.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.apply", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_118 = ((__nm_btos(r_117)) as u64);
t_119 = v_86.f_13.clone();
t_120 = Tstrata_kernel_segments_Segment { f_0: t_90, f_1: t_91, f_2: t_92, f_3: t_93, f_4: t_94, f_5: t_95, f_6: t_96, f_7: t_97, f_8: t_98, f_9: t_99, f_10: t_100, f_11: t_101, f_12: t_118, f_13: t_119 };
r_121 = k_std_map_insert_73906b2b_u(t_87, t_88, t_89, t_120);
}
_ => {
__nm_trap();
}
}
}
t_122 = t_78.f_3.clone();
{ let __nm_s = t_122;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
t_123 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_124 = k_std_Tuple2_cmp_4dab94eb(t_123);
t_125 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_126 = (&*(t_124))(t_125);
t_127 = t_77.f_1.clone();
t_128 = t_78.f_0.clone();
t_129 = t_78.f_1.clone();
t_130 = Tstd_Tuple2_8b48a8ec { f_0: t_128, f_1: t_129 };
r_140 = k_std_map_remove_89fdfbc4_u(t_126, t_127, t_130);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_131 = __f0.clone();
t_132 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_133 = k_std_Tuple2_cmp_4dab94eb(t_132);
t_134 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_135 = (&*(t_133))(t_134);
t_136 = t_77.f_1.clone();
t_137 = t_78.f_0.clone();
t_138 = t_78.f_1.clone();
t_139 = Tstd_Tuple2_8b48a8ec { f_0: t_137, f_1: t_138 };
r_140 = k_std_map_insert_a0145e2a_u(t_135, t_136, t_139, v_131);
}
_ => {
__nm_trap();
}
}
}
t_141 = t_77.f_2.clone();
t_142 = t_77.f_3.clone();
t_143 = t_77.f_4.clone();
t_144 = t_77.f_5.clone();
t_145 = t_77.f_6.clone();
t_77 = Tstrata_kernel_segments_SegmentTables { f_0: r_121, f_1: r_140, f_2: t_141, f_3: t_142, f_4: t_143, f_5: t_144, f_6: t_145 };
t_79 = (t_79).wrapping_add(1u64);
}
t_146 = t_77;
t_148 = 0u64;
t_149 = (t_7.len() as u64);
'l_L_150: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_148) >= (t_149)) as u8)) != 0 {
break 'l_L_150;
} else {
}
t_147 = t_7[__nm_ix(t_148)].clone();
{ let __nm_s = t_147;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_WakeChange::C0(__f0) => {
v_151 = __f0.clone();
t_152 = t_146.f_0.clone();
t_153 = t_146.f_1.clone();
t_154 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_155 = k_std_Tuple2_cmp_4dab94eb(t_154);
t_156 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_157 = (&*(t_155))(t_156);
t_158 = t_146.f_2.clone();
t_159 = v_151.f_0.clone();
t_160 = v_151.f_1.clone();
t_161 = Tstd_Tuple2_8b48a8ec { f_0: t_159, f_1: t_160 };
t_162 = v_151.f_2.clone();
t_163 = k_std_map_insert_c8027baf_u(t_157, t_158, t_161, t_162);
t_164 = t_146.f_3.clone();
t_165 = t_146.f_4.clone();
t_166 = t_146.f_5.clone();
t_167 = t_146.f_6.clone();
r_183 = Tstrata_kernel_segments_SegmentTables { f_0: t_152, f_1: t_153, f_2: t_163, f_3: t_164, f_4: t_165, f_5: t_166, f_6: t_167 };
}
__nm_Tstrata_kernel_segments_WakeChange::C1(__f0, __f1) => {
v_168 = __f0.clone();
v_169 = __f1.clone();
t_170 = t_146.f_0.clone();
t_171 = t_146.f_1.clone();
t_172 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_173 = k_std_Tuple2_cmp_4dab94eb(t_172);
t_174 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_175 = (&*(t_173))(t_174);
t_176 = t_146.f_2.clone();
t_177 = Tstd_Tuple2_8b48a8ec { f_0: v_168, f_1: v_169 };
t_178 = k_std_map_remove_ae2d84cd_u(t_175, t_176, t_177);
t_179 = t_146.f_3.clone();
t_180 = t_146.f_4.clone();
t_181 = t_146.f_5.clone();
t_182 = t_146.f_6.clone();
r_183 = Tstrata_kernel_segments_SegmentTables { f_0: t_170, f_1: t_171, f_2: t_178, f_3: t_179, f_4: t_180, f_5: t_181, f_6: t_182 };
}
_ => {
__nm_trap();
}
}
}
t_146 = r_183;
t_148 = (t_148).wrapping_add(1u64);
}
t_184 = t_146;
t_186 = 0u64;
t_187 = (t_6.len() as u64);
'l_L_188: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_186) >= (t_187)) as u8)) != 0 {
break 'l_L_188;
} else {
}
t_185 = t_6[__nm_ix(t_186)].clone();
t_189 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_190 = k_std_Tuple2_cmp_f6ab4395(t_189);
t_191 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_192 = (&*(t_190))(t_191);
t_198 = { let __c0 = t_185; (Arc::new(move |_a0: Tstd_Tuple2_a59ed162| -> u8 { k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_193(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_a59ed162) -> u8>) };
t_199 = t_184.f_3.clone();
t_200 = k_std_map_entries_cd9bc3ee(t_199);
t_201 = k_std_array_filter_bb260ee4_u(t_198, t_200);
t_202 = k_std_map_of_entries_08d7a924_u(t_192, t_201);
t_184 = Tstrata_kernel_segments_SegmentTables { f_3: t_202, ..t_184 };
t_186 = (t_186).wrapping_add(1u64);
}
t_203 = t_184;
t_205 = 0u64;
t_206 = (t_5.len() as u64);
'l_L_207: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_205) >= (t_206)) as u8)) != 0 {
break 'l_L_207;
} else {
}
t_204 = t_5[__nm_ix(t_205)].clone();
{ let __nm_s = t_204;
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_BatchChange::C0(__f0) => {
v_208 = __f0.clone();
t_209 = t_203.f_0.clone();
t_210 = t_203.f_1.clone();
t_211 = t_203.f_2.clone();
t_212 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_213 = t_203.f_0.clone();
t_214 = v_208.f_0.clone();
t_215 = k_std_map_has_414f7b2e_u(t_212, t_213, t_214);
if (t_215) != 0 {
t_216 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_217 = k_std_Tuple2_cmp_f6ab4395(t_216);
t_218 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_219 = (&*(t_217))(t_218);
t_220 = t_203.f_3.clone();
t_221 = v_208.f_0.clone();
t_222 = v_208.f_1.clone();
t_223 = k_strata_kernel_segments_BatchScope_key_9f4db964(t_222);
t_224 = Tstd_Tuple2_1d799ad8 { f_0: t_221, f_1: t_223 };
r_225 = k_std_map_insert_6f2c3a77_u(t_219, t_220, t_224, v_208);
} else {
r_225 = t_203.f_3.clone();
}
t_226 = t_203.f_4.clone();
t_227 = t_203.f_5.clone();
t_228 = t_203.f_6.clone();
r_244 = Tstrata_kernel_segments_SegmentTables { f_0: t_209, f_1: t_210, f_2: t_211, f_3: r_225, f_4: t_226, f_5: t_227, f_6: t_228 };
}
__nm_Tstrata_kernel_segments_BatchChange::C1(__f0, __f1) => {
v_229 = __f0.clone();
v_230 = __f1.clone();
t_231 = t_203.f_0.clone();
t_232 = t_203.f_1.clone();
t_233 = t_203.f_2.clone();
t_234 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_235 = k_std_Tuple2_cmp_f6ab4395(t_234);
t_236 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_237 = (&*(t_235))(t_236);
t_238 = t_203.f_3.clone();
t_239 = Tstd_Tuple2_1d799ad8 { f_0: v_229, f_1: v_230 };
t_240 = k_std_map_remove_1b464019_u(t_237, t_238, t_239);
t_241 = t_203.f_4.clone();
t_242 = t_203.f_5.clone();
t_243 = t_203.f_6.clone();
r_244 = Tstrata_kernel_segments_SegmentTables { f_0: t_231, f_1: t_232, f_2: t_233, f_3: t_240, f_4: t_241, f_5: t_242, f_6: t_243 };
}
_ => {
__nm_trap();
}
}
}
t_203 = r_244;
t_205 = (t_205).wrapping_add(1u64);
}
t_245 = t_203;
t_247 = 0u64;
t_248 = (t_4.len() as u64);
'l_L_249: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_247) >= (t_248)) as u8)) != 0 {
break 'l_L_249;
} else {
}
t_246 = t_4[__nm_ix(t_247)].clone();
t_250 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_251 = t_245.f_4.clone();
t_252 = k_std_set_insert_76d61f50_u(t_250, t_251, t_246);
t_245 = Tstrata_kernel_segments_SegmentTables { f_4: t_252, ..t_245 };
t_247 = (t_247).wrapping_add(1u64);
}
t_253 = t_245;
t_255 = 0u64;
t_256 = (t_3.len() as u64);
'l_L_257: loop {
__nm_tick("strata.kernel.segments.SegmentTables.apply");
if ((((t_255) >= (t_256)) as u8)) != 0 {
break 'l_L_257;
} else {
}
t_254 = t_3[__nm_ix(t_255)].clone();
t_258 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_259 = t_253.f_0.clone();
t_260 = t_254.f_0.clone();
t_261 = k_std_map_get_8ed3a841_u(t_258, t_259, t_260);
{ let __nm_s = t_261;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_269 = t_253.f_0.clone();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_262 = __f0.clone();
t_263 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_264 = t_253.f_0.clone();
t_265 = t_254.f_0.clone();
t_266 = t_254.f_1.clone();
t_267 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_266)) };
t_268 = Tstrata_kernel_segments_Segment { f_13: t_267, ..v_262 };
r_269 = k_std_map_insert_73906b2b_u(t_263, t_264, t_265, t_268);
}
_ => {
__nm_trap();
}
}
}
t_270 = t_253.f_1.clone();
t_271 = t_253.f_2.clone();
t_272 = t_253.f_3.clone();
t_273 = t_253.f_4.clone();
t_274 = t_253.f_5.clone();
t_275 = t_253.f_6.clone();
t_253 = Tstrata_kernel_segments_SegmentTables { f_0: r_269, f_1: t_270, f_2: t_271, f_3: t_272, f_4: t_273, f_5: t_274, f_6: t_275 };
t_255 = (t_255).wrapping_add(1u64);
}
t_276 = t_253.f_5.clone();
t_277 = a1.f_2.clone();
t_278 = k_std_array_concat_7cbc7642_u(t_276, t_277);
t_279 = Tstrata_kernel_segments_SegmentTables { f_5: t_278, ..t_253 };
t_280 = a1.f_11.clone();
{ let __nm_s = t_280;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
r_286 = t_279.f_6.clone();
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_281 = __f0.clone();
t_282 = t_279.f_6.clone();
t_283 = v_281.f_1.clone();
t_284 = (((t_282) < (t_283)) as u8);
if (t_284) != 0 {
r_285 = v_281.f_1.clone();
} else {
r_285 = t_279.f_6.clone();
}
r_286 = r_285;
}
_ => {
__nm_trap();
}
}
}
t_287 = Tstrata_kernel_segments_SegmentTables { f_6: r_286, ..t_279 };
r_290 = Tstd_Tuple2_f875893f { f_0: t_2, f_1: t_287 };
}
__nm_Tstrata_types_Result_8b9d1c78::C1(__f0) => {
v_288 = __f0.clone();
t_289 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_288)) };
r_290 = Tstd_Tuple2_f875893f { f_0: t_289, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
return r_290;
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_193(mut cp_196: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_194: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_195: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_197: u8 = 0u8;
t_194 = a0.f_0.clone();
t_195 = t_194.f_0.clone();
t_197 = k_strata_types_SegmentId_eq_70eafeff_u(t_195, cp_196);
return ((t_197) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_39(mut cp_42: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_e9b0dce8) -> u8 {
let mut t_40: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_41: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_43: u8 = 0u8;
t_40 = a0.f_0.clone();
t_41 = t_40.f_0.clone();
t_43 = k_strata_types_SegmentId_eq_70eafeff_u(t_41, cp_42);
return ((t_43) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_53(mut cp_56: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_c7fbaf3f) -> u8 {
let mut t_54: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_55: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_57: u8 = 0u8;
t_54 = a0.f_0.clone();
t_55 = t_54.f_0.clone();
t_57 = k_strata_types_SegmentId_eq_70eafeff_u(t_55, cp_56);
return ((t_57) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_app_ee9100c2_u_l_67(mut cp_70: Tstrata_types_SegmentId, mut a0: Tstd_Tuple2_a59ed162) -> u8 {
let mut t_68: Tstd_Tuple2_1d799ad8 = Tstd_Tuple2_1d799ad8::__nm_zero();
let mut t_69: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_71: u8 = 0u8;
t_68 = a0.f_0.clone();
t_69 = t_68.f_0.clone();
t_71 = k_strata_types_SegmentId_eq_70eafeff_u(t_69, cp_70);
return ((t_71) ^ (1u8));
}

pub fn k_strata_kernel_segments_SegmentTables_cat_670e44e8(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
let mut t_0: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
t_0 = a0.f_0.clone();
return k_std_map_values_488a60e1(t_0);
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentWrite| -> Tstrata_types_Result_8b9d1c78 { k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78>) };
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
let mut t_2: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_c648422f>> = Arc::new(Vec::new());
let mut t_4: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_5: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_6: Tstd_Tuple2_c648422f = Tstd_Tuple2_c648422f::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_11: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_13: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_14: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_15: u64 = 0u64;
let mut r_16: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_17: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_18: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> u8> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>);
let mut t_19: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_20: u8 = 0u8;
let mut t_21: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_22: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_27: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_35: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_36: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_37: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_38: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_39: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_40: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_41: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_42: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_43: u64 = 0u64;
let mut t_44: u64 = 0u64;
let mut t_46: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_47: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_48: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_49: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_51: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_53: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut x_54: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_55: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>);
let mut t_56: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_61: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_68: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_69: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_70: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_71: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_72: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_73: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_74: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_75: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_76: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_77: u64 = 0u64;
let mut t_78: u64 = 0u64;
let mut t_80: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_81: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_82: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_83: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_84: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_85: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_86: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut x_88: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_89: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_91: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_92: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut x_94: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_95: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>);
let mut t_96: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_97: u8 = 0u8;
let mut t_98: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_99: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_100: u8 = 0u8;
let mut t_101: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_104: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_111: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_112: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_113: Arc<str> = Arc::<str>::from("");
let mut t_114: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_115: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_122: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_123: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_124: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_125: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_126: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_127: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_128: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut t_129: u64 = 0u64;
let mut t_130: u64 = 0u64;
let mut t_131: u8 = 0u8;
let mut t_132: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_133: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_134: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_135: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_136: u64 = 0u64;
let mut t_137: u64 = 0u64;
let mut t_139: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_140: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_141: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_142: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_143: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_144: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_145: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_146: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut x_147: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_148: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_149: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_150: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_151: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_152: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut x_153: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_154: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>);
let mut t_155: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_156: u8 = 0u8;
let mut t_157: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_158: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_159: u8 = 0u8;
let mut t_160: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_163: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Arc<str> = Arc::<str>::from("");
let mut t_168: Arc<str> = Arc::<str>::from("");
let mut t_169: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_170: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_171: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_174: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Arc<str> = Arc::<str>::from("");
let mut t_179: Arc<str> = Arc::<str>::from("");
let mut t_180: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_181: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_182: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_183: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_184: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_185: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_186: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut t_187: u64 = 0u64;
let mut t_188: Big = Big::default();
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: u64 = 0u64;
let mut t_191: Big = Big::default();
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Arc<str> = Arc::<str>::from("");
let mut t_195: Arc<str> = Arc::<str>::from("");
let mut t_196: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_197: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut r_198: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_199: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_200: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_201: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_202: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
t_2 = a0.f_0.clone();
t_3 = k_std_map_entries_3845c0df(t_2);
t_4 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_10 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_11 = cp_1.f_0.clone();
t_12 = t_6.f_0.clone();
t_13 = k_std_map_get_8ed3a841_u(t_10, t_11, t_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_16 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_14 = __f0.clone();
t_15 = v_14.f_4.clone();
r_16 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
t_18 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> u8> { k_std_eq_u64_3c6fe15f(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>) };
t_19 = t_6.f_1.clone();
t_20 = k_std_Option_eq_9945b480_u(t_18, x_17.clone(), t_19);
if (t_20) != 0 {
r_35 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_21 = t_6.f_0.clone();
t_22 = t_21.f_0.clone();
t_23 = k_strata_kernel_debug_types_Uuid_92683a93(t_22);
t_24 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_25 = k_strata_kernel_debug_option_c8c442a3_u(t_24, x_17);
t_26 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_27 = t_6.f_1.clone();
t_28 = k_strata_kernel_debug_option_c8c442a3_u(t_26, t_27);
t_29 = __nm_cat(&*(Arc::<str>::from(", the decision saw ")), &*(t_28));
t_30 = __nm_cat(&*(t_25), &*(t_29));
t_31 = __nm_cat(&*(Arc::<str>::from(" is at version ")), &*(t_30));
t_32 = __nm_cat(&*(t_23), &*(t_31));
t_33 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_32));
t_34 = Tstrata_kernel_segments_WriteConflict { f_0: t_33 };
r_35 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_34)) };
}
r_37 = r_35;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_36 = __f0.clone();
r_37 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_36)) };
}
_ => {
__nm_trap();
}
}
}
t_5 = r_37;
t_7 = (t_7).wrapping_add(1u64);
}
x_38 = t_5;
{ let __nm_s = x_38;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_39 = a0.f_5.clone();
t_40 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_41 = t_40;
t_43 = 0u64;
t_44 = (t_39.len() as u64);
'l_L_45: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
t_42 = t_39[__nm_ix(t_43)].clone();
{ let __nm_s = t_41;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_46 = t_42.f_0.clone();
t_47 = t_42.f_1.clone();
x_48 = Tstd_Tuple2_8b48a8ec { f_0: t_46, f_1: t_47 };
t_49 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_50 = k_std_Tuple2_cmp_4dab94eb(t_49);
t_51 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_52 = (&*(t_50))(t_51);
t_53 = cp_1.f_1.clone();
x_54 = k_std_map_get_3c6714a7_u(t_52, t_53, x_48);
t_55 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_56 = t_42.f_2.clone();
t_57 = k_std_Option_eq_730f7d7b_u(t_55, x_54, t_56);
if (t_57) != 0 {
r_68 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_58 = t_42.f_1.clone();
t_59 = t_58.f_0.clone();
t_60 = t_42.f_0.clone();
t_61 = t_60.f_0.clone();
t_62 = k_strata_kernel_debug_types_Uuid_92683a93(t_61);
t_63 = __nm_cat(&*(t_62), &*(Arc::<str>::from(" changed since it was read")));
t_64 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_63));
t_65 = __nm_cat(&*(t_59), &*(t_64));
t_66 = __nm_cat(&*(Arc::<str>::from("the membership of ")), &*(t_65));
t_67 = Tstrata_kernel_segments_WriteConflict { f_0: t_66 };
r_68 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_67)) };
}
r_70 = r_68;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_69 = __f0.clone();
r_70 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_69)) };
}
_ => {
__nm_trap();
}
}
}
t_41 = r_70;
t_43 = (t_43).wrapping_add(1u64);
}
x_71 = t_41;
{ let __nm_s = x_71;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_72 = a0.f_11.clone();
{ let __nm_s = t_72;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
t_73 = a0.f_1.clone();
t_74 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_75 = t_74;
t_77 = 0u64;
t_78 = (t_73.len() as u64);
'l_L_79: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = t_73[__nm_ix(t_77)].clone();
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_80 = t_76.f_0.clone();
t_81 = t_76.f_1.clone();
x_82 = Tstd_Tuple2_8b48a8ec { f_0: t_80, f_1: t_81 };
t_83 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_84 = k_std_Tuple2_cmp_4dab94eb(t_83);
t_85 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_86 = (&*(t_84))(t_85);
t_87 = cp_1.f_1.clone();
x_88 = k_std_map_get_3c6714a7_u(t_86, t_87, x_82.clone());
t_89 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_90 = k_std_Tuple2_cmp_4dab94eb(t_89);
t_91 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_92 = (&*(t_90))(t_91);
t_93 = cp_1.f_2.clone();
x_94 = k_std_map_get_ddb72bdb_u(t_92, t_93, x_82);
t_95 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_96 = t_76.f_2.clone();
t_97 = k_std_Option_eq_730f7d7b_u(t_95, x_88, t_96);
if (t_97) != 0 {
t_98 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_99 = t_76.f_3.clone();
t_100 = k_std_Option_eq_39d8a494_u(t_98, x_94, t_99);
if (t_100) != 0 {
r_111 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_101 = t_76.f_1.clone();
t_102 = t_101.f_0.clone();
t_103 = t_76.f_0.clone();
t_104 = t_103.f_0.clone();
t_105 = k_strata_kernel_debug_types_Uuid_92683a93(t_104);
t_106 = __nm_cat(&*(t_105), &*(Arc::<str>::from(" changed since they were read")));
t_107 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_106));
t_108 = __nm_cat(&*(t_102), &*(t_107));
t_109 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_108));
t_110 = Tstrata_kernel_segments_WriteConflict { f_0: t_109 };
r_111 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_110)) };
}
r_122 = r_111;
} else {
t_112 = t_76.f_1.clone();
t_113 = t_112.f_0.clone();
t_114 = t_76.f_0.clone();
t_115 = t_114.f_0.clone();
t_116 = k_strata_kernel_debug_types_Uuid_92683a93(t_115);
t_117 = __nm_cat(&*(t_116), &*(Arc::<str>::from(" changed since they were read")));
t_118 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_117));
t_119 = __nm_cat(&*(t_113), &*(t_118));
t_120 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_119));
t_121 = Tstrata_kernel_segments_WriteConflict { f_0: t_120 };
r_122 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_121)) };
}
r_124 = r_122;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_123 = __f0.clone();
r_124 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_123)) };
}
_ => {
__nm_trap();
}
}
}
t_75 = r_124;
t_77 = (t_77).wrapping_add(1u64);
}
x_125 = t_75;
{ let __nm_s = x_125;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_127 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_126 = __f0.clone();
r_127 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_126)) };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_127;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_128 = __f0.clone();
t_129 = cp_1.f_6.clone();
t_130 = v_128.f_0.clone();
t_131 = (((t_129) == (t_130)) as u8);
if (t_131) != 0 {
t_132 = a0.f_1.clone();
t_133 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_134 = t_133;
t_136 = 0u64;
t_137 = (t_132.len() as u64);
'l_L_138: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_136) >= (t_137)) as u8)) != 0 {
break 'l_L_138;
} else {
}
t_135 = t_132[__nm_ix(t_136)].clone();
{ let __nm_s = t_134;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_139 = t_135.f_0.clone();
t_140 = t_135.f_1.clone();
x_141 = Tstd_Tuple2_8b48a8ec { f_0: t_139, f_1: t_140 };
t_142 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_143 = k_std_Tuple2_cmp_4dab94eb(t_142);
t_144 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_145 = (&*(t_143))(t_144);
t_146 = cp_1.f_1.clone();
x_147 = k_std_map_get_3c6714a7_u(t_145, t_146, x_141.clone());
t_148 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_149 = k_std_Tuple2_cmp_4dab94eb(t_148);
t_150 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_151 = (&*(t_149))(t_150);
t_152 = cp_1.f_2.clone();
x_153 = k_std_map_get_ddb72bdb_u(t_151, t_152, x_141);
t_154 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_155 = t_135.f_2.clone();
t_156 = k_std_Option_eq_730f7d7b_u(t_154, x_147, t_155);
if (t_156) != 0 {
t_157 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_158 = t_135.f_3.clone();
t_159 = k_std_Option_eq_39d8a494_u(t_157, x_153, t_158);
if (t_159) != 0 {
r_170 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_160 = t_135.f_1.clone();
t_161 = t_160.f_0.clone();
t_162 = t_135.f_0.clone();
t_163 = t_162.f_0.clone();
t_164 = k_strata_kernel_debug_types_Uuid_92683a93(t_163);
t_165 = __nm_cat(&*(t_164), &*(Arc::<str>::from(" changed since they were read")));
t_166 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_165));
t_167 = __nm_cat(&*(t_161), &*(t_166));
t_168 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_167));
t_169 = Tstrata_kernel_segments_WriteConflict { f_0: t_168 };
r_170 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_169)) };
}
r_181 = r_170;
} else {
t_171 = t_135.f_1.clone();
t_172 = t_171.f_0.clone();
t_173 = t_135.f_0.clone();
t_174 = t_173.f_0.clone();
t_175 = k_strata_kernel_debug_types_Uuid_92683a93(t_174);
t_176 = __nm_cat(&*(t_175), &*(Arc::<str>::from(" changed since they were read")));
t_177 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_176));
t_178 = __nm_cat(&*(t_172), &*(t_177));
t_179 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_178));
t_180 = Tstrata_kernel_segments_WriteConflict { f_0: t_179 };
r_181 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_180)) };
}
r_183 = r_181;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_182 = __f0.clone();
r_183 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_182)) };
}
_ => {
__nm_trap();
}
}
}
t_134 = r_183;
t_136 = (t_136).wrapping_add(1u64);
}
x_184 = t_134;
{ let __nm_s = x_184;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_186 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_185 = __f0.clone();
r_186 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_185)) };
}
_ => {
__nm_trap();
}
}
}
r_197 = r_186;
} else {
t_187 = cp_1.f_6.clone();
t_188 = __nm_bofu(((t_187) as u128));
t_189 = __nm_bdec(t_188);
t_190 = v_128.f_0.clone();
t_191 = __nm_bofu(((t_190) as u128));
t_192 = __nm_bdec(t_191);
t_193 = __nm_cat(&*(Arc::<str>::from(", the decision saw ")), &*(t_192));
t_194 = __nm_cat(&*(t_189), &*(t_193));
t_195 = __nm_cat(&*(Arc::<str>::from("the event log is handed on up to ")), &*(t_194));
t_196 = Tstrata_kernel_segments_WriteConflict { f_0: t_195 };
r_197 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(t_196)) };
}
r_198 = r_197;
}
_ => {
__nm_trap();
}
}
}
r_200 = r_198;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_199 = __f0.clone();
r_200 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
r_202 = r_200;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_201 = __f0.clone();
r_202 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_201)) };
}
_ => {
__nm_trap();
}
}
}
return r_202;
}

pub fn k_strata_kernel_segments_SegmentTables_che_8a2f0b22_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Tstrata_kernel_segments_SegmentWrite) -> Tstrata_types_Result_8b9d1c78 {
let mut t_0: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_c648422f>> = Arc::new(Vec::new());
let mut t_2: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_3: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_4: Tstd_Tuple2_c648422f = Tstd_Tuple2_c648422f::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Map_4e3826ac = Tstd_Map_4e3826ac::__nm_zero();
let mut t_10: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_11: Tstd_Option_156801cc = Tstd_Option_156801cc::__nm_zero();
let mut v_12: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_13: u64 = 0u64;
let mut r_14: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut x_15: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_16: Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>> = (Arc::new(|_p0: u64| -> Arc<dyn Fn(u64) -> u8> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>);
let mut t_17: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_18: u8 = 0u8;
let mut t_19: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_20: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<dyn Fn(u64) -> Arc<str>> = (Arc::new(|_p0: u64| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(u64) -> Arc<str>>);
let mut t_25: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_33: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_34: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_35: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_36: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_37: Arc<Vec<Tstrata_kernel_segments_MembershipChange>> = Arc::new(Vec::new());
let mut t_38: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_39: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_40: Tstrata_kernel_segments_MembershipChange = Tstrata_kernel_segments_MembershipChange::__nm_zero();
let mut t_41: u64 = 0u64;
let mut t_42: u64 = 0u64;
let mut t_44: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_45: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_46: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_47: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_48: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_49: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_51: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut x_52: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>);
let mut t_54: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_55: u8 = 0u8;
let mut t_56: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_59: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: Arc<str> = Arc::<str>::from("");
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Arc<str> = Arc::<str>::from("");
let mut t_65: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_66: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_67: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_68: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_69: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_70: Tstd_Option_52fe3950 = Tstd_Option_52fe3950::__nm_zero();
let mut t_71: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_72: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_73: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_74: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_75: u64 = 0u64;
let mut t_76: u64 = 0u64;
let mut t_78: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_79: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_80: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_81: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_82: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_83: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_84: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_85: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut x_86: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_87: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_88: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_89: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_90: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_91: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut x_92: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_93: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>);
let mut t_94: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_95: u8 = 0u8;
let mut t_96: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_97: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_98: u8 = 0u8;
let mut t_99: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_102: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Arc<str> = Arc::<str>::from("");
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut t_108: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_109: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_110: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_113: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_114: Arc<str> = Arc::<str>::from("");
let mut t_115: Arc<str> = Arc::<str>::from("");
let mut t_116: Arc<str> = Arc::<str>::from("");
let mut t_117: Arc<str> = Arc::<str>::from("");
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_120: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_121: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_122: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_123: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_124: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_125: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_126: Tstd_Tuple2_e9b2764b = Tstd_Tuple2_e9b2764b::__nm_zero();
let mut t_127: u64 = 0u64;
let mut t_128: u64 = 0u64;
let mut t_129: u8 = 0u8;
let mut t_130: Arc<Vec<Tstrata_kernel_segments_Seen>> = Arc::new(Vec::new());
let mut t_131: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_132: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_133: Tstrata_kernel_segments_Seen = Tstrata_kernel_segments_Seen::__nm_zero();
let mut t_134: u64 = 0u64;
let mut t_135: u64 = 0u64;
let mut t_137: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_138: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_139: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_140: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_141: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_142: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_143: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_144: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut x_145: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_146: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_147: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_148: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_149: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_150: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut x_151: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_152: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>> = (Arc::new(|_p0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>);
let mut t_153: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut t_154: u8 = 0u8;
let mut t_155: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>> = (Arc::new(|_p0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>);
let mut t_156: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut t_157: u8 = 0u8;
let mut t_158: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_159: Arc<str> = Arc::<str>::from("");
let mut t_160: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_161: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Arc<str> = Arc::<str>::from("");
let mut t_165: Arc<str> = Arc::<str>::from("");
let mut t_166: Arc<str> = Arc::<str>::from("");
let mut t_167: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_168: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut t_169: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_172: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Arc<str> = Arc::<str>::from("");
let mut t_176: Arc<str> = Arc::<str>::from("");
let mut t_177: Arc<str> = Arc::<str>::from("");
let mut t_178: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_179: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_180: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_181: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut x_182: Tstd_Option_e5ee5a06 = Tstd_Option_e5ee5a06::__nm_zero();
let mut v_183: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_184: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut t_185: u64 = 0u64;
let mut t_186: Big = Big::default();
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: u64 = 0u64;
let mut t_189: Big = Big::default();
let mut t_190: Arc<str> = Arc::<str>::from("");
let mut t_191: Arc<str> = Arc::<str>::from("");
let mut t_192: Arc<str> = Arc::<str>::from("");
let mut t_193: Arc<str> = Arc::<str>::from("");
let mut t_194: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_195: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut r_196: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_197: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_198: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
let mut v_199: Tstrata_kernel_segments_WriteConflict = Tstrata_kernel_segments_WriteConflict::__nm_zero();
let mut r_200: Tstrata_types_Result_8b9d1c78 = Tstrata_types_Result_8b9d1c78::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = k_std_map_entries_3845c0df(t_0);
t_2 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_9 = a0.f_0.clone();
t_10 = t_4.f_0.clone();
t_11 = k_std_map_get_8ed3a841_u(t_8, t_9, t_10);
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_14 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
v_12 = __f0.clone();
t_13 = v_12.f_4.clone();
r_14 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_13)) };
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
t_16 = { (Arc::new(move |_a0: u64| -> Arc<dyn Fn(u64) -> u8> { k_std_eq_u64_3c6fe15f(_a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(u64) -> u8>>) };
t_17 = t_4.f_1.clone();
t_18 = k_std_Option_eq_9945b480_u(t_16, x_15.clone(), t_17);
if (t_18) != 0 {
r_33 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_19 = t_4.f_0.clone();
t_20 = t_19.f_0.clone();
t_21 = k_strata_kernel_debug_types_Uuid_92683a93(t_20);
t_22 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_23 = k_strata_kernel_debug_option_c8c442a3_u(t_22, x_15);
t_24 = { (Arc::new(move |_a0: u64| -> Arc<str> { k_strata_kernel_debug_u64_e56c4624(_a0) }) as Arc<dyn Fn(u64) -> Arc<str>>) };
t_25 = t_4.f_1.clone();
t_26 = k_strata_kernel_debug_option_c8c442a3_u(t_24, t_25);
t_27 = __nm_cat(&*(Arc::<str>::from(", the decision saw ")), &*(t_26));
t_28 = __nm_cat(&*(t_23), &*(t_27));
t_29 = __nm_cat(&*(Arc::<str>::from(" is at version ")), &*(t_28));
t_30 = __nm_cat(&*(t_21), &*(t_29));
t_31 = __nm_cat(&*(Arc::<str>::from("segment ")), &*(t_30));
t_32 = Tstrata_kernel_segments_WriteConflict { f_0: t_31 };
r_33 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_32)) };
}
r_35 = r_33;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_34 = __f0.clone();
r_35 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_35;
t_5 = (t_5).wrapping_add(1u64);
}
x_36 = t_3;
{ let __nm_s = x_36;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_37 = a1.f_5.clone();
t_38 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_39 = t_38;
t_41 = 0u64;
t_42 = (t_37.len() as u64);
'l_L_43: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_41) >= (t_42)) as u8)) != 0 {
break 'l_L_43;
} else {
}
t_40 = t_37[__nm_ix(t_41)].clone();
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_44 = t_40.f_0.clone();
t_45 = t_40.f_1.clone();
x_46 = Tstd_Tuple2_8b48a8ec { f_0: t_44, f_1: t_45 };
t_47 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_48 = k_std_Tuple2_cmp_4dab94eb(t_47);
t_49 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_50 = (&*(t_48))(t_49);
t_51 = a0.f_1.clone();
x_52 = k_std_map_get_3c6714a7_u(t_50, t_51, x_46);
t_53 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_54 = t_40.f_2.clone();
t_55 = k_std_Option_eq_730f7d7b_u(t_53, x_52, t_54);
if (t_55) != 0 {
r_66 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_56 = t_40.f_1.clone();
t_57 = t_56.f_0.clone();
t_58 = t_40.f_0.clone();
t_59 = t_58.f_0.clone();
t_60 = k_strata_kernel_debug_types_Uuid_92683a93(t_59);
t_61 = __nm_cat(&*(t_60), &*(Arc::<str>::from(" changed since it was read")));
t_62 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_61));
t_63 = __nm_cat(&*(t_57), &*(t_62));
t_64 = __nm_cat(&*(Arc::<str>::from("the membership of ")), &*(t_63));
t_65 = Tstrata_kernel_segments_WriteConflict { f_0: t_64 };
r_66 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_65)) };
}
r_68 = r_66;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_67 = __f0.clone();
r_68 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_67)) };
}
_ => {
__nm_trap();
}
}
}
t_39 = r_68;
t_41 = (t_41).wrapping_add(1u64);
}
x_69 = t_39;
{ let __nm_s = x_69;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_70 = a1.f_11.clone();
{ let __nm_s = t_70;
match &*__nm_s.v {
__nm_Tstd_Option_52fe3950::C0 => {
t_71 = a1.f_1.clone();
t_72 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_73 = t_72;
t_75 = 0u64;
t_76 = (t_71.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_71[__nm_ix(t_75)].clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_78 = t_74.f_0.clone();
t_79 = t_74.f_1.clone();
x_80 = Tstd_Tuple2_8b48a8ec { f_0: t_78, f_1: t_79 };
t_81 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_82 = k_std_Tuple2_cmp_4dab94eb(t_81);
t_83 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_84 = (&*(t_82))(t_83);
t_85 = a0.f_1.clone();
x_86 = k_std_map_get_3c6714a7_u(t_84, t_85, x_80.clone());
t_87 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_88 = k_std_Tuple2_cmp_4dab94eb(t_87);
t_89 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_90 = (&*(t_88))(t_89);
t_91 = a0.f_2.clone();
x_92 = k_std_map_get_ddb72bdb_u(t_90, t_91, x_80);
t_93 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_94 = t_74.f_2.clone();
t_95 = k_std_Option_eq_730f7d7b_u(t_93, x_86, t_94);
if (t_95) != 0 {
t_96 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_97 = t_74.f_3.clone();
t_98 = k_std_Option_eq_39d8a494_u(t_96, x_92, t_97);
if (t_98) != 0 {
r_109 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_99 = t_74.f_1.clone();
t_100 = t_99.f_0.clone();
t_101 = t_74.f_0.clone();
t_102 = t_101.f_0.clone();
t_103 = k_strata_kernel_debug_types_Uuid_92683a93(t_102);
t_104 = __nm_cat(&*(t_103), &*(Arc::<str>::from(" changed since they were read")));
t_105 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_104));
t_106 = __nm_cat(&*(t_100), &*(t_105));
t_107 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_106));
t_108 = Tstrata_kernel_segments_WriteConflict { f_0: t_107 };
r_109 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_108)) };
}
r_120 = r_109;
} else {
t_110 = t_74.f_1.clone();
t_111 = t_110.f_0.clone();
t_112 = t_74.f_0.clone();
t_113 = t_112.f_0.clone();
t_114 = k_strata_kernel_debug_types_Uuid_92683a93(t_113);
t_115 = __nm_cat(&*(t_114), &*(Arc::<str>::from(" changed since they were read")));
t_116 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_115));
t_117 = __nm_cat(&*(t_111), &*(t_116));
t_118 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_117));
t_119 = Tstrata_kernel_segments_WriteConflict { f_0: t_118 };
r_120 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_119)) };
}
r_122 = r_120;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_121 = __f0.clone();
r_122 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_121)) };
}
_ => {
__nm_trap();
}
}
}
t_73 = r_122;
t_75 = (t_75).wrapping_add(1u64);
}
x_123 = t_73;
{ let __nm_s = x_123;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_125 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_124 = __f0.clone();
r_125 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_124)) };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_125;
}
__nm_Tstd_Option_52fe3950::C1(__f0) => {
v_126 = __f0.clone();
t_127 = a0.f_6.clone();
t_128 = v_126.f_0.clone();
t_129 = (((t_127) == (t_128)) as u8);
if (t_129) != 0 {
t_130 = a1.f_1.clone();
t_131 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
t_132 = t_131;
t_134 = 0u64;
t_135 = (t_130.len() as u64);
'l_L_136: loop {
__nm_tick("strata.kernel.segments.SegmentTables.check");
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = t_130[__nm_ix(t_134)].clone();
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
t_137 = t_133.f_0.clone();
t_138 = t_133.f_1.clone();
x_139 = Tstd_Tuple2_8b48a8ec { f_0: t_137, f_1: t_138 };
t_140 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_141 = k_std_Tuple2_cmp_4dab94eb(t_140);
t_142 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_143 = (&*(t_141))(t_142);
t_144 = a0.f_1.clone();
x_145 = k_std_map_get_3c6714a7_u(t_143, t_144, x_139.clone());
t_146 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_147 = k_std_Tuple2_cmp_4dab94eb(t_146);
t_148 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_149 = (&*(t_147))(t_148);
t_150 = a0.f_2.clone();
x_151 = k_std_map_get_ddb72bdb_u(t_149, t_150, x_139);
t_152 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8> { k_strata_kernel_segments_Membership_eq_5c9d9b75(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>>) };
t_153 = t_133.f_2.clone();
t_154 = k_std_Option_eq_730f7d7b_u(t_152, x_145, t_153);
if (t_154) != 0 {
t_155 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_156 = t_133.f_3.clone();
t_157 = k_std_Option_eq_39d8a494_u(t_155, x_151, t_156);
if (t_157) != 0 {
r_168 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C0) };
} else {
t_158 = t_133.f_1.clone();
t_159 = t_158.f_0.clone();
t_160 = t_133.f_0.clone();
t_161 = t_160.f_0.clone();
t_162 = k_strata_kernel_debug_types_Uuid_92683a93(t_161);
t_163 = __nm_cat(&*(t_162), &*(Arc::<str>::from(" changed since they were read")));
t_164 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_163));
t_165 = __nm_cat(&*(t_159), &*(t_164));
t_166 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_165));
t_167 = Tstrata_kernel_segments_WriteConflict { f_0: t_166 };
r_168 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_167)) };
}
r_179 = r_168;
} else {
t_169 = t_133.f_1.clone();
t_170 = t_169.f_0.clone();
t_171 = t_133.f_0.clone();
t_172 = t_171.f_0.clone();
t_173 = k_strata_kernel_debug_types_Uuid_92683a93(t_172);
t_174 = __nm_cat(&*(t_173), &*(Arc::<str>::from(" changed since they were read")));
t_175 = __nm_cat(&*(Arc::<str>::from(" in ")), &*(t_174));
t_176 = __nm_cat(&*(t_170), &*(t_175));
t_177 = __nm_cat(&*(Arc::<str>::from("the rows of ")), &*(t_176));
t_178 = Tstrata_kernel_segments_WriteConflict { f_0: t_177 };
r_179 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(t_178)) };
}
r_181 = r_179;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_180 = __f0.clone();
r_181 = Tstd_Option_e5ee5a06 { v: Arc::new(__nm_Tstd_Option_e5ee5a06::C1(v_180)) };
}
_ => {
__nm_trap();
}
}
}
t_132 = r_181;
t_134 = (t_134).wrapping_add(1u64);
}
x_182 = t_132;
{ let __nm_s = x_182;
match &*__nm_s.v {
__nm_Tstd_Option_e5ee5a06::C0 => {
r_184 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C0(0u8)) };
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_183 = __f0.clone();
r_184 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_183)) };
}
_ => {
__nm_trap();
}
}
}
r_195 = r_184;
} else {
t_185 = a0.f_6.clone();
t_186 = __nm_bofu(((t_185) as u128));
t_187 = __nm_bdec(t_186);
t_188 = v_126.f_0.clone();
t_189 = __nm_bofu(((t_188) as u128));
t_190 = __nm_bdec(t_189);
t_191 = __nm_cat(&*(Arc::<str>::from(", the decision saw ")), &*(t_190));
t_192 = __nm_cat(&*(t_187), &*(t_191));
t_193 = __nm_cat(&*(Arc::<str>::from("the event log is handed on up to ")), &*(t_192));
t_194 = Tstrata_kernel_segments_WriteConflict { f_0: t_193 };
r_195 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(t_194)) };
}
r_196 = r_195;
}
_ => {
__nm_trap();
}
}
}
r_198 = r_196;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_197 = __f0.clone();
r_198 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_197)) };
}
_ => {
__nm_trap();
}
}
}
r_200 = r_198;
}
__nm_Tstd_Option_e5ee5a06::C1(__f0) => {
v_199 = __f0.clone();
r_200 = Tstrata_types_Result_8b9d1c78 { v: Arc::new(__nm_Tstrata_types_Result_8b9d1c78::C1(v_199)) };
}
_ => {
__nm_trap();
}
}
}
return r_200;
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

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>> { k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_0(mut cp_32: Tstrata_kernel_segments_SegmentTables, mut a0: u64) -> Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>> {
return { let __c0 = cp_32; let __c1 = a0; (Arc::new(move |_a0: Big| -> Arc<Vec<Tstd_Tuple2_38149f98>> { k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<Vec<Tstd_Tuple2_38149f98>>>) };
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_l_1(mut cp_2: Tstrata_kernel_segments_SegmentTables, mut cp_15: u64, mut a0: Big) -> Arc<Vec<Tstd_Tuple2_38149f98>> {
let mut t_3: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_4: Big = Big::default();
let mut t_5: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_695b2d58 = Tstd_Tuple2_695b2d58::__nm_zero();
let mut t_7: Tstd_Tuple2_695b2d58 = Tstd_Tuple2_695b2d58::__nm_zero();
let mut t_8: Tstrata_kernel_segments_SegmentEvent = Tstrata_kernel_segments_SegmentEvent::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut t_20: u8 = 0u8;
let mut t_21: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: u8 = 0u8;
let mut t_24: u8 = 0u8;
let mut t_25: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Big = Big::default();
let mut t_29: u64 = 0u64;
let mut t_30: Tstd_Tuple2_38149f98 = Tstd_Tuple2_38149f98::__nm_zero();
let mut r_31: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
t_3 = cp_2.f_5.clone();
t_4 = Big::S(0i64);
t_5 = Arc::new(Vec::<Tstd_Tuple2_38149f98>::new());
t_6 = Tstd_Tuple2_695b2d58 { f_0: t_4, f_1: t_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_3.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.SegmentTables.events_after");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_3[__nm_ix(t_9)].clone();
t_12 = t_7.f_0.clone();
t_13 = Big::S(1i64);
t_14 = __nm_badd(t_12, t_13);
t_16 = t_7.f_0.clone();
t_17 = Big::S(1i64);
t_18 = __nm_badd(t_16, t_17);
if (((__nm_blt(t_18.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_18.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_19 = ((__nm_btos(t_18)) as u64);
t_20 = (((cp_15) < (t_19)) as u8);
t_21 = t_7.f_1.clone();
t_22 = __nm_bofu((((t_21.len() as u64)) as u128));
t_23 = __nm_blt(t_22, a0.clone());
t_24 = ((t_20) & (t_23));
if (t_24) != 0 {
t_25 = t_7.f_1.clone();
t_26 = t_7.f_0.clone();
t_27 = Big::S(1i64);
t_28 = __nm_badd(t_26, t_27);
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_28.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_29 = ((__nm_btos(t_28)) as u64);
t_30 = Tstd_Tuple2_38149f98 { f_0: t_29, f_1: t_8 };
r_31 = { let mut __t = t_25; let __v = t_30; __nm_push("strata.kernel.segments.SegmentTables.events_after", &mut __t, __v); __t };
} else {
r_31 = t_7.f_1.clone();
}
t_7 = Tstd_Tuple2_695b2d58 { f_0: t_14, f_1: r_31 };
t_9 = (t_9).wrapping_add(1u64);
}
return t_7.f_1.clone();
}

pub fn k_strata_kernel_segments_SegmentTables_eve_0615ee61_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: u64, mut a2: Big) -> Arc<Vec<Tstd_Tuple2_38149f98>> {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
let mut t_3: Tstd_Tuple2_695b2d58 = Tstd_Tuple2_695b2d58::__nm_zero();
let mut t_4: Tstd_Tuple2_695b2d58 = Tstd_Tuple2_695b2d58::__nm_zero();
let mut t_5: Tstrata_kernel_segments_SegmentEvent = Tstrata_kernel_segments_SegmentEvent::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut t_16: u8 = 0u8;
let mut t_17: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: u8 = 0u8;
let mut t_21: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut t_26: Tstd_Tuple2_38149f98 = Tstd_Tuple2_38149f98::__nm_zero();
let mut r_27: Arc<Vec<Tstd_Tuple2_38149f98>> = Arc::new(Vec::new());
t_0 = a0.f_5.clone();
t_1 = Big::S(0i64);
t_2 = Arc::new(Vec::<Tstd_Tuple2_38149f98>::new());
t_3 = Tstd_Tuple2_695b2d58 { f_0: t_1, f_1: t_2 };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_0.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.SegmentTables.events_after");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_0[__nm_ix(t_6)].clone();
t_9 = t_4.f_0.clone();
t_10 = Big::S(1i64);
t_11 = __nm_badd(t_9, t_10);
t_12 = t_4.f_0.clone();
t_13 = Big::S(1i64);
t_14 = __nm_badd(t_12, t_13);
if (((__nm_blt(t_14.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_14.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_15 = ((__nm_btos(t_14)) as u64);
t_16 = (((a1) < (t_15)) as u8);
t_17 = t_4.f_1.clone();
t_18 = __nm_bofu((((t_17.len() as u64)) as u128));
t_19 = __nm_blt(t_18, a2.clone());
t_20 = ((t_16) & (t_19));
if (t_20) != 0 {
t_21 = t_4.f_1.clone();
t_22 = t_4.f_0.clone();
t_23 = Big::S(1i64);
t_24 = __nm_badd(t_22, t_23);
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_24.clone())))) != 0 {
__nm_fail("strata.kernel.segments.SegmentTables.events_after", &*(Arc::<str>::from("u64 out of range")));
} else {
}
t_25 = ((__nm_btos(t_24)) as u64);
t_26 = Tstd_Tuple2_38149f98 { f_0: t_25, f_1: t_5 };
r_27 = { let mut __t = t_21; let __v = t_26; __nm_push("strata.kernel.segments.SegmentTables.events_after", &mut __t, __v); __t };
} else {
r_27 = t_4.f_1.clone();
}
t_4 = Tstd_Tuple2_695b2d58 { f_0: t_11, f_1: r_27 };
t_6 = (t_6).wrapping_add(1u64);
}
return t_4.f_1.clone();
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

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c(mut a0: Tstrata_kernel_segments_SegmentTables) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_8b48a8ec>>| -> Tstrata_kernel_segments_Rows { k_strata_kernel_segments_SegmentTables_row_862ec45c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows>) };
}

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c_l_0(mut cp_1: Tstrata_kernel_segments_SegmentTables, mut a0: Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows {
let mut t_2: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_3: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_4: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_5: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Rows = Tstrata_kernel_segments_Rows::__nm_zero();
let mut t_7: Tstrata_kernel_segments_Rows = Tstrata_kernel_segments_Rows::__nm_zero();
let mut t_8: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_14: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_16: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_17: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_18: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_20: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_21: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_22: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_23: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut v_24: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_27: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_29: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut r_30: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_31: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_33: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_36: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_37: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_38: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_40: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_42: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut r_43: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_44: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_45: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_46: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_47: u8 = 0u8;
let mut t_48: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_49: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_51: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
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
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_13 = k_std_Tuple2_cmp_4dab94eb(t_12);
t_14 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_15 = (&*(t_13))(t_14);
t_16 = t_7.f_0.clone();
t_17 = k_std_set_insert_0b86739c_u(t_15, t_16, t_8.clone());
t_18 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_19 = k_std_Tuple2_cmp_4dab94eb(t_18);
t_20 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_21 = (&*(t_19))(t_20);
t_22 = cp_1.f_1.clone();
t_23 = k_std_map_get_3c6714a7_u(t_21, t_22, t_8.clone());
{ let __nm_s = t_23;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_30 = t_7.f_1.clone();
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_24 = __f0.clone();
t_25 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_26 = k_std_Tuple2_cmp_4dab94eb(t_25);
t_27 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_28 = (&*(t_26))(t_27);
t_29 = t_7.f_1.clone();
r_30 = k_std_map_insert_a0145e2a_u(t_28, t_29, t_8.clone(), v_24);
}
_ => {
__nm_trap();
}
}
}
t_31 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_32 = k_std_Tuple2_cmp_4dab94eb(t_31);
t_33 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_34 = (&*(t_32))(t_33);
t_35 = cp_1.f_2.clone();
t_36 = k_std_map_get_ddb72bdb_u(t_34, t_35, t_8.clone());
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_43 = t_7.f_2.clone();
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_37 = __f0.clone();
t_38 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_39 = k_std_Tuple2_cmp_4dab94eb(t_38);
t_40 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_41 = (&*(t_39))(t_40);
t_42 = t_7.f_2.clone();
r_43 = k_std_map_insert_c8027baf_u(t_41, t_42, t_8.clone(), v_37);
}
_ => {
__nm_trap();
}
}
}
t_44 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_45 = cp_1.f_4.clone();
t_46 = t_8.f_1.clone();
t_47 = k_std_set_has_f7dc0dff_u(t_44, t_45, t_46);
if (t_47) != 0 {
t_48 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_49 = t_7.f_3.clone();
t_50 = t_8.f_1.clone();
r_51 = k_std_set_insert_76d61f50_u(t_48, t_49, t_50);
} else {
r_51 = t_7.f_3.clone();
}
t_7 = Tstrata_kernel_segments_Rows { f_0: t_17, f_1: r_30, f_2: r_43, f_3: r_51 };
t_9 = (t_9).wrapping_add(1u64);
}
return t_7;
}

pub fn k_strata_kernel_segments_SegmentTables_row_862ec45c_u(mut a0: Tstrata_kernel_segments_SegmentTables, mut a1: Arc<Vec<Tstd_Tuple2_8b48a8ec>>) -> Tstrata_kernel_segments_Rows {
let mut t_0: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_1: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_2: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_3: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_4: Tstrata_kernel_segments_Rows = Tstrata_kernel_segments_Rows::__nm_zero();
let mut t_5: Tstrata_kernel_segments_Rows = Tstrata_kernel_segments_Rows::__nm_zero();
let mut t_6: Tstd_Tuple2_8b48a8ec = Tstd_Tuple2_8b48a8ec::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_11: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_12: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_14: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_15: Tstd_Set_f609819e = Tstd_Set_f609819e::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_18: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_19: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_20: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_21: Tstd_Option_083e88ae = Tstd_Option_083e88ae::__nm_zero();
let mut v_22: Tstrata_kernel_segments_Membership = Tstrata_kernel_segments_Membership::__nm_zero();
let mut t_23: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_24: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_25: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_26: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut r_28: Tstd_Map_f61abbab = Tstd_Map_f61abbab::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_30: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_31: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_32: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_33: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_34: Tstd_Option_b2614e51 = Tstd_Option_b2614e51::__nm_zero();
let mut v_35: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_37: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>> = (Arc::new(|_p0: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> { __nm_trap() }) as Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>);
let mut t_38: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstd_Tuple2_8b48a8ec| -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>);
let mut t_40: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut r_41: Tstd_Map_e1df743a = Tstd_Map_e1df743a::__nm_zero();
let mut t_42: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_43: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_44: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_45: u8 = 0u8;
let mut t_46: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>);
let mut t_47: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
let mut t_48: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut r_49: Tstd_Set_129b97bf = Tstd_Set_129b97bf::__nm_zero();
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
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = a1[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_11 = k_std_Tuple2_cmp_4dab94eb(t_10);
t_12 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_13 = (&*(t_11))(t_12);
t_14 = t_5.f_0.clone();
t_15 = k_std_set_insert_0b86739c_u(t_13, t_14, t_6.clone());
t_16 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_17 = k_std_Tuple2_cmp_4dab94eb(t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_19 = (&*(t_17))(t_18);
t_20 = a0.f_1.clone();
t_21 = k_std_map_get_3c6714a7_u(t_19, t_20, t_6.clone());
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_083e88ae::C0 => {
r_28 = t_5.f_1.clone();
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
v_22 = __f0.clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_24 = k_std_Tuple2_cmp_4dab94eb(t_23);
t_25 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_26 = (&*(t_24))(t_25);
t_27 = t_5.f_1.clone();
r_28 = k_std_map_insert_a0145e2a_u(t_26, t_27, t_6.clone(), v_22);
}
_ => {
__nm_trap();
}
}
}
t_29 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_30 = k_std_Tuple2_cmp_4dab94eb(t_29);
t_31 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_32 = (&*(t_30))(t_31);
t_33 = a0.f_2.clone();
t_34 = k_std_map_get_ddb72bdb_u(t_32, t_33, t_6.clone());
{ let __nm_s = t_34;
match &*__nm_s.v {
__nm_Tstd_Option_b2614e51::C0 => {
r_41 = t_5.f_2.clone();
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
v_35 = __f0.clone();
t_36 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_37 = k_std_Tuple2_cmp_4dab94eb(t_36);
t_38 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_39 = (&*(t_37))(t_38);
t_40 = t_5.f_2.clone();
r_41 = k_std_map_insert_c8027baf_u(t_39, t_40, t_6.clone(), v_35);
}
_ => {
__nm_trap();
}
}
}
t_42 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_43 = a0.f_4.clone();
t_44 = t_6.f_1.clone();
t_45 = k_std_set_has_f7dc0dff_u(t_42, t_43, t_44);
if (t_45) != 0 {
t_46 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_47 = t_5.f_3.clone();
t_48 = t_6.f_1.clone();
r_49 = k_std_set_insert_76d61f50_u(t_46, t_47, t_48);
} else {
r_49 = t_5.f_3.clone();
}
t_5 = Tstrata_kernel_segments_Rows { f_0: t_15, f_1: r_28, f_2: r_41, f_3: r_49 };
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

