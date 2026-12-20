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

pub fn k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_0(mut cp_259: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>> {
return { let __c0 = a0; let __c1 = cp_259; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_1(mut cp_257: Tstrata_types_Context, mut cp_258: Tstrata_kernel_rules_Lookup, mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>> {
return { let __c0 = cp_257; let __c1 = cp_258; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_2(mut cp_254: Tstrata_types_Context, mut cp_255: Tstrata_kernel_rules_Lookup, mut cp_256: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>> {
return { let __c0 = cp_254; let __c1 = a0; let __c2 = cp_255; let __c3 = cp_256; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_3(mut cp_250: Tstrata_types_Context, mut cp_251: Tstrata_kernel_segments_SegmentEvent, mut cp_252: Tstrata_kernel_rules_Lookup, mut cp_253: u64, mut a0: Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef> {
return { let __c0 = cp_250; let __c1 = cp_251; let __c2 = cp_252; let __c3 = cp_253; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> Tstrata_types_Result_435492ef { k_strata_kernel_segment_flow_decide_abdfcfdf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4(mut cp_5: Tstrata_types_Context, mut cp_12: Tstrata_kernel_segments_SegmentEvent, mut cp_15: Tstrata_kernel_rules_Lookup, mut cp_25: u64, mut cp_42: Tstd_Option_f8e46209, mut a0: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_7: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut x_10: u8 = 0u8;
let mut t_11: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_13: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut x_14: u32 = 0u32;
let mut t_16: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_17: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_18: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_19: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_21: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_22: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_23: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_24: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_26: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_27: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_33: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_34: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_35: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_36: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_37: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_38: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_39: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_40: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_41: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_43: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_44: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_45: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_46: u8 = 0u8;
let mut t_47: u8 = 0u8;
let mut t_48: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut x_49: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_50: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_51: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_52: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_53: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_54: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_55: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_56: u32 = 0u32;
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_59: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_60: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_61: Big = Big::default();
let mut t_62: Arc<str> = Arc::<str>::from("");
let mut t_63: u32 = 0u32;
let mut t_64: Big = Big::default();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: Arc<str> = Arc::<str>::from("");
let mut t_67: Arc<str> = Arc::<str>::from("");
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Arc<str> = Arc::<str>::from("");
let mut t_70: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_71: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_72: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_73: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_74: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_75: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_76: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_77: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_78: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_79: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_80: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_81: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_82: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_83: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_84: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_85: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_86: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_87: u8 = 0u8;
let mut t_88: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_89: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_90: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_91: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Arc<str> = Arc::<str>::from("");
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_97: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_98: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_99: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_100: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_101: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_102: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_103: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_104: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_105: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_108: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_109: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_110: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_111: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_112: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_113: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_114: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_115: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_116: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_117: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_118: Arc<str> = Arc::<str>::from("");
let mut t_119: Arc<str> = Arc::<str>::from("");
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut t_121: Arc<str> = Arc::<str>::from("");
let mut t_122: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_123: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_124: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_125: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_126: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_127: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_128: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_129: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_130: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_131: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_132: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_133: u8 = 0u8;
let mut t_134: u32 = 0u32;
let mut t_135: u8 = 0u8;
let mut t_136: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_137: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_138: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_139: Big = Big::default();
let mut t_140: Arc<str> = Arc::<str>::from("");
let mut t_141: u32 = 0u32;
let mut t_142: Big = Big::default();
let mut t_143: Arc<str> = Arc::<str>::from("");
let mut t_144: Arc<str> = Arc::<str>::from("");
let mut t_145: Arc<str> = Arc::<str>::from("");
let mut t_146: Arc<str> = Arc::<str>::from("");
let mut t_147: Arc<str> = Arc::<str>::from("");
let mut t_148: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_149: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_150: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_151: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_152: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_153: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_154: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_155: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_156: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_157: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_158: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_159: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_160: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_161: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_162: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_163: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_164: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_165: u8 = 0u8;
let mut t_166: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_167: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_168: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_169: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_170: Arc<str> = Arc::<str>::from("");
let mut t_171: Arc<str> = Arc::<str>::from("");
let mut t_172: Arc<str> = Arc::<str>::from("");
let mut t_173: Arc<str> = Arc::<str>::from("");
let mut t_174: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_175: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_176: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_177: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_178: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_179: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_180: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_181: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_182: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_183: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_184: Arc<str> = Arc::<str>::from("");
let mut t_185: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_186: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_187: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_188: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_189: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_190: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_191: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_192: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_193: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_194: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_195: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_196: Arc<str> = Arc::<str>::from("");
let mut t_197: Arc<str> = Arc::<str>::from("");
let mut t_198: Arc<str> = Arc::<str>::from("");
let mut t_199: Arc<str> = Arc::<str>::from("");
let mut t_200: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_201: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_202: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_203: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_204: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_205: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_206: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_207: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_208: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut t_209: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_210: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_211: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_212: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_213: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_214: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_215: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_216: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_217: Arc<str> = Arc::<str>::from("");
let mut t_218: Arc<str> = Arc::<str>::from("");
let mut t_219: Arc<str> = Arc::<str>::from("");
let mut t_220: Arc<str> = Arc::<str>::from("");
let mut t_221: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_222: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_223: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_224: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_225: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_226: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_227: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_228: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_229: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_230: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_231: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_232: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_233: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_234: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_235: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_236: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_237: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_238: Arc<str> = Arc::<str>::from("");
let mut t_239: Arc<str> = Arc::<str>::from("");
let mut t_240: Arc<str> = Arc::<str>::from("");
let mut t_241: Arc<str> = Arc::<str>::from("");
let mut t_242: Arc<str> = Arc::<str>::from("");
let mut t_243: Arc<str> = Arc::<str>::from("");
let mut t_244: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_245: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_246: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_247: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_248: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_249: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
x_6 = cp_5.f_3.clone();
t_7 = a0.f_4.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_8 = __f0.clone();
r_9 = v_8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
if (x_10) != 0 {
t_11 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_249 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_11)) };
} else {
t_13 = cp_12.f_4.clone();
x_14 = k_strata_kernel_segment_flow_hop_of_a94543e6(t_13);
t_16 = cp_15.f_0.clone();
t_17 = t_16.f_5.clone();
t_18 = t_17.f_11.clone();
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_22 = Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_19 = __f0.clone();
t_20 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_21 = a0.f_3.clone();
r_22 = k_std_map_get_6bbdd595_u(t_20, v_19, t_21);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_22;
match &*__nm_s.v {
__nm_Tstd_Option_83b42bd5::C0 => {
t_23 = a0.f_0.clone();
t_24 = a0.f_3.clone();
t_26 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) };
t_27 = a0.f_3.clone();
t_28 = t_27.f_0.clone();
t_29 = __nm_cat(&*(t_28), &*(Arc::<str>::from(" does not exist")));
t_30 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_29));
t_31 = k_strata_kernel_segment_flow_detail_6221d682(t_30);
t_32 = Tstrata_types_AutomationDecline { f_0: t_23, f_1: t_24, f_2: cp_25, f_3: x_14, f_4: t_26, f_5: t_31 };
t_33 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_32)) };
t_34 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_33)) };
r_248 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_34)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_35 = __f0.clone();
t_36 = v_35.f_8.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_37 = v_35.f_0.clone();
t_38 = k_strata_kernel_automation_automation_prin_d898dc0a(t_37);
x_39 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_38)) };
t_40 = cp_15.f_0.clone();
x_41 = k_strata_kernel_rules_roles_of_b70b3808_u(t_40, x_39.clone());
{ let __nm_s = cp_42;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_43 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_232 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_43)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_44 = __f0.clone();
t_45 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_15.clone(), x_39.clone(), v_44, x_6.clone());
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_46 = __f0.clone();
t_47 = ((v_46) ^ (1u8));
if (t_47) != 0 {
t_48 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_229 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_48)) };
} else {
x_49 = k_strata_kernel_segment_flow_event_params_b6b1d694_u(cp_25, cp_12);
t_50 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_51 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_52 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_53 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(cp_15)) };
x_54 = Tstrata_kernel_expr_Env { f_0: t_50, f_1: t_51, f_2: t_52, f_3: x_49.clone(), f_4: x_6, f_5: x_39, f_6: x_41, f_7: t_53 };
t_55 = a0.f_2.clone();
{ let __nm_s = t_55;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_56 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_57 = (((x_14) > (t_56)) as u8);
if (t_57) != 0 {
t_58 = a0.f_0.clone();
t_59 = a0.f_3.clone();
t_60 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
t_61 = __nm_bofu(((x_14) as u128));
t_62 = __nm_bdec(t_61);
t_63 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_64 = __nm_bofu(((t_63) as u128));
t_65 = __nm_bdec(t_64);
t_66 = __nm_cat(&*(Arc::<str>::from(" is past the hop limit of ")), &*(t_65));
t_67 = __nm_cat(&*(t_62), &*(t_66));
t_68 = __nm_cat(&*(Arc::<str>::from("hop ")), &*(t_67));
t_69 = k_strata_kernel_segment_flow_detail_6221d682(t_68);
t_70 = Tstrata_types_AutomationDecline { f_0: t_58, f_1: t_59, f_2: cp_25, f_3: x_14, f_4: t_60, f_5: t_69 };
t_71 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_70)) };
t_72 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_71)) };
r_130 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_72)) };
} else {
t_73 = v_35.f_3.clone();
{ let __nm_s = t_73;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_74 = a0.f_0.clone();
t_75 = v_35.f_0.clone();
t_76 = v_35.f_0.clone();
t_77 = k_strata_kernel_automation_automation_prin_d898dc0a(t_76);
t_78 = v_35.f_6.clone();
t_79 = t_17.f_0.clone();
t_80 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_81 = Tstrata_types_AutomationStart { f_0: t_74, f_1: t_75, f_2: cp_25, f_3: x_14, f_4: t_77, f_5: t_78, f_6: t_79, f_7: t_80, f_8: x_49 };
t_82 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_81)) };
t_83 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_82)) };
r_129 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_83)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_84 = __f0.clone();
t_85 = k_strata_kernel_expr_eval_1a19cd7b_u(v_84.clone(), x_54.clone());
{ let __nm_s = t_85;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_86 = __f0.clone();
t_87 = k_strata_kernel_types_Value_is_null_1f043704(v_86.clone());
if (t_87) != 0 {
t_88 = a0.f_0.clone();
t_89 = a0.f_3.clone();
t_90 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_91 = v_35.f_0.clone();
t_92 = t_91.f_0.clone();
t_93 = __nm_cat(&*(t_92), &*(Arc::<str>::from(" is null")));
t_94 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_93));
t_95 = k_strata_kernel_segment_flow_detail_6221d682(t_94);
t_96 = Tstrata_types_AutomationDecline { f_0: t_88, f_1: t_89, f_2: cp_25, f_3: x_14, f_4: t_90, f_5: t_95 };
t_97 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_96)) };
t_98 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_97)) };
r_111 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_98)) };
} else {
t_99 = a0.f_0.clone();
t_100 = v_35.f_0.clone();
t_101 = v_35.f_0.clone();
t_102 = k_strata_kernel_automation_automation_prin_d898dc0a(t_101);
t_103 = v_35.f_6.clone();
t_104 = t_17.f_0.clone();
t_105 = k_strata_kernel_json_types_Value_9f8198f0(v_86);
t_106 = k_strata_kernel_canon_hash_of_d98d0076(t_105);
t_107 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_106)) };
t_108 = Tstrata_types_AutomationStart { f_0: t_99, f_1: t_100, f_2: cp_25, f_3: x_14, f_4: t_102, f_5: t_103, f_6: t_104, f_7: t_107, f_8: x_49 };
t_109 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_108)) };
t_110 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_109)) };
r_111 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_110)) };
}
r_128 = r_111;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_112 = __f0.clone();
t_113 = k_strata_kernel_expr_missing_d44c9965_u(v_84, x_54);
{ let __nm_s = t_113;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_114 = a0.f_0.clone();
t_115 = a0.f_3.clone();
t_116 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_117 = v_35.f_0.clone();
t_118 = t_117.f_0.clone();
t_119 = __nm_cat(&*(t_118), &*(Arc::<str>::from(" cannot be evaluated")));
t_120 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_119));
t_121 = k_strata_kernel_segment_flow_detail_6221d682(t_120);
t_122 = Tstrata_types_AutomationDecline { f_0: t_114, f_1: t_115, f_2: cp_25, f_3: x_14, f_4: t_116, f_5: t_121 };
t_123 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_122)) };
t_124 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_123)) };
r_127 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_124)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_125 = __f0.clone();
t_126 = k_strata_kernel_rules_insufficient_f1fa08ec(v_125);
r_127 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_126)) };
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
r_129 = r_128;
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
}
r_228 = r_130;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_131 = __f0.clone();
t_132 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_131.clone(), x_54.clone());
{ let __nm_s = t_132;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_133 = __f0.clone();
if (v_133) != 0 {
t_134 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_135 = (((x_14) > (t_134)) as u8);
if (t_135) != 0 {
t_136 = a0.f_0.clone();
t_137 = a0.f_3.clone();
t_138 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
t_139 = __nm_bofu(((x_14) as u128));
t_140 = __nm_bdec(t_139);
t_141 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_142 = __nm_bofu(((t_141) as u128));
t_143 = __nm_bdec(t_142);
t_144 = __nm_cat(&*(Arc::<str>::from(" is past the hop limit of ")), &*(t_143));
t_145 = __nm_cat(&*(t_140), &*(t_144));
t_146 = __nm_cat(&*(Arc::<str>::from("hop ")), &*(t_145));
t_147 = k_strata_kernel_segment_flow_detail_6221d682(t_146);
t_148 = Tstrata_types_AutomationDecline { f_0: t_136, f_1: t_137, f_2: cp_25, f_3: x_14, f_4: t_138, f_5: t_147 };
t_149 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_148)) };
t_150 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_149)) };
r_208 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_150)) };
} else {
t_151 = v_35.f_3.clone();
{ let __nm_s = t_151;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_152 = a0.f_0.clone();
t_153 = v_35.f_0.clone();
t_154 = v_35.f_0.clone();
t_155 = k_strata_kernel_automation_automation_prin_d898dc0a(t_154);
t_156 = v_35.f_6.clone();
t_157 = t_17.f_0.clone();
t_158 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_159 = Tstrata_types_AutomationStart { f_0: t_152, f_1: t_153, f_2: cp_25, f_3: x_14, f_4: t_155, f_5: t_156, f_6: t_157, f_7: t_158, f_8: x_49 };
t_160 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_159)) };
t_161 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_160)) };
r_207 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_161)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_162 = __f0.clone();
t_163 = k_strata_kernel_expr_eval_1a19cd7b_u(v_162.clone(), x_54.clone());
{ let __nm_s = t_163;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_164 = __f0.clone();
t_165 = k_strata_kernel_types_Value_is_null_1f043704(v_164.clone());
if (t_165) != 0 {
t_166 = a0.f_0.clone();
t_167 = a0.f_3.clone();
t_168 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_169 = v_35.f_0.clone();
t_170 = t_169.f_0.clone();
t_171 = __nm_cat(&*(t_170), &*(Arc::<str>::from(" is null")));
t_172 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_171));
t_173 = k_strata_kernel_segment_flow_detail_6221d682(t_172);
t_174 = Tstrata_types_AutomationDecline { f_0: t_166, f_1: t_167, f_2: cp_25, f_3: x_14, f_4: t_168, f_5: t_173 };
t_175 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_174)) };
t_176 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_175)) };
r_189 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_176)) };
} else {
t_177 = a0.f_0.clone();
t_178 = v_35.f_0.clone();
t_179 = v_35.f_0.clone();
t_180 = k_strata_kernel_automation_automation_prin_d898dc0a(t_179);
t_181 = v_35.f_6.clone();
t_182 = t_17.f_0.clone();
t_183 = k_strata_kernel_json_types_Value_9f8198f0(v_164);
t_184 = k_strata_kernel_canon_hash_of_d98d0076(t_183);
t_185 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_184)) };
t_186 = Tstrata_types_AutomationStart { f_0: t_177, f_1: t_178, f_2: cp_25, f_3: x_14, f_4: t_180, f_5: t_181, f_6: t_182, f_7: t_185, f_8: x_49 };
t_187 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_186)) };
t_188 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_187)) };
r_189 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_188)) };
}
r_206 = r_189;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_190 = __f0.clone();
t_191 = k_strata_kernel_expr_missing_d44c9965_u(v_162, x_54);
{ let __nm_s = t_191;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_192 = a0.f_0.clone();
t_193 = a0.f_3.clone();
t_194 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_195 = v_35.f_0.clone();
t_196 = t_195.f_0.clone();
t_197 = __nm_cat(&*(t_196), &*(Arc::<str>::from(" cannot be evaluated")));
t_198 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_197));
t_199 = k_strata_kernel_segment_flow_detail_6221d682(t_198);
t_200 = Tstrata_types_AutomationDecline { f_0: t_192, f_1: t_193, f_2: cp_25, f_3: x_14, f_4: t_194, f_5: t_199 };
t_201 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_200)) };
t_202 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_201)) };
r_205 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_202)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_203 = __f0.clone();
t_204 = k_strata_kernel_rules_insufficient_f1fa08ec(v_203);
r_205 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_204)) };
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
}
_ => {
__nm_trap();
}
}
}
r_207 = r_206;
}
_ => {
__nm_trap();
}
}
}
r_208 = r_207;
}
r_210 = r_208;
} else {
t_209 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_210 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_209)) };
}
r_227 = r_210;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_211 = __f0.clone();
t_212 = k_strata_kernel_expr_missing_d44c9965_u(v_131, x_54);
{ let __nm_s = t_212;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_213 = a0.f_0.clone();
t_214 = a0.f_3.clone();
t_215 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_216 = a0.f_0.clone();
t_217 = t_216.f_0.clone();
t_218 = __nm_cat(&*(t_217), &*(Arc::<str>::from(" cannot be evaluated")));
t_219 = __nm_cat(&*(Arc::<str>::from("the condition of trigger ")), &*(t_218));
t_220 = k_strata_kernel_segment_flow_detail_6221d682(t_219);
t_221 = Tstrata_types_AutomationDecline { f_0: t_213, f_1: t_214, f_2: cp_25, f_3: x_14, f_4: t_215, f_5: t_220 };
t_222 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_221)) };
t_223 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_222)) };
r_226 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_223)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_224 = __f0.clone();
t_225 = k_strata_kernel_rules_insufficient_f1fa08ec(v_224);
r_226 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_225)) };
}
_ => {
__nm_trap();
}
}
}
r_227 = r_226;
}
_ => {
__nm_trap();
}
}
}
r_228 = r_227;
}
_ => {
__nm_trap();
}
}
}
r_229 = r_228;
}
r_231 = r_229;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_230 = __f0.clone();
r_231 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_230)) };
}
_ => {
__nm_trap();
}
}
}
r_232 = r_231;
}
_ => {
__nm_trap();
}
}
}
r_247 = r_232;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_233 = __f0.clone();
t_234 = a0.f_0.clone();
t_235 = a0.f_3.clone();
t_236 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
t_237 = v_35.f_0.clone();
t_238 = t_237.f_0.clone();
t_239 = v_233.f_0.clone();
t_240 = __nm_cat(&*(Arc::<str>::from(" is suspended: its definer may not confer role ")), &*(t_239));
t_241 = __nm_cat(&*(t_238), &*(t_240));
t_242 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_241));
t_243 = k_strata_kernel_segment_flow_detail_6221d682(t_242);
t_244 = Tstrata_types_AutomationDecline { f_0: t_234, f_1: t_235, f_2: cp_25, f_3: x_14, f_4: t_236, f_5: t_243 };
t_245 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_244)) };
t_246 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_245)) };
r_247 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_246)) };
}
_ => {
__nm_trap();
}
}
}
r_248 = r_247;
}
_ => {
__nm_trap();
}
}
}
r_249 = r_248;
}
return r_249;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_2: u8 = 0u8;
let mut r_3: u8 = 0u8;
let mut x_4: u8 = 0u8;
let mut t_5: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_6: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut x_7: u32 = 0u32;
let mut t_8: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_9: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_10: Tstd_Option_cd1e9084 = Tstd_Option_cd1e9084::__nm_zero();
let mut v_11: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut r_14: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_15: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_16: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_17: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_18: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_24: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_25: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_26: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_27: Tstd_Option_9106fc70 = Tstd_Option_9106fc70::__nm_zero();
let mut t_28: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_30: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_31: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut x_32: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_33: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_34: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_35: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_36: u8 = 0u8;
let mut t_37: u8 = 0u8;
let mut t_38: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut x_39: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_41: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_42: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_43: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_44: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_45: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_46: u32 = 0u32;
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_49: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_50: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_51: Big = Big::default();
let mut t_52: Arc<str> = Arc::<str>::from("");
let mut t_53: u32 = 0u32;
let mut t_54: Big = Big::default();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Arc<str> = Arc::<str>::from("");
let mut t_60: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_61: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_62: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_63: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_64: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_65: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_66: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_67: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_68: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_69: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_70: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_71: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_72: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_73: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_74: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_75: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_76: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_79: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_80: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_81: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_82: Arc<str> = Arc::<str>::from("");
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Arc<str> = Arc::<str>::from("");
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_87: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_88: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_89: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_90: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_91: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_92: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_93: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_94: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_95: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_98: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_99: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_100: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_101: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_102: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_103: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_104: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_105: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_106: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_107: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_108: Arc<str> = Arc::<str>::from("");
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Arc<str> = Arc::<str>::from("");
let mut t_111: Arc<str> = Arc::<str>::from("");
let mut t_112: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_113: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_114: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_115: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_116: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_117: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_118: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_119: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_120: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_121: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_122: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_123: u8 = 0u8;
let mut t_124: u32 = 0u32;
let mut t_125: u8 = 0u8;
let mut t_126: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_127: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_128: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_129: Big = Big::default();
let mut t_130: Arc<str> = Arc::<str>::from("");
let mut t_131: u32 = 0u32;
let mut t_132: Big = Big::default();
let mut t_133: Arc<str> = Arc::<str>::from("");
let mut t_134: Arc<str> = Arc::<str>::from("");
let mut t_135: Arc<str> = Arc::<str>::from("");
let mut t_136: Arc<str> = Arc::<str>::from("");
let mut t_137: Arc<str> = Arc::<str>::from("");
let mut t_138: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_139: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_140: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_141: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut t_142: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_143: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_144: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_145: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_146: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_147: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_148: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_149: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_150: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_151: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_152: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_153: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_154: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_155: u8 = 0u8;
let mut t_156: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_157: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_158: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_159: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_160: Arc<str> = Arc::<str>::from("");
let mut t_161: Arc<str> = Arc::<str>::from("");
let mut t_162: Arc<str> = Arc::<str>::from("");
let mut t_163: Arc<str> = Arc::<str>::from("");
let mut t_164: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_165: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_166: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_167: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_168: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_169: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_170: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_171: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut t_172: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_173: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_174: Arc<str> = Arc::<str>::from("");
let mut t_175: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_176: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_177: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_178: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_179: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_180: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_181: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_182: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_183: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_184: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_185: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_186: Arc<str> = Arc::<str>::from("");
let mut t_187: Arc<str> = Arc::<str>::from("");
let mut t_188: Arc<str> = Arc::<str>::from("");
let mut t_189: Arc<str> = Arc::<str>::from("");
let mut t_190: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_191: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_192: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_193: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_194: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_195: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_196: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_197: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_198: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut t_199: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_200: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_201: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_202: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_203: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_204: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_205: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_206: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_207: Arc<str> = Arc::<str>::from("");
let mut t_208: Arc<str> = Arc::<str>::from("");
let mut t_209: Arc<str> = Arc::<str>::from("");
let mut t_210: Arc<str> = Arc::<str>::from("");
let mut t_211: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_212: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_213: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_214: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_215: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_216: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_217: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_218: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_219: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_220: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_221: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_222: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_223: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_224: Tstrata_types_TriggerId = Tstrata_types_TriggerId::__nm_zero();
let mut t_225: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_226: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_227: Tstrata_types_WorkflowId = Tstrata_types_WorkflowId::__nm_zero();
let mut t_228: Arc<str> = Arc::<str>::from("");
let mut t_229: Arc<str> = Arc::<str>::from("");
let mut t_230: Arc<str> = Arc::<str>::from("");
let mut t_231: Arc<str> = Arc::<str>::from("");
let mut t_232: Arc<str> = Arc::<str>::from("");
let mut t_233: Arc<str> = Arc::<str>::from("");
let mut t_234: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_235: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_236: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_237: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_238: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_239: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
x_0 = a1.f_3.clone();
t_1 = a5.f_4.clone();
{ let __nm_s = t_1;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_3 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_2 = __f0.clone();
r_3 = v_2;
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
if (x_4) != 0 {
t_5 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_239 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_5)) };
} else {
t_6 = a3.f_4.clone();
x_7 = k_strata_kernel_segment_flow_hop_of_a94543e6(t_6);
t_8 = a0.f_0.clone();
t_9 = t_8.f_5.clone();
t_10 = t_9.f_11.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_14 = Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_13 = a5.f_3.clone();
r_14 = k_std_map_get_6bbdd595_u(t_12, v_11, t_13);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_14;
match &*__nm_s.v {
__nm_Tstd_Option_83b42bd5::C0 => {
t_15 = a5.f_0.clone();
t_16 = a5.f_3.clone();
t_17 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) };
t_18 = a5.f_3.clone();
t_19 = t_18.f_0.clone();
t_20 = __nm_cat(&*(t_19), &*(Arc::<str>::from(" does not exist")));
t_21 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_20));
t_22 = k_strata_kernel_segment_flow_detail_6221d682(t_21);
t_23 = Tstrata_types_AutomationDecline { f_0: t_15, f_1: t_16, f_2: a2, f_3: x_7, f_4: t_17, f_5: t_22 };
t_24 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_23)) };
t_25 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_24)) };
r_238 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_25)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_8.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
t_28 = v_26.f_0.clone();
t_29 = k_strata_kernel_automation_automation_prin_d898dc0a(t_28);
x_30 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_29)) };
t_31 = a0.f_0.clone();
x_32 = k_strata_kernel_rules_roles_of_b70b3808_u(t_31, x_30.clone());
{ let __nm_s = a4;
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
t_33 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_222 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_33)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_34 = __f0.clone();
t_35 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), x_30.clone(), v_34, x_0.clone());
{ let __nm_s = t_35;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_36 = __f0.clone();
t_37 = ((v_36) ^ (1u8));
if (t_37) != 0 {
t_38 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_219 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_38)) };
} else {
x_39 = k_strata_kernel_segment_flow_event_params_b6b1d694_u(a2, a3);
t_40 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_41 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_42 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_43 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_44 = Tstrata_kernel_expr_Env { f_0: t_40, f_1: t_41, f_2: t_42, f_3: x_39.clone(), f_4: x_0, f_5: x_30, f_6: x_32, f_7: t_43 };
t_45 = a5.f_2.clone();
{ let __nm_s = t_45;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_46 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_47 = (((x_7) > (t_46)) as u8);
if (t_47) != 0 {
t_48 = a5.f_0.clone();
t_49 = a5.f_3.clone();
t_50 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
t_51 = __nm_bofu(((x_7) as u128));
t_52 = __nm_bdec(t_51);
t_53 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_54 = __nm_bofu(((t_53) as u128));
t_55 = __nm_bdec(t_54);
t_56 = __nm_cat(&*(Arc::<str>::from(" is past the hop limit of ")), &*(t_55));
t_57 = __nm_cat(&*(t_52), &*(t_56));
t_58 = __nm_cat(&*(Arc::<str>::from("hop ")), &*(t_57));
t_59 = k_strata_kernel_segment_flow_detail_6221d682(t_58);
t_60 = Tstrata_types_AutomationDecline { f_0: t_48, f_1: t_49, f_2: a2, f_3: x_7, f_4: t_50, f_5: t_59 };
t_61 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_60)) };
t_62 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_61)) };
r_120 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_62)) };
} else {
t_63 = v_26.f_3.clone();
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_64 = a5.f_0.clone();
t_65 = v_26.f_0.clone();
t_66 = v_26.f_0.clone();
t_67 = k_strata_kernel_automation_automation_prin_d898dc0a(t_66);
t_68 = v_26.f_6.clone();
t_69 = t_9.f_0.clone();
t_70 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_71 = Tstrata_types_AutomationStart { f_0: t_64, f_1: t_65, f_2: a2, f_3: x_7, f_4: t_67, f_5: t_68, f_6: t_69, f_7: t_70, f_8: x_39 };
t_72 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_71)) };
t_73 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_72)) };
r_119 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_73)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_74 = __f0.clone();
t_75 = k_strata_kernel_expr_eval_1a19cd7b_u(v_74.clone(), x_44.clone());
{ let __nm_s = t_75;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_76 = __f0.clone();
t_77 = k_strata_kernel_types_Value_is_null_1f043704(v_76.clone());
if (t_77) != 0 {
t_78 = a5.f_0.clone();
t_79 = a5.f_3.clone();
t_80 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_81 = v_26.f_0.clone();
t_82 = t_81.f_0.clone();
t_83 = __nm_cat(&*(t_82), &*(Arc::<str>::from(" is null")));
t_84 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_83));
t_85 = k_strata_kernel_segment_flow_detail_6221d682(t_84);
t_86 = Tstrata_types_AutomationDecline { f_0: t_78, f_1: t_79, f_2: a2, f_3: x_7, f_4: t_80, f_5: t_85 };
t_87 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_86)) };
t_88 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_87)) };
r_101 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_88)) };
} else {
t_89 = a5.f_0.clone();
t_90 = v_26.f_0.clone();
t_91 = v_26.f_0.clone();
t_92 = k_strata_kernel_automation_automation_prin_d898dc0a(t_91);
t_93 = v_26.f_6.clone();
t_94 = t_9.f_0.clone();
t_95 = k_strata_kernel_json_types_Value_9f8198f0(v_76);
t_96 = k_strata_kernel_canon_hash_of_d98d0076(t_95);
t_97 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_96)) };
t_98 = Tstrata_types_AutomationStart { f_0: t_89, f_1: t_90, f_2: a2, f_3: x_7, f_4: t_92, f_5: t_93, f_6: t_94, f_7: t_97, f_8: x_39 };
t_99 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_98)) };
t_100 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_99)) };
r_101 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_100)) };
}
r_118 = r_101;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_102 = __f0.clone();
t_103 = k_strata_kernel_expr_missing_d44c9965_u(v_74, x_44);
{ let __nm_s = t_103;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_104 = a5.f_0.clone();
t_105 = a5.f_3.clone();
t_106 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_107 = v_26.f_0.clone();
t_108 = t_107.f_0.clone();
t_109 = __nm_cat(&*(t_108), &*(Arc::<str>::from(" cannot be evaluated")));
t_110 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_109));
t_111 = k_strata_kernel_segment_flow_detail_6221d682(t_110);
t_112 = Tstrata_types_AutomationDecline { f_0: t_104, f_1: t_105, f_2: a2, f_3: x_7, f_4: t_106, f_5: t_111 };
t_113 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_112)) };
t_114 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_113)) };
r_117 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_114)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_115 = __f0.clone();
t_116 = k_strata_kernel_rules_insufficient_f1fa08ec(v_115);
r_117 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_116)) };
}
_ => {
__nm_trap();
}
}
}
r_118 = r_117;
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
r_120 = r_119;
}
r_218 = r_120;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_121 = __f0.clone();
t_122 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_121.clone(), x_44.clone());
{ let __nm_s = t_122;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_123 = __f0.clone();
if (v_123) != 0 {
t_124 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_125 = (((x_7) > (t_124)) as u8);
if (t_125) != 0 {
t_126 = a5.f_0.clone();
t_127 = a5.f_3.clone();
t_128 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
t_129 = __nm_bofu(((x_7) as u128));
t_130 = __nm_bdec(t_129);
t_131 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_132 = __nm_bofu(((t_131) as u128));
t_133 = __nm_bdec(t_132);
t_134 = __nm_cat(&*(Arc::<str>::from(" is past the hop limit of ")), &*(t_133));
t_135 = __nm_cat(&*(t_130), &*(t_134));
t_136 = __nm_cat(&*(Arc::<str>::from("hop ")), &*(t_135));
t_137 = k_strata_kernel_segment_flow_detail_6221d682(t_136);
t_138 = Tstrata_types_AutomationDecline { f_0: t_126, f_1: t_127, f_2: a2, f_3: x_7, f_4: t_128, f_5: t_137 };
t_139 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_138)) };
t_140 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_139)) };
r_198 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_140)) };
} else {
t_141 = v_26.f_3.clone();
{ let __nm_s = t_141;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
t_142 = a5.f_0.clone();
t_143 = v_26.f_0.clone();
t_144 = v_26.f_0.clone();
t_145 = k_strata_kernel_automation_automation_prin_d898dc0a(t_144);
t_146 = v_26.f_6.clone();
t_147 = t_9.f_0.clone();
t_148 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_149 = Tstrata_types_AutomationStart { f_0: t_142, f_1: t_143, f_2: a2, f_3: x_7, f_4: t_145, f_5: t_146, f_6: t_147, f_7: t_148, f_8: x_39 };
t_150 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_149)) };
t_151 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_150)) };
r_197 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_151)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_152 = __f0.clone();
t_153 = k_strata_kernel_expr_eval_1a19cd7b_u(v_152.clone(), x_44.clone());
{ let __nm_s = t_153;
match &*__nm_s.v {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_154 = __f0.clone();
t_155 = k_strata_kernel_types_Value_is_null_1f043704(v_154.clone());
if (t_155) != 0 {
t_156 = a5.f_0.clone();
t_157 = a5.f_3.clone();
t_158 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_159 = v_26.f_0.clone();
t_160 = t_159.f_0.clone();
t_161 = __nm_cat(&*(t_160), &*(Arc::<str>::from(" is null")));
t_162 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_161));
t_163 = k_strata_kernel_segment_flow_detail_6221d682(t_162);
t_164 = Tstrata_types_AutomationDecline { f_0: t_156, f_1: t_157, f_2: a2, f_3: x_7, f_4: t_158, f_5: t_163 };
t_165 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_164)) };
t_166 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_165)) };
r_179 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_166)) };
} else {
t_167 = a5.f_0.clone();
t_168 = v_26.f_0.clone();
t_169 = v_26.f_0.clone();
t_170 = k_strata_kernel_automation_automation_prin_d898dc0a(t_169);
t_171 = v_26.f_6.clone();
t_172 = t_9.f_0.clone();
t_173 = k_strata_kernel_json_types_Value_9f8198f0(v_154);
t_174 = k_strata_kernel_canon_hash_of_d98d0076(t_173);
t_175 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_174)) };
t_176 = Tstrata_types_AutomationStart { f_0: t_167, f_1: t_168, f_2: a2, f_3: x_7, f_4: t_170, f_5: t_171, f_6: t_172, f_7: t_175, f_8: x_39 };
t_177 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_176)) };
t_178 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_177)) };
r_179 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_178)) };
}
r_196 = r_179;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_180 = __f0.clone();
t_181 = k_strata_kernel_expr_missing_d44c9965_u(v_152, x_44);
{ let __nm_s = t_181;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_182 = a5.f_0.clone();
t_183 = a5.f_3.clone();
t_184 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_185 = v_26.f_0.clone();
t_186 = t_185.f_0.clone();
t_187 = __nm_cat(&*(t_186), &*(Arc::<str>::from(" cannot be evaluated")));
t_188 = __nm_cat(&*(Arc::<str>::from("the run key of automation ")), &*(t_187));
t_189 = k_strata_kernel_segment_flow_detail_6221d682(t_188);
t_190 = Tstrata_types_AutomationDecline { f_0: t_182, f_1: t_183, f_2: a2, f_3: x_7, f_4: t_184, f_5: t_189 };
t_191 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_190)) };
t_192 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_191)) };
r_195 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_192)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_193 = __f0.clone();
t_194 = k_strata_kernel_rules_insufficient_f1fa08ec(v_193);
r_195 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_194)) };
}
_ => {
__nm_trap();
}
}
}
r_196 = r_195;
}
_ => {
__nm_trap();
}
}
}
r_197 = r_196;
}
_ => {
__nm_trap();
}
}
}
r_198 = r_197;
}
r_200 = r_198;
} else {
t_199 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
r_200 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_199)) };
}
r_217 = r_200;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_201 = __f0.clone();
t_202 = k_strata_kernel_expr_missing_d44c9965_u(v_121, x_44);
{ let __nm_s = t_202;
match &*__nm_s.v {
__nm_Tstd_Option_d7d56b19::C0 => {
t_203 = a5.f_0.clone();
t_204 = a5.f_3.clone();
t_205 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
t_206 = a5.f_0.clone();
t_207 = t_206.f_0.clone();
t_208 = __nm_cat(&*(t_207), &*(Arc::<str>::from(" cannot be evaluated")));
t_209 = __nm_cat(&*(Arc::<str>::from("the condition of trigger ")), &*(t_208));
t_210 = k_strata_kernel_segment_flow_detail_6221d682(t_209);
t_211 = Tstrata_types_AutomationDecline { f_0: t_203, f_1: t_204, f_2: a2, f_3: x_7, f_4: t_205, f_5: t_210 };
t_212 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_211)) };
t_213 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_212)) };
r_216 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_213)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_214 = __f0.clone();
t_215 = k_strata_kernel_rules_insufficient_f1fa08ec(v_214);
r_216 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_215)) };
}
_ => {
__nm_trap();
}
}
}
r_217 = r_216;
}
_ => {
__nm_trap();
}
}
}
r_218 = r_217;
}
_ => {
__nm_trap();
}
}
}
r_219 = r_218;
}
r_221 = r_219;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_220 = __f0.clone();
r_221 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_220)) };
}
_ => {
__nm_trap();
}
}
}
r_222 = r_221;
}
_ => {
__nm_trap();
}
}
}
r_237 = r_222;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_223 = __f0.clone();
t_224 = a5.f_0.clone();
t_225 = a5.f_3.clone();
t_226 = Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
t_227 = v_26.f_0.clone();
t_228 = t_227.f_0.clone();
t_229 = v_223.f_0.clone();
t_230 = __nm_cat(&*(Arc::<str>::from(" is suspended: its definer may not confer role ")), &*(t_229));
t_231 = __nm_cat(&*(t_228), &*(t_230));
t_232 = __nm_cat(&*(Arc::<str>::from("automation ")), &*(t_231));
t_233 = k_strata_kernel_segment_flow_detail_6221d682(t_232);
t_234 = Tstrata_types_AutomationDecline { f_0: t_224, f_1: t_225, f_2: a2, f_3: x_7, f_4: t_226, f_5: t_233 };
t_235 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_234)) };
t_236 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_235)) };
r_237 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_236)) };
}
_ => {
__nm_trap();
}
}
}
r_238 = r_237;
}
_ => {
__nm_trap();
}
}
}
r_239 = r_238;
}
return r_239;
}

pub fn k_strata_kernel_segment_flow_detail_6221d682(mut a0: Arc<str>) -> Arc<str> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut r_4: Arc<str> = Arc::<str>::from("");
t_0 = k_std_str_char_len_96e96389(a0.clone());
t_1 = k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(0u8);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
r_4 = a0;
} else {
t_3 = k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(0u8);
r_4 = k_std_str_prefix_chars_8554a0ae_u(a0, t_3);
}
return r_4;
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694(mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Tstd_Map_7ba94ddd { k_strata_kernel_segment_flow_event_params_b6b1d694_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd>) };
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_l_0(mut cp_5: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
let mut t_1: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_2: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_4: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_6: u8 = 0u8;
let mut r_7: i64 = 0i64;
let mut t_8: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_9: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_10: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_11: i64 = 0i64;
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_16: u32 = 0u32;
let mut t_17: i64 = 0i64;
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_21: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_26: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_27: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_30: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_32: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut r_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_35: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_36: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
t_1 = a0.f_1.clone();
t_2 = a0.f_4.clone();
t_3 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_4 = Arc::new(Vec::<Tstd_Tuple2_21f6e423>::new());
t_6 = (((9223372036854775807u64) < (cp_5)) as u8);
if (t_6) != 0 {
r_7 = (9223372036854775807u64 as i64);
} else {
r_7 = ((cp_5) as i64);
}
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_7)) };
t_9 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("seq"), f_1: t_8 };
t_10 = { let mut __t = t_4; let __v = t_9; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_11 = t_1.f_0.clone();
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_11)) };
t_13 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("at"), f_1: t_12 };
t_14 = { let mut __t = t_10; let __v = t_13; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_15 = a0.f_4.clone();
t_16 = k_strata_kernel_segment_flow_hop_of_a94543e6(t_15);
t_17 = ((t_16) as i64);
t_18 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_17)) };
t_19 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("hop"), f_1: t_18 };
t_20 = { let mut __t = t_14; let __v = t_19; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_21 = t_2.f_1.clone();
t_22 = t_21.f_0.clone();
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_22)) };
t_24 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("person"), f_1: t_23 };
t_25 = { let mut __t = t_20; let __v = t_24; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_26 = t_2.f_0.clone();
t_27 = t_26.f_0.clone();
t_28 = t_27.f_0.clone();
t_29 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_28)) };
t_30 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("segment"), f_1: t_29 };
t_31 = { let mut __t = t_25; let __v = t_30; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_32 = t_2.f_3.clone();
{ let __nm_s = t_32;
match &*__nm_s.v {
__nm_Tstrata_types_SegmentReason::C0 => {
r_33 = Arc::<str>::from("change");
}
__nm_Tstrata_types_SegmentReason::C1 => {
r_33 = Arc::<str>::from("predicate-change");
}
__nm_Tstrata_types_SegmentReason::C2 => {
r_33 = Arc::<str>::from("refresh");
}
__nm_Tstrata_types_SegmentReason::C3 => {
r_33 = Arc::<str>::from("erasure");
}
_ => {
__nm_trap();
}
}
}
t_34 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_33)) };
t_35 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("reason"), f_1: t_34 };
t_36 = { let mut __t = t_31; let __v = t_35; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
return k_std_map_of_entries_2a251d8e_u(t_3, t_36);
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u(mut a0: u64, mut a1: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
let mut t_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_1: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_4: u8 = 0u8;
let mut r_5: i64 = 0i64;
let mut t_6: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_7: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_8: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_9: i64 = 0i64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_13: Tstrata_types_SegmentMembershipEvent = Tstrata_types_SegmentMembershipEvent::__nm_zero();
let mut t_14: u32 = 0u32;
let mut t_15: i64 = 0i64;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_18: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_19: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_25: Tstrata_types_Uuid = Tstrata_types_Uuid::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_29: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_30: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut r_31: Arc<str> = Arc::<str>::from("");
let mut t_32: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_33: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_34: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
t_0 = a1.f_1.clone();
t_1 = a1.f_4.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = Arc::new(Vec::<Tstd_Tuple2_21f6e423>::new());
t_4 = (((9223372036854775807u64) < (a0)) as u8);
if (t_4) != 0 {
r_5 = (9223372036854775807u64 as i64);
} else {
r_5 = ((a0) as i64);
}
t_6 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_5)) };
t_7 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("seq"), f_1: t_6 };
t_8 = { let mut __t = t_3; let __v = t_7; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_9 = t_0.f_0.clone();
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
t_11 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("at"), f_1: t_10 };
t_12 = { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_13 = a1.f_4.clone();
t_14 = k_strata_kernel_segment_flow_hop_of_a94543e6(t_13);
t_15 = ((t_14) as i64);
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_15)) };
t_17 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("hop"), f_1: t_16 };
t_18 = { let mut __t = t_12; let __v = t_17; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_19 = t_1.f_1.clone();
t_20 = t_19.f_0.clone();
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_20)) };
t_22 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("person"), f_1: t_21 };
t_23 = { let mut __t = t_18; let __v = t_22; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_24 = t_1.f_0.clone();
t_25 = t_24.f_0.clone();
t_26 = t_25.f_0.clone();
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_26)) };
t_28 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("segment"), f_1: t_27 };
t_29 = { let mut __t = t_23; let __v = t_28; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_30 = t_1.f_3.clone();
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstrata_types_SegmentReason::C0 => {
r_31 = Arc::<str>::from("change");
}
__nm_Tstrata_types_SegmentReason::C1 => {
r_31 = Arc::<str>::from("predicate-change");
}
__nm_Tstrata_types_SegmentReason::C2 => {
r_31 = Arc::<str>::from("refresh");
}
__nm_Tstrata_types_SegmentReason::C3 => {
r_31 = Arc::<str>::from("erasure");
}
_ => {
__nm_trap();
}
}
}
t_32 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_31)) };
t_33 = Tstd_Tuple2_21f6e423 { f_0: Arc::<str>::from("reason"), f_1: t_32 };
t_34 = { let mut __t = t_29; let __v = t_33; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
return k_std_map_of_entries_2a251d8e_u(t_2, t_34);
}

pub fn k_strata_kernel_segment_flow_hop_of_a94543e6(mut a0: Tstrata_types_SegmentMembershipEvent) -> u32 {
let mut t_0: u64 = 0u64;
let mut t_1: u8 = 0u8;
let mut t_2: u64 = 0u64;
let mut r_3: u32 = 0u32;
t_0 = a0.f_6.clone();
t_1 = (((4294967295u64) < (t_0)) as u8);
if (t_1) != 0 {
r_3 = 4294967295u32;
} else {
t_2 = a0.f_6.clone();
r_3 = ((t_2) as u32);
}
return r_3;
}

pub fn k_strata_kernel_segment_flow_matches_209e16f8(mut a0: Tstrata_types_TriggerEvent) -> Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> u8 { k_strata_kernel_segment_flow_matches_209e16f8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> u8>) };
}

pub fn k_strata_kernel_segment_flow_matches_209e16f8_l_0(mut cp_1: Tstrata_types_TriggerEvent, mut a0: Tstrata_types_SegmentMembershipEvent) -> u8 {
let mut v_2: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_5: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_7: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_9: u8 = 0u8;
let mut v_10: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_11: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_12: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_13: u8 = 0u8;
let mut v_14: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_15: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_16: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_17: Arc<str> = Arc::<str>::from("");
let mut v_18: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_19: u8 = 0u8;
{ let __nm_s = cp_1;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_2 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_3 = __f0.clone();
v_4 = __f1.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_5 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_6 = __f0.clone();
t_7 = a0.f_2.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_SegmentDirection::C0 => {
t_8 = a0.f_0.clone();
r_9 = k_strata_types_SegmentId_eq_70eafeff_u(v_6, t_8);
}
__nm_Tstrata_types_SegmentDirection::C1 => {
r_9 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_9;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_10 = __f0.clone();
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_SegmentDirection::C0 => {
r_13 = 0u8;
}
__nm_Tstrata_types_SegmentDirection::C1 => {
t_12 = a0.f_0.clone();
r_13 = k_strata_types_SegmentId_eq_70eafeff_u(v_10, t_12);
}
_ => {
__nm_trap();
}
}
}
r_19 = r_13;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_14 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_15 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_16 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_17 = __f0.clone();
r_19 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_18 = __f0.clone();
r_19 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_19;
}

pub fn k_strata_kernel_segment_flow_matches_209e16f8_u(mut a0: Tstrata_types_TriggerEvent, mut a1: Tstrata_types_SegmentMembershipEvent) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_7: u8 = 0u8;
let mut v_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_9: Tstrata_types_SegmentDirection = Tstrata_types_SegmentDirection::__nm_zero();
let mut t_10: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_11: u8 = 0u8;
let mut v_12: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_13: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_14: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_15: Arc<str> = Arc::<str>::from("");
let mut v_16: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_17: u8 = 0u8;
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_1 = __f0.clone();
v_2 = __f1.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_3 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_4 = __f0.clone();
t_5 = a1.f_2.clone();
{ let __nm_s = t_5;
match &*__nm_s.v {
__nm_Tstrata_types_SegmentDirection::C0 => {
t_6 = a1.f_0.clone();
r_7 = k_strata_types_SegmentId_eq_70eafeff_u(v_4, t_6);
}
__nm_Tstrata_types_SegmentDirection::C1 => {
r_7 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_7;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_8 = __f0.clone();
t_9 = a1.f_2.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_SegmentDirection::C0 => {
r_11 = 0u8;
}
__nm_Tstrata_types_SegmentDirection::C1 => {
t_10 = a1.f_0.clone();
r_11 = k_strata_types_SegmentId_eq_70eafeff_u(v_8, t_10);
}
_ => {
__nm_trap();
}
}
}
r_17 = r_11;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_12 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_13 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_14 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_15 = __f0.clone();
r_17 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_16 = __f0.clone();
r_17 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_17;
}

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

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>>) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_0(mut cp_7: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = a0; let __c1 = cp_7; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_5: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_6: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
t_4 = cp_2.f_0.clone();
t_5 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_6 = Tstrata_kernel_segments_Target { f_0: t_4, f_1: a0, f_2: t_5 };
return k_strata_kernel_segments_locate_b6f1ef24_u(cp_2, cp_3, t_6);
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_kernel_segments_Segment, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_1: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_2: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
t_0 = a1.f_0.clone();
t_1 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
t_2 = Tstrata_kernel_segments_Target { f_0: t_0, f_1: a2, f_2: t_1 };
return k_strata_kernel_segments_locate_b6f1ef24_u(a1, a0, t_2);
}

