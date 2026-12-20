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

pub fn k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>>) };
}

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k1b11356b__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k1b11356b() -> Arc<String> { __nm_konst(3246222522220221849u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k1b11356b", k_strata_kernel_segment_flow_decide_abdfcfdf_k1b11356b__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac__nm_init() -> Tstrata_types_Result_435492ef {
let mut t_0: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
t_0 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
return Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_0)) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac() -> Tstrata_types_Result_435492ef { __nm_konst(11783180873421753394u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac", k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa() -> Tstrata_types_AutomationExceptionReason { __nm_konst(10586452861751091287u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa", k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k3c42f7d2__nm_init() -> Arc<String> {
return Arc::new(String::from(" is past the hop limit of "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k3c42f7d2() -> Arc<String> { __nm_konst(13894154533778180321u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k3c42f7d2", k_strata_kernel_segment_flow_decide_abdfcfdf_k3c42f7d2__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k5ad93dce__nm_init() -> Arc<String> {
return Arc::new(String::from(" is suspended: its definer may not confer role "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k5ad93dce() -> Arc<String> { __nm_konst(16546957756447264267u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k5ad93dce", k_strata_kernel_segment_flow_decide_abdfcfdf_k5ad93dce__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k5b54e912__nm_init() -> Arc<String> {
return Arc::new(String::from("the condition of trigger "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k5b54e912() -> Arc<String> { __nm_konst(7617390813944308063u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k5b54e912", k_strata_kernel_segment_flow_decide_abdfcfdf_k5b54e912__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k8b292c10__nm_init() -> Tstd_Option_83b42bd5 {
return Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k8b292c10() -> Tstd_Option_83b42bd5 { __nm_konst(15706569407986350576u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k8b292c10", k_strata_kernel_segment_flow_decide_abdfcfdf_k8b292c10__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k9e08226f__nm_init() -> Arc<String> {
return Arc::new(String::from("hop "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k9e08226f() -> Arc<String> { __nm_konst(3535890256297696197u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_k9e08226f", k_strata_kernel_segment_flow_decide_abdfcfdf_k9e08226f__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_ka20e4d80__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_ka20e4d80() -> Tstrata_types_AutomationExceptionReason { __nm_konst(18209616396694062497u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_ka20e4d80", k_strata_kernel_segment_flow_decide_abdfcfdf_ka20e4d80__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kb0226998__nm_init() -> Arc<String> {
return Arc::new(String::from(" is null"));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kb0226998() -> Arc<String> { __nm_konst(5253558008339920860u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kb0226998", k_strata_kernel_segment_flow_decide_abdfcfdf_kb0226998__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be evaluated"));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5() -> Arc<String> { __nm_konst(11370644612363889315u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5", k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kb3b31a06__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kb3b31a06() -> Arc<String> { __nm_konst(4715664616388821775u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kb3b31a06", k_strata_kernel_segment_flow_decide_abdfcfdf_kb3b31a06__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2() -> Tstd_Option_f8e46209 { __nm_konst(12526423937334545359u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2", k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33__nm_init() -> Arc<String> {
return Arc::new(String::from("the run key of automation "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33() -> Arc<String> { __nm_konst(5631681417216269803u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33", k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kd3e121ad__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kd3e121ad() -> Tstd_Option_ac72a09a { __nm_konst(18029964769112418867u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kd3e121ad", k_strata_kernel_segment_flow_decide_abdfcfdf_kd3e121ad__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_kdde442fd__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_kdde442fd() -> Tstrata_types_AutomationExceptionReason { __nm_konst(11927569521694946881u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_kdde442fd", k_strata_kernel_segment_flow_decide_abdfcfdf_kdde442fd__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_keb849322__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_keb849322() -> Tstrata_types_AutomationExceptionReason { __nm_konst(868577905675807904u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_keb849322", k_strata_kernel_segment_flow_decide_abdfcfdf_keb849322__nm_init) }

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_0(mut cp_216: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>> {
return { let __c0 = a0; let __c1 = cp_216; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_1(mut cp_214: Tstrata_types_Context, mut cp_215: Tstrata_kernel_rules_Lookup, mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>> {
return { let __c0 = cp_214; let __c1 = cp_215; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_2(mut cp_211: Tstrata_types_Context, mut cp_212: Tstrata_kernel_rules_Lookup, mut cp_213: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>> {
return { let __c0 = cp_211; let __c1 = a0; let __c2 = cp_212; let __c3 = cp_213; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_3(mut cp_207: Tstrata_types_Context, mut cp_208: Tstrata_kernel_segments_SegmentEvent, mut cp_209: Tstrata_kernel_rules_Lookup, mut cp_210: u64, mut a0: Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef> {
return { let __c0 = cp_207; let __c1 = cp_208; let __c2 = cp_209; let __c3 = cp_210; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> Tstrata_types_Result_435492ef { k_strata_kernel_segment_flow_decide_abdfcfdf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4(mut cp_5: Tstrata_types_Context, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut cp_12: Tstrata_kernel_rules_Lookup, mut cp_17: u64, mut cp_32: Tstd_Option_f8e46209, mut a0: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_6: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_7: u8 = 0u8;
let mut r_8: u8 = 0u8;
let mut x_9: u8 = 0u8;
let mut x_11: u32 = 0u32;
let mut t_13: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_14: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_15: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_16: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_18: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_26: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_27: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_28: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_29: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_30: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_31: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_33: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_34: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_35: u8 = 0u8;
let mut t_36: u8 = 0u8;
let mut x_37: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_38: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_39: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_40: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_41: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_42: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_43: u32 = 0u32;
let mut t_44: u8 = 0u8;
let mut t_45: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Big = Big::default();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: u32 = 0u32;
let mut t_51: Big = Big::default();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Arc<String> = Arc::new(String::new());
let mut t_54: Arc<String> = Arc::new(String::new());
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_58: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_59: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_60: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_61: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_62: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_63: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_64: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_65: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_66: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_67: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_68: u8 = 0u8;
let mut t_69: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: Arc<String> = Arc::new(String::new());
let mut t_74: Arc<String> = Arc::new(String::new());
let mut t_75: Arc<String> = Arc::new(String::new());
let mut t_76: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_77: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_78: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_79: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_83: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_84: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_85: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_86: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_87: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_88: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_89: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_90: Arc<String> = Arc::new(String::new());
let mut t_91: Arc<String> = Arc::new(String::new());
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Arc<String> = Arc::new(String::new());
let mut t_94: Arc<String> = Arc::new(String::new());
let mut t_95: Arc<String> = Arc::new(String::new());
let mut t_96: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_97: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_98: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_99: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_100: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_101: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_102: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_103: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_104: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_105: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_106: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_107: u8 = 0u8;
let mut t_108: u32 = 0u32;
let mut t_109: u8 = 0u8;
let mut t_110: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Big = Big::default();
let mut t_113: Arc<String> = Arc::new(String::new());
let mut t_114: Arc<String> = Arc::new(String::new());
let mut t_115: u32 = 0u32;
let mut t_116: Big = Big::default();
let mut t_117: Arc<String> = Arc::new(String::new());
let mut t_118: Arc<String> = Arc::new(String::new());
let mut t_119: Arc<String> = Arc::new(String::new());
let mut t_120: Arc<String> = Arc::new(String::new());
let mut t_121: Arc<String> = Arc::new(String::new());
let mut t_122: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_123: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_124: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_125: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_126: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_127: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_128: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_129: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_130: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_131: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_132: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_133: u8 = 0u8;
let mut t_134: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_135: Arc<String> = Arc::new(String::new());
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Arc<String> = Arc::new(String::new());
let mut t_138: Arc<String> = Arc::new(String::new());
let mut t_139: Arc<String> = Arc::new(String::new());
let mut t_140: Arc<String> = Arc::new(String::new());
let mut t_141: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_142: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_143: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_144: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_145: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_148: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_149: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_150: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_151: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_152: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_153: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_154: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_155: Arc<String> = Arc::new(String::new());
let mut t_156: Arc<String> = Arc::new(String::new());
let mut t_157: Arc<String> = Arc::new(String::new());
let mut t_158: Arc<String> = Arc::new(String::new());
let mut t_159: Arc<String> = Arc::new(String::new());
let mut t_160: Arc<String> = Arc::new(String::new());
let mut t_161: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_162: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_163: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_164: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_165: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_166: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_167: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_168: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_169: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_170: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_171: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_172: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_173: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_174: Arc<String> = Arc::new(String::new());
let mut t_175: Arc<String> = Arc::new(String::new());
let mut t_176: Arc<String> = Arc::new(String::new());
let mut t_177: Arc<String> = Arc::new(String::new());
let mut t_178: Arc<String> = Arc::new(String::new());
let mut t_179: Arc<String> = Arc::new(String::new());
let mut t_180: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_181: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_182: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_183: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_184: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_185: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_186: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_187: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_188: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_189: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_190: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_191: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_192: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_193: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_194: Arc<String> = Arc::new(String::new());
let mut t_195: Arc<String> = Arc::new(String::new());
let mut t_196: Arc<String> = Arc::new(String::new());
let mut t_197: Arc<String> = Arc::new(String::new());
let mut t_198: Arc<String> = Arc::new(String::new());
let mut t_199: Arc<String> = Arc::new(String::new());
let mut t_200: Arc<String> = Arc::new(String::new());
let mut t_201: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_202: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_203: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_204: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_205: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_206: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
x_6 = cp_5.f_3;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_7 = __f0;
r_8 = v_7;
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
if (x_9) != 0 {
r_206 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
} else {
x_11 = k_strata_kernel_segment_flow_hop_of_a94543e6(cp_10.f_4.clone());
t_13 = cp_12.f_0.f_5.clone();
{ let __nm_s = t_13.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_16 = k_strata_kernel_segment_flow_decide_abdfcfdf_k8b292c10();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_16 = k_std_map_get_6bbdd595_u(t_15, v_14, a0.f_3.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
t_18 = k_strata_kernel_segment_flow_decide_abdfcfdf_keb849322();
t_19 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1b11356b();
t_20 = a0.f_3.f_0.clone();
t_21 = k_strata_kernel_segment_flow_decide_abdfcfdf_kb3b31a06();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = __nm_cat(t_19, &*{t_22});
t_24 = k_strata_kernel_segment_flow_detail_6221d682(t_23);
t_25 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_18, f_5: t_24 };
t_26 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_25)) };
t_27 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_26)) };
r_205 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_27)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_28 = __f0;
{ let __nm_s = v_28.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
t_29 = k_strata_kernel_automation_automation_prin_d898dc0a(v_28.f_0.clone());
x_30 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_29)) };
x_31 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_12.f_0.clone(), x_30.clone());
{ let __nm_s = cp_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_191 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_33 = __f0;
t_34 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_12.clone(), x_30.clone(), v_33, x_6.clone());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_35 = __f0;
t_36 = ((v_35) ^ (1u8));
if (t_36) != 0 {
r_188 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
} else {
x_37 = k_strata_kernel_segment_flow_event_params_b6b1d694_u(cp_17, cp_10);
t_38 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2();
t_39 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2();
t_40 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd2876ff2();
t_41 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(cp_12)) };
x_42 = Tstrata_kernel_expr_Env { f_0: t_38, f_1: t_39, f_2: t_40, f_3: x_37.clone(), f_4: x_6, f_5: x_30, f_6: x_31, f_7: t_41 };
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_43 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_44 = (((x_11) > (t_43)) as u8);
if (t_44) != 0 {
t_45 = k_strata_kernel_segment_flow_decide_abdfcfdf_kdde442fd();
t_46 = k_strata_kernel_segment_flow_decide_abdfcfdf_k9e08226f();
t_47 = __nm_bofu(((x_11) as u128));
t_48 = __nm_bdec(t_47);
t_49 = k_strata_kernel_segment_flow_decide_abdfcfdf_k3c42f7d2();
t_50 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_51 = __nm_bofu(((t_50) as u128));
t_52 = __nm_bdec(t_51);
t_53 = __nm_cat(t_49, &*{t_52});
t_54 = __nm_cat(t_48, &*{t_53});
t_55 = __nm_cat(t_46, &*{t_54});
t_56 = k_strata_kernel_segment_flow_detail_6221d682(t_55);
t_57 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_45, f_5: t_56 };
t_58 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_57)) };
t_59 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_58)) };
r_104 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_59)) };
} else {
{ let __nm_s = v_28.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_60 = k_strata_kernel_automation_automation_prin_d898dc0a(v_28.f_0.clone());
t_61 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd3e121ad();
t_62 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_28.f_0, f_2: cp_17, f_3: x_11, f_4: t_60, f_5: v_28.f_6, f_6: t_13.f_0, f_7: t_61, f_8: x_37 };
t_63 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_62)) };
t_64 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_63)) };
r_103 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_64)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_65 = __f0;
t_66 = k_strata_kernel_expr_eval_1a19cd7b_u(v_65.clone(), x_42.clone());
{ let __nm_s = t_66;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_67 = __f0;
t_68 = k_strata_kernel_types_Value_is_null_1f043704(v_67.clone());
if (t_68) != 0 {
t_69 = k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa();
t_70 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33();
t_71 = v_28.f_0.f_0;
t_72 = k_strata_kernel_segment_flow_decide_abdfcfdf_kb0226998();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = __nm_cat(t_70, &*{t_73});
t_75 = k_strata_kernel_segment_flow_detail_6221d682(t_74);
t_76 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_69, f_5: t_75 };
t_77 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_76)) };
t_78 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_77)) };
r_86 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_78)) };
} else {
t_79 = k_strata_kernel_automation_automation_prin_d898dc0a(v_28.f_0.clone());
t_80 = k_strata_kernel_json_types_Value_9f8198f0(v_67);
t_81 = k_strata_kernel_canon_hash_of_d98d0076(t_80);
t_82 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_81)) };
t_83 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_28.f_0, f_2: cp_17, f_3: x_11, f_4: t_79, f_5: v_28.f_6, f_6: t_13.f_0, f_7: t_82, f_8: x_37 };
t_84 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_83)) };
t_85 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_84)) };
r_86 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_85)) };
}
r_102 = r_86;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_87 = __f0;
t_88 = k_strata_kernel_expr_missing_d44c9965_u(v_65, x_42);
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_89 = k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa();
t_90 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33();
t_91 = v_28.f_0.f_0;
t_92 = k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5();
t_93 = __nm_cat(t_91, &*{t_92});
t_94 = __nm_cat(t_90, &*{t_93});
t_95 = k_strata_kernel_segment_flow_detail_6221d682(t_94);
t_96 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_89, f_5: t_95 };
t_97 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_96)) };
t_98 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_97)) };
r_101 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_98)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_99 = __f0;
t_100 = k_strata_kernel_rules_insufficient_f1fa08ec(v_99);
r_101 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_100)) };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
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
r_104 = r_103;
}
r_187 = r_104;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_105 = __f0;
t_106 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_105.clone(), x_42.clone());
{ let __nm_s = t_106;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_107 = __f0;
if (v_107) != 0 {
t_108 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_109 = (((x_11) > (t_108)) as u8);
if (t_109) != 0 {
t_110 = k_strata_kernel_segment_flow_decide_abdfcfdf_kdde442fd();
t_111 = k_strata_kernel_segment_flow_decide_abdfcfdf_k9e08226f();
t_112 = __nm_bofu(((x_11) as u128));
t_113 = __nm_bdec(t_112);
t_114 = k_strata_kernel_segment_flow_decide_abdfcfdf_k3c42f7d2();
t_115 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_116 = __nm_bofu(((t_115) as u128));
t_117 = __nm_bdec(t_116);
t_118 = __nm_cat(t_114, &*{t_117});
t_119 = __nm_cat(t_113, &*{t_118});
t_120 = __nm_cat(t_111, &*{t_119});
t_121 = k_strata_kernel_segment_flow_detail_6221d682(t_120);
t_122 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_110, f_5: t_121 };
t_123 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_122)) };
t_124 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_123)) };
r_169 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_124)) };
} else {
{ let __nm_s = v_28.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_125 = k_strata_kernel_automation_automation_prin_d898dc0a(v_28.f_0.clone());
t_126 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd3e121ad();
t_127 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_28.f_0, f_2: cp_17, f_3: x_11, f_4: t_125, f_5: v_28.f_6, f_6: t_13.f_0, f_7: t_126, f_8: x_37 };
t_128 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_127)) };
t_129 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_128)) };
r_168 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_129)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_130 = __f0;
t_131 = k_strata_kernel_expr_eval_1a19cd7b_u(v_130.clone(), x_42.clone());
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_132 = __f0;
t_133 = k_strata_kernel_types_Value_is_null_1f043704(v_132.clone());
if (t_133) != 0 {
t_134 = k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa();
t_135 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33();
t_136 = v_28.f_0.f_0;
t_137 = k_strata_kernel_segment_flow_decide_abdfcfdf_kb0226998();
t_138 = __nm_cat(t_136, &*{t_137});
t_139 = __nm_cat(t_135, &*{t_138});
t_140 = k_strata_kernel_segment_flow_detail_6221d682(t_139);
t_141 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_134, f_5: t_140 };
t_142 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_141)) };
t_143 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_142)) };
r_151 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_143)) };
} else {
t_144 = k_strata_kernel_automation_automation_prin_d898dc0a(v_28.f_0.clone());
t_145 = k_strata_kernel_json_types_Value_9f8198f0(v_132);
t_146 = k_strata_kernel_canon_hash_of_d98d0076(t_145);
t_147 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_146)) };
t_148 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_28.f_0, f_2: cp_17, f_3: x_11, f_4: t_144, f_5: v_28.f_6, f_6: t_13.f_0, f_7: t_147, f_8: x_37 };
t_149 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_148)) };
t_150 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_149)) };
r_151 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_150)) };
}
r_167 = r_151;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_152 = __f0;
t_153 = k_strata_kernel_expr_missing_d44c9965_u(v_130, x_42);
{ let __nm_s = t_153;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_154 = k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa();
t_155 = k_strata_kernel_segment_flow_decide_abdfcfdf_kd3c3ac33();
t_156 = v_28.f_0.f_0;
t_157 = k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5();
t_158 = __nm_cat(t_156, &*{t_157});
t_159 = __nm_cat(t_155, &*{t_158});
t_160 = k_strata_kernel_segment_flow_detail_6221d682(t_159);
t_161 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_154, f_5: t_160 };
t_162 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_161)) };
t_163 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_162)) };
r_166 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_163)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_164 = __f0;
t_165 = k_strata_kernel_rules_insufficient_f1fa08ec(v_164);
r_166 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_165)) };
}
_ => {
__nm_trap();
}
}
}
r_167 = r_166;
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
r_169 = r_168;
}
r_170 = r_169;
} else {
r_170 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
}
r_186 = r_170;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_171 = __f0;
t_172 = k_strata_kernel_expr_missing_d44c9965_u(v_105, x_42);
{ let __nm_s = t_172;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_173 = k_strata_kernel_segment_flow_decide_abdfcfdf_k367ad7fa();
t_174 = k_strata_kernel_segment_flow_decide_abdfcfdf_k5b54e912();
t_175 = a0.f_0.f_0.clone();
t_176 = k_strata_kernel_segment_flow_decide_abdfcfdf_kb10d19e5();
t_177 = __nm_cat(t_175, &*{t_176});
t_178 = __nm_cat(t_174, &*{t_177});
t_179 = k_strata_kernel_segment_flow_detail_6221d682(t_178);
t_180 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_173, f_5: t_179 };
t_181 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_180)) };
t_182 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_181)) };
r_185 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_182)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_183 = __f0;
t_184 = k_strata_kernel_rules_insufficient_f1fa08ec(v_183);
r_185 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_184)) };
}
_ => {
__nm_trap();
}
}
}
r_186 = r_185;
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
}
_ => {
__nm_trap();
}
}
}
r_188 = r_187;
}
r_190 = r_188;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_189 = __f0;
r_190 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_189)) };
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
r_204 = r_191;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_192 = __f0;
t_193 = k_strata_kernel_segment_flow_decide_abdfcfdf_ka20e4d80();
t_194 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1b11356b();
t_195 = v_28.f_0.f_0;
t_196 = k_strata_kernel_segment_flow_decide_abdfcfdf_k5ad93dce();
t_197 = __nm_cat(t_196, &*{v_192.f_0});
t_198 = __nm_cat(t_195, &*{t_197});
t_199 = __nm_cat(t_194, &*{t_198});
t_200 = k_strata_kernel_segment_flow_detail_6221d682(t_199);
t_201 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_193, f_5: t_200 };
t_202 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_201)) };
t_203 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_202)) };
r_204 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_203)) };
}
_ => {
__nm_trap();
}
}
}
r_205 = r_204;
}
_ => {
__nm_trap();
}
}
}
r_206 = r_205;
}
return r_206;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_0: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut v_1: u8 = 0u8;
let mut r_2: u8 = 0u8;
let mut x_3: u8 = 0u8;
let mut x_4: u32 = 0u32;
let mut t_5: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_6: Tstd_Map_2d8a65c3 = Tstd_Map_2d8a65c3::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>);
let mut r_8: Tstd_Option_83b42bd5 = Tstd_Option_83b42bd5::__nm_zero();
let mut t_9: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_17: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_18: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_19: Tstrata_types_AutomationDef = Tstrata_types_AutomationDef::__nm_zero();
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut x_21: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_22: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut v_23: Tstrata_types_Record = Tstrata_types_Record::__nm_zero();
let mut t_24: Tstrata_types_Result_c4a3b3f7 = Tstrata_types_Result_c4a3b3f7::__nm_zero();
let mut v_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut x_27: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_28: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_29: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_30: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_31: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_32: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_33: u32 = 0u32;
let mut t_34: u8 = 0u8;
let mut t_35: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Big = Big::default();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: u32 = 0u32;
let mut t_41: Big = Big::default();
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Arc<String> = Arc::new(String::new());
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_48: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_49: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_50: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_51: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_52: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_53: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_54: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_55: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_56: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_57: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_58: u8 = 0u8;
let mut t_59: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Arc<String> = Arc::new(String::new());
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<String> = Arc::new(String::new());
let mut t_66: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_67: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_68: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_69: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_71: Arc<String> = Arc::new(String::new());
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_74: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_75: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_76: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_77: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_78: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_79: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: Arc<String> = Arc::new(String::new());
let mut t_82: Arc<String> = Arc::new(String::new());
let mut t_83: Arc<String> = Arc::new(String::new());
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_87: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_88: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_89: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_90: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_91: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_92: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_93: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_94: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_95: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_96: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_97: u8 = 0u8;
let mut t_98: u32 = 0u32;
let mut t_99: u8 = 0u8;
let mut t_100: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_101: Arc<String> = Arc::new(String::new());
let mut t_102: Big = Big::default();
let mut t_103: Arc<String> = Arc::new(String::new());
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: u32 = 0u32;
let mut t_106: Big = Big::default();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Arc<String> = Arc::new(String::new());
let mut t_109: Arc<String> = Arc::new(String::new());
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Arc<String> = Arc::new(String::new());
let mut t_112: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_113: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_114: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_115: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_116: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_117: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_118: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_119: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_120: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut t_121: Tstrata_types_Result_862bda5f = Tstrata_types_Result_862bda5f::__nm_zero();
let mut v_122: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_123: u8 = 0u8;
let mut t_124: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_125: Arc<String> = Arc::new(String::new());
let mut t_126: Arc<String> = Arc::new(String::new());
let mut t_127: Arc<String> = Arc::new(String::new());
let mut t_128: Arc<String> = Arc::new(String::new());
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: Arc<String> = Arc::new(String::new());
let mut t_131: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_132: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_133: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut t_134: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_135: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_136: Arc<String> = Arc::new(String::new());
let mut t_137: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_138: Tstrata_types_AutomationStart = Tstrata_types_AutomationStart::__nm_zero();
let mut t_139: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_140: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_141: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_142: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_143: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_144: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_145: Arc<String> = Arc::new(String::new());
let mut t_146: Arc<String> = Arc::new(String::new());
let mut t_147: Arc<String> = Arc::new(String::new());
let mut t_148: Arc<String> = Arc::new(String::new());
let mut t_149: Arc<String> = Arc::new(String::new());
let mut t_150: Arc<String> = Arc::new(String::new());
let mut t_151: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_152: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_153: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_154: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_155: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_156: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_157: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_158: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_159: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_160: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_161: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut t_162: Tstd_Option_d7d56b19 = Tstd_Option_d7d56b19::__nm_zero();
let mut t_163: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_164: Arc<String> = Arc::new(String::new());
let mut t_165: Arc<String> = Arc::new(String::new());
let mut t_166: Arc<String> = Arc::new(String::new());
let mut t_167: Arc<String> = Arc::new(String::new());
let mut t_168: Arc<String> = Arc::new(String::new());
let mut t_169: Arc<String> = Arc::new(String::new());
let mut t_170: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_171: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_172: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut v_173: Tstrata_types_StateNeed = Tstrata_types_StateNeed::__nm_zero();
let mut t_174: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_175: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_176: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_177: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_178: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_179: Tstrata_types_DomainError = Tstrata_types_DomainError::__nm_zero();
let mut r_180: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_181: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut v_182: Tstrata_types_RoleId = Tstrata_types_RoleId::__nm_zero();
let mut t_183: Tstrata_types_AutomationExceptionReason = Tstrata_types_AutomationExceptionReason::__nm_zero();
let mut t_184: Arc<String> = Arc::new(String::new());
let mut t_185: Arc<String> = Arc::new(String::new());
let mut t_186: Arc<String> = Arc::new(String::new());
let mut t_187: Arc<String> = Arc::new(String::new());
let mut t_188: Arc<String> = Arc::new(String::new());
let mut t_189: Arc<String> = Arc::new(String::new());
let mut t_190: Arc<String> = Arc::new(String::new());
let mut t_191: Tstrata_types_AutomationDecline = Tstrata_types_AutomationDecline::__nm_zero();
let mut t_192: Tstrata_types_Effect = Tstrata_types_Effect::__nm_zero();
let mut t_193: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
let mut r_194: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_195: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
let mut r_196: Tstrata_types_Result_435492ef = Tstrata_types_Result_435492ef::__nm_zero();
x_0 = a1.f_3;
{ let __nm_s = a5.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_1 = __f0;
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
if (x_3) != 0 {
r_196 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
} else {
x_4 = k_strata_kernel_segment_flow_hop_of_a94543e6(a3.f_4.clone());
t_5 = a0.f_0.f_5.clone();
{ let __nm_s = t_5.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_8 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kea7c786e();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
r_8 = k_std_map_get_6bbdd595_u(t_7, v_6, a5.f_3.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_83b42bd5::C0 => {
t_9 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_ka6d3d8db();
t_10 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf1fed8f5();
t_11 = a5.f_3.f_0.clone();
t_12 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k759732fc();
t_13 = __nm_cat(t_11, &*{t_12});
t_14 = __nm_cat(t_10, &*{t_13});
t_15 = k_strata_kernel_segment_flow_detail_6221d682(t_14);
t_16 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_9, f_5: t_15 };
t_17 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_16)) };
t_18 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_17)) };
r_195 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_18)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
v_19 = __f0;
{ let __nm_s = v_19.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
t_20 = k_strata_kernel_automation_automation_prin_d898dc0a(v_19.f_0.clone());
x_21 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_20)) };
x_22 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_21.clone());
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_181 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
v_23 = __f0;
t_24 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), x_21.clone(), v_23, x_0.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
v_25 = __f0;
t_26 = ((v_25) ^ (1u8));
if (t_26) != 0 {
r_178 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
} else {
x_27 = k_strata_kernel_segment_flow_event_params_b6b1d694_u(a2, a3);
t_28 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274();
t_29 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274();
t_30 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274();
t_31 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_32 = Tstrata_kernel_expr_Env { f_0: t_28, f_1: t_29, f_2: t_30, f_3: x_27.clone(), f_4: x_0, f_5: x_21, f_6: x_22, f_7: t_31 };
{ let __nm_s = a5.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_33 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_34 = (((x_4) > (t_33)) as u8);
if (t_34) != 0 {
t_35 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_ke4a26a56();
t_36 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd550a301();
t_37 = __nm_bofu(((x_4) as u128));
t_38 = __nm_bdec(t_37);
t_39 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kbb6a3afa();
t_40 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_41 = __nm_bofu(((t_40) as u128));
t_42 = __nm_bdec(t_41);
t_43 = __nm_cat(t_39, &*{t_42});
t_44 = __nm_cat(t_38, &*{t_43});
t_45 = __nm_cat(t_36, &*{t_44});
t_46 = k_strata_kernel_segment_flow_detail_6221d682(t_45);
t_47 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_35, f_5: t_46 };
t_48 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_47)) };
t_49 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_48)) };
r_94 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_49)) };
} else {
{ let __nm_s = v_19.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_50 = k_strata_kernel_automation_automation_prin_d898dc0a(v_19.f_0.clone());
t_51 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k182702a3();
t_52 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_19.f_0, f_2: a2, f_3: x_4, f_4: t_50, f_5: v_19.f_6, f_6: t_5.f_0, f_7: t_51, f_8: x_27 };
t_53 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_52)) };
t_54 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_53)) };
r_93 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_54)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_55 = __f0;
t_56 = k_strata_kernel_expr_eval_1a19cd7b_u(v_55.clone(), x_32.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_57 = __f0;
t_58 = k_strata_kernel_types_Value_is_null_1f043704(v_57.clone());
if (t_58) != 0 {
t_59 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2();
t_60 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c();
t_61 = v_19.f_0.f_0;
t_62 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k95543d4d();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = __nm_cat(t_60, &*{t_63});
t_65 = k_strata_kernel_segment_flow_detail_6221d682(t_64);
t_66 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_59, f_5: t_65 };
t_67 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_66)) };
t_68 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_67)) };
r_76 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_68)) };
} else {
t_69 = k_strata_kernel_automation_automation_prin_d898dc0a(v_19.f_0.clone());
t_70 = k_strata_kernel_json_types_Value_9f8198f0(v_57);
t_71 = k_strata_kernel_canon_hash_of_d98d0076(t_70);
t_72 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_71)) };
t_73 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_19.f_0, f_2: a2, f_3: x_4, f_4: t_69, f_5: v_19.f_6, f_6: t_5.f_0, f_7: t_72, f_8: x_27 };
t_74 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_73)) };
t_75 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_74)) };
r_76 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_75)) };
}
r_92 = r_76;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_77 = __f0;
t_78 = k_strata_kernel_expr_missing_d44c9965_u(v_55, x_32);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_79 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2();
t_80 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c();
t_81 = v_19.f_0.f_0;
t_82 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b();
t_83 = __nm_cat(t_81, &*{t_82});
t_84 = __nm_cat(t_80, &*{t_83});
t_85 = k_strata_kernel_segment_flow_detail_6221d682(t_84);
t_86 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_79, f_5: t_85 };
t_87 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_86)) };
t_88 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_87)) };
r_91 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_88)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_89 = __f0;
t_90 = k_strata_kernel_rules_insufficient_f1fa08ec(v_89);
r_91 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_90)) };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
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
r_177 = r_94;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_95 = __f0;
t_96 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_95.clone(), x_32.clone());
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_97 = __f0;
if (v_97) != 0 {
t_98 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_99 = (((x_4) > (t_98)) as u8);
if (t_99) != 0 {
t_100 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_ke4a26a56();
t_101 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd550a301();
t_102 = __nm_bofu(((x_4) as u128));
t_103 = __nm_bdec(t_102);
t_104 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kbb6a3afa();
t_105 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_106 = __nm_bofu(((t_105) as u128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(t_104, &*{t_107});
t_109 = __nm_cat(t_103, &*{t_108});
t_110 = __nm_cat(t_101, &*{t_109});
t_111 = k_strata_kernel_segment_flow_detail_6221d682(t_110);
t_112 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_100, f_5: t_111 };
t_113 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_112)) };
t_114 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_113)) };
r_159 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_114)) };
} else {
{ let __nm_s = v_19.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
t_115 = k_strata_kernel_automation_automation_prin_d898dc0a(v_19.f_0.clone());
t_116 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k182702a3();
t_117 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_19.f_0, f_2: a2, f_3: x_4, f_4: t_115, f_5: v_19.f_6, f_6: t_5.f_0, f_7: t_116, f_8: x_27 };
t_118 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_117)) };
t_119 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_118)) };
r_158 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_119)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_120 = __f0;
t_121 = k_strata_kernel_expr_eval_1a19cd7b_u(v_120.clone(), x_32.clone());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
v_122 = __f0;
t_123 = k_strata_kernel_types_Value_is_null_1f043704(v_122.clone());
if (t_123) != 0 {
t_124 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2();
t_125 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c();
t_126 = v_19.f_0.f_0;
t_127 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k95543d4d();
t_128 = __nm_cat(t_126, &*{t_127});
t_129 = __nm_cat(t_125, &*{t_128});
t_130 = k_strata_kernel_segment_flow_detail_6221d682(t_129);
t_131 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_124, f_5: t_130 };
t_132 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_131)) };
t_133 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_132)) };
r_141 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_133)) };
} else {
t_134 = k_strata_kernel_automation_automation_prin_d898dc0a(v_19.f_0.clone());
t_135 = k_strata_kernel_json_types_Value_9f8198f0(v_122);
t_136 = k_strata_kernel_canon_hash_of_d98d0076(t_135);
t_137 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_136)) };
t_138 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_19.f_0, f_2: a2, f_3: x_4, f_4: t_134, f_5: v_19.f_6, f_6: t_5.f_0, f_7: t_137, f_8: x_27 };
t_139 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_138)) };
t_140 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_139)) };
r_141 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_140)) };
}
r_157 = r_141;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
v_142 = __f0;
t_143 = k_strata_kernel_expr_missing_d44c9965_u(v_120, x_32);
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_144 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2();
t_145 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c();
t_146 = v_19.f_0.f_0;
t_147 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b();
t_148 = __nm_cat(t_146, &*{t_147});
t_149 = __nm_cat(t_145, &*{t_148});
t_150 = k_strata_kernel_segment_flow_detail_6221d682(t_149);
t_151 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_144, f_5: t_150 };
t_152 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_151)) };
t_153 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_152)) };
r_156 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_153)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_154 = __f0;
t_155 = k_strata_kernel_rules_insufficient_f1fa08ec(v_154);
r_156 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_155)) };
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
r_158 = r_157;
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
}
r_160 = r_159;
} else {
r_160 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
}
r_176 = r_160;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_161 = __f0;
t_162 = k_strata_kernel_expr_missing_d44c9965_u(v_95, x_32);
{ let __nm_s = t_162;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
t_163 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2();
t_164 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k55202ca2();
t_165 = a5.f_0.f_0.clone();
t_166 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b();
t_167 = __nm_cat(t_165, &*{t_166});
t_168 = __nm_cat(t_164, &*{t_167});
t_169 = k_strata_kernel_segment_flow_detail_6221d682(t_168);
t_170 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_163, f_5: t_169 };
t_171 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_170)) };
t_172 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_171)) };
r_175 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_172)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
v_173 = __f0;
t_174 = k_strata_kernel_rules_insufficient_f1fa08ec(v_173);
r_175 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_174)) };
}
_ => {
__nm_trap();
}
}
}
r_176 = r_175;
}
_ => {
__nm_trap();
}
}
}
r_177 = r_176;
}
_ => {
__nm_trap();
}
}
}
r_178 = r_177;
}
r_180 = r_178;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
v_179 = __f0;
r_180 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_179)) };
}
_ => {
__nm_trap();
}
}
}
r_181 = r_180;
}
_ => {
__nm_trap();
}
}
}
r_194 = r_181;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
v_182 = __f0;
t_183 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k94561659();
t_184 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf1fed8f5();
t_185 = v_19.f_0.f_0;
t_186 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd8fc181b();
t_187 = __nm_cat(t_186, &*{v_182.f_0});
t_188 = __nm_cat(t_185, &*{t_187});
t_189 = __nm_cat(t_184, &*{t_188});
t_190 = k_strata_kernel_segment_flow_detail_6221d682(t_189);
t_191 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_183, f_5: t_190 };
t_192 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_191)) };
t_193 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_192)) };
r_194 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_193)) };
}
_ => {
__nm_trap();
}
}
}
r_195 = r_194;
}
_ => {
__nm_trap();
}
}
}
r_196 = r_195;
}
return r_196;
}

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k182702a3__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k182702a3() -> Tstd_Option_ac72a09a { __nm_konst(13247882386802255134u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k182702a3", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k182702a3__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723__nm_init() -> Tstrata_types_Result_435492ef {
let mut t_0: Tstd_Option_2353a9db = Tstd_Option_2353a9db::__nm_zero();
t_0 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) };
return Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_0)) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723() -> Tstrata_types_Result_435492ef { __nm_konst(9762199695915694420u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k55202ca2__nm_init() -> Arc<String> {
return Arc::new(String::from("the condition of trigger "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k55202ca2() -> Arc<String> { __nm_konst(2713356112086627496u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k55202ca2", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k55202ca2__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k759732fc__nm_init() -> Arc<String> {
return Arc::new(String::from(" does not exist"));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k759732fc() -> Arc<String> { __nm_konst(8044478028655898276u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k759732fc", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k759732fc__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c__nm_init() -> Arc<String> {
return Arc::new(String::from("the run key of automation "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c() -> Arc<String> { __nm_konst(9812099102695590146u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k9040773c__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2() -> Tstrata_types_AutomationExceptionReason { __nm_konst(13029017226981981521u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k919993c2__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k94561659__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k94561659() -> Tstrata_types_AutomationExceptionReason { __nm_konst(8050635912146516127u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k94561659", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k94561659__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k95543d4d__nm_init() -> Arc<String> {
return Arc::new(String::from(" is null"));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k95543d4d() -> Arc<String> { __nm_konst(15739551733414079937u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_k95543d4d", k_strata_kernel_segment_flow_decide_abdfcfdf_u_k95543d4d__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_ka6d3d8db__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_ka6d3d8db() -> Tstrata_types_AutomationExceptionReason { __nm_konst(15612009886853857188u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_ka6d3d8db", k_strata_kernel_segment_flow_decide_abdfcfdf_u_ka6d3d8db__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kbb6a3afa__nm_init() -> Arc<String> {
return Arc::new(String::from(" is past the hop limit of "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kbb6a3afa() -> Arc<String> { __nm_konst(109326374780300608u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kbb6a3afa", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kbb6a3afa__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd550a301__nm_init() -> Arc<String> {
return Arc::new(String::from("hop "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd550a301() -> Arc<String> { __nm_konst(2059465091696541453u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd550a301", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd550a301__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd8fc181b__nm_init() -> Arc<String> {
return Arc::new(String::from(" is suspended: its definer may not confer role "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd8fc181b() -> Arc<String> { __nm_konst(12151938317794334035u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd8fc181b", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kd8fc181b__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_ke4a26a56__nm_init() -> Tstrata_types_AutomationExceptionReason {
return Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_ke4a26a56() -> Tstrata_types_AutomationExceptionReason { __nm_konst(17533376350895770463u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_ke4a26a56", k_strata_kernel_segment_flow_decide_abdfcfdf_u_ke4a26a56__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kea7c786e__nm_init() -> Tstd_Option_83b42bd5 {
return Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kea7c786e() -> Tstd_Option_83b42bd5 { __nm_konst(12641593632022457u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kea7c786e", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kea7c786e__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf1fed8f5__nm_init() -> Arc<String> {
return Arc::new(String::from("automation "));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf1fed8f5() -> Arc<String> { __nm_konst(7283835455887940703u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf1fed8f5", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf1fed8f5__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274() -> Tstd_Option_f8e46209 { __nm_konst(2500156242101672107u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kf3e8f274__nm_init) }

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b__nm_init() -> Arc<String> {
return Arc::new(String::from(" cannot be evaluated"));
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b() -> Arc<String> { __nm_konst(7904611774579970718u64, "k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b", k_strata_kernel_segment_flow_decide_abdfcfdf_u_kfb802b8b__nm_init) }

pub fn k_strata_kernel_segment_flow_detail_6221d682(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut r_4: Arc<String> = Arc::new(String::new());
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

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k0e12844a__nm_init() -> Arc<String> {
return Arc::new(String::from("refresh"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k0e12844a() -> Arc<String> { __nm_konst(3275045504294473685u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k0e12844a", k_strata_kernel_segment_flow_event_params_b6b1d694_k0e12844a__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k1a89e587__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k1a89e587() -> Arc<String> { __nm_konst(12091469535149012396u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k1a89e587", k_strata_kernel_segment_flow_event_params_b6b1d694_k1a89e587__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k3b891257__nm_init() -> Arc<String> {
return Arc::new(String::from("seq"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k3b891257() -> Arc<String> { __nm_konst(2803778474229411627u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k3b891257", k_strata_kernel_segment_flow_event_params_b6b1d694_k3b891257__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k485841b8__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k485841b8() -> Arc<String> { __nm_konst(14435232612977047598u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k485841b8", k_strata_kernel_segment_flow_event_params_b6b1d694_k485841b8__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k4bf3a5b7__nm_init() -> Arc<String> {
return Arc::new(String::from("erasure"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k4bf3a5b7() -> Arc<String> { __nm_konst(1168701335754722191u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k4bf3a5b7", k_strata_kernel_segment_flow_event_params_b6b1d694_k4bf3a5b7__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k62f1e2ae__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate-change"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k62f1e2ae() -> Arc<String> { __nm_konst(13536946085229928757u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k62f1e2ae", k_strata_kernel_segment_flow_event_params_b6b1d694_k62f1e2ae__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k6f80924d__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k6f80924d() -> Arc<String> { __nm_konst(403964098862785572u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k6f80924d", k_strata_kernel_segment_flow_event_params_b6b1d694_k6f80924d__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k6fe64a33__nm_init() -> Arc<String> {
return Arc::new(String::from("segment"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k6fe64a33() -> Arc<String> { __nm_konst(5203692919250825228u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k6fe64a33", k_strata_kernel_segment_flow_event_params_b6b1d694_k6fe64a33__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5__nm_init() -> Arc<Vec<Tstd_Tuple2_21f6e423>> {
return Arc::new(Vec::<Tstd_Tuple2_21f6e423>::new());
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5() -> Arc<Vec<Tstd_Tuple2_21f6e423>> { __nm_konst(17170391189944577637u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5", k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_kc3e4222c__nm_init() -> Arc<String> {
return Arc::new(String::from("hop"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_kc3e4222c() -> Arc<String> { __nm_konst(9467648501192188181u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_kc3e4222c", k_strata_kernel_segment_flow_event_params_b6b1d694_kc3e4222c__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_ke4e55769__nm_init() -> Arc<String> {
return Arc::new(String::from("change"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_ke4e55769() -> Arc<String> { __nm_konst(10031244037473710601u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_ke4e55769", k_strata_kernel_segment_flow_event_params_b6b1d694_ke4e55769__nm_init) }

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_l_0(mut cp_4: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut r_6: i64 = 0i64;
let mut t_7: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_8: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_9: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: i64 = 0i64;
let mut t_12: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_13: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_14: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: u32 = 0u32;
let mut t_17: i64 = 0i64;
let mut t_18: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_19: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_23: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_24: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_25: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_30: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_31: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut r_34: Arc<String> = Arc::new(String::new());
let mut t_35: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_36: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_37: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5();
t_3 = k_strata_kernel_segment_flow_event_params_b6b1d694_k3b891257();
t_5 = (((9223372036854775807u64) < (cp_4)) as u8);
if (t_5) != 0 {
r_6 = (9223372036854775807u64 as i64);
} else {
r_6 = ((cp_4) as i64);
}
t_7 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_6)) };
t_8 = Tstd_Tuple2_21f6e423 { f_0: t_3, f_1: t_7 };
t_9 = { let mut __t = t_2; let __v = t_8; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_10 = k_strata_kernel_segment_flow_event_params_b6b1d694_k1a89e587();
t_11 = a0.f_1.f_0;
t_12 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_11)) };
t_13 = Tstd_Tuple2_21f6e423 { f_0: t_10, f_1: t_12 };
t_14 = { let mut __t = t_9; let __v = t_13; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_15 = k_strata_kernel_segment_flow_event_params_b6b1d694_kc3e4222c();
t_16 = k_strata_kernel_segment_flow_hop_of_a94543e6(a0.f_4.clone());
t_17 = ((t_16) as i64);
t_18 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_17)) };
t_19 = Tstd_Tuple2_21f6e423 { f_0: t_15, f_1: t_18 };
t_20 = { let mut __t = t_14; let __v = t_19; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_21 = k_strata_kernel_segment_flow_event_params_b6b1d694_k485841b8();
t_22 = a0.f_4.f_1.clone();
t_23 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_22.f_0)) };
t_24 = Tstd_Tuple2_21f6e423 { f_0: t_21, f_1: t_23 };
t_25 = { let mut __t = t_20; let __v = t_24; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_26 = k_strata_kernel_segment_flow_event_params_b6b1d694_k6fe64a33();
t_27 = a0.f_4.f_0.clone();
t_28 = t_27.f_0.f_0;
t_29 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_28)) };
t_30 = Tstd_Tuple2_21f6e423 { f_0: t_26, f_1: t_29 };
t_31 = { let mut __t = t_25; let __v = t_30; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_32 = k_strata_kernel_segment_flow_event_params_b6b1d694_k6f80924d();
t_33 = a0.f_4.f_3;
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentReason::C0 => {
r_34 = k_strata_kernel_segment_flow_event_params_b6b1d694_ke4e55769();
}
__nm_Tstrata_types_SegmentReason::C1 => {
r_34 = k_strata_kernel_segment_flow_event_params_b6b1d694_k62f1e2ae();
}
__nm_Tstrata_types_SegmentReason::C2 => {
r_34 = k_strata_kernel_segment_flow_event_params_b6b1d694_k0e12844a();
}
__nm_Tstrata_types_SegmentReason::C3 => {
r_34 = k_strata_kernel_segment_flow_event_params_b6b1d694_k4bf3a5b7();
}
_ => {
__nm_trap();
}
}
}
t_35 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_34)) };
t_36 = Tstd_Tuple2_21f6e423 { f_0: t_32, f_1: t_35 };
t_37 = { let mut __t = t_31; let __v = t_36; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
return k_std_map_of_entries_2a251d8e_u(t_1, t_37);
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u(mut a0: u64, mut a1: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut r_4: i64 = 0i64;
let mut t_5: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_6: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_7: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: i64 = 0i64;
let mut t_10: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_11: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_12: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: u32 = 0u32;
let mut t_15: i64 = 0i64;
let mut t_16: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_17: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_18: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_21: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_22: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_23: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_28: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_29: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut r_32: Arc<String> = Arc::new(String::new());
let mut t_33: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
let mut t_34: Tstd_Tuple2_21f6e423 = Tstd_Tuple2_21f6e423::__nm_zero();
let mut t_35: Arc<Vec<Tstd_Tuple2_21f6e423>> = Arc::new(Vec::new());
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af();
t_2 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k032dfef4();
t_3 = (((9223372036854775807u64) < (a0)) as u8);
if (t_3) != 0 {
r_4 = (9223372036854775807u64 as i64);
} else {
r_4 = ((a0) as i64);
}
t_5 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_4)) };
t_6 = Tstd_Tuple2_21f6e423 { f_0: t_2, f_1: t_5 };
t_7 = { let mut __t = t_1; let __v = t_6; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_8 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k045e1056();
t_9 = a1.f_1.f_0;
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
t_11 = Tstd_Tuple2_21f6e423 { f_0: t_8, f_1: t_10 };
t_12 = { let mut __t = t_7; let __v = t_11; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_13 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k24de4a0e();
t_14 = k_strata_kernel_segment_flow_hop_of_a94543e6(a1.f_4.clone());
t_15 = ((t_14) as i64);
t_16 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_15)) };
t_17 = Tstd_Tuple2_21f6e423 { f_0: t_13, f_1: t_16 };
t_18 = { let mut __t = t_12; let __v = t_17; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_19 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_ke333c5cb();
t_20 = a1.f_4.f_1.clone();
t_21 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_20.f_0)) };
t_22 = Tstd_Tuple2_21f6e423 { f_0: t_19, f_1: t_21 };
t_23 = { let mut __t = t_18; let __v = t_22; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_24 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k6837b42f();
t_25 = a1.f_4.f_0.clone();
t_26 = t_25.f_0.f_0;
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_26)) };
t_28 = Tstd_Tuple2_21f6e423 { f_0: t_24, f_1: t_27 };
t_29 = { let mut __t = t_23; let __v = t_28; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_30 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k85a1c9ed();
t_31 = a1.f_4.f_3;
{ let __nm_s = t_31;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentReason::C0 => {
r_32 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k86855622();
}
__nm_Tstrata_types_SegmentReason::C1 => {
r_32 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k15478060();
}
__nm_Tstrata_types_SegmentReason::C2 => {
r_32 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k7cd18b69();
}
__nm_Tstrata_types_SegmentReason::C3 => {
r_32 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k912f8f64();
}
_ => {
__nm_trap();
}
}
}
t_33 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_32)) };
t_34 = Tstd_Tuple2_21f6e423 { f_0: t_30, f_1: t_33 };
t_35 = { let mut __t = t_29; let __v = t_34; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
return k_std_map_of_entries_2a251d8e_u(t_0, t_35);
}

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k032dfef4__nm_init() -> Arc<String> {
return Arc::new(String::from("seq"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k032dfef4() -> Arc<String> { __nm_konst(10349825307419208066u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k032dfef4", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k032dfef4__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k045e1056__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k045e1056() -> Arc<String> { __nm_konst(15516829218712037329u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k045e1056", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k045e1056__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k15478060__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate-change"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k15478060() -> Arc<String> { __nm_konst(14719339389747435630u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k15478060", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k15478060__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k24de4a0e__nm_init() -> Arc<String> {
return Arc::new(String::from("hop"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k24de4a0e() -> Arc<String> { __nm_konst(11924753172726867425u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k24de4a0e", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k24de4a0e__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af__nm_init() -> Arc<Vec<Tstd_Tuple2_21f6e423>> {
return Arc::new(Vec::<Tstd_Tuple2_21f6e423>::new());
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af() -> Arc<Vec<Tstd_Tuple2_21f6e423>> { __nm_konst(9905907370845673880u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k6837b42f__nm_init() -> Arc<String> {
return Arc::new(String::from("segment"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k6837b42f() -> Arc<String> { __nm_konst(1480326250758871539u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k6837b42f", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k6837b42f__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k7cd18b69__nm_init() -> Arc<String> {
return Arc::new(String::from("refresh"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k7cd18b69() -> Arc<String> { __nm_konst(11473237013424320436u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k7cd18b69", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k7cd18b69__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k85a1c9ed__nm_init() -> Arc<String> {
return Arc::new(String::from("reason"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k85a1c9ed() -> Arc<String> { __nm_konst(4891442714380923177u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k85a1c9ed", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k85a1c9ed__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k86855622__nm_init() -> Arc<String> {
return Arc::new(String::from("change"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k86855622() -> Arc<String> { __nm_konst(9908560878909244371u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k86855622", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k86855622__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k912f8f64__nm_init() -> Arc<String> {
return Arc::new(String::from("erasure"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k912f8f64() -> Arc<String> { __nm_konst(7807069945190899028u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_k912f8f64", k_strata_kernel_segment_flow_event_params_b6b1d694_u_k912f8f64__nm_init) }

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_ke333c5cb__nm_init() -> Arc<String> {
return Arc::new(String::from("person"));
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_ke333c5cb() -> Arc<String> { __nm_konst(10779139914936531377u64, "k_strata_kernel_segment_flow_event_params_b6b1d694_u_ke333c5cb", k_strata_kernel_segment_flow_event_params_b6b1d694_u_ke333c5cb__nm_init) }

pub fn k_strata_kernel_segment_flow_hop_of_a94543e6(mut a0: Tstrata_types_SegmentMembershipEvent) -> u32 {
let mut t_0: u8 = 0u8;
let mut r_1: u32 = 0u32;
t_0 = (((4294967295u64) < (a0.f_6.clone())) as u8);
if (t_0) != 0 {
r_1 = 4294967295u32;
} else {
r_1 = ((a0.f_6) as u32);
}
return r_1;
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
let mut r_7: u8 = 0u8;
let mut v_8: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_9: u8 = 0u8;
let mut v_10: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_11: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_12: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut v_14: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_15: u8 = 0u8;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_2 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_3 = __f0;
v_4 = __f1;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_5 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_6 = __f0;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentDirection::C0 => {
r_7 = k_strata_types_SegmentId_eq_70eafeff_u(v_6, a0.f_0);
}
__nm_Tstrata_types_SegmentDirection::C1 => {
r_7 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_15 = r_7;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_8 = __f0;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentDirection::C0 => {
r_9 = 0u8;
}
__nm_Tstrata_types_SegmentDirection::C1 => {
r_9 = k_strata_types_SegmentId_eq_70eafeff_u(v_8, a0.f_0);
}
_ => {
__nm_trap();
}
}
}
r_15 = r_9;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_10 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_11 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_12 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_13 = __f0;
r_15 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_14 = __f0;
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

pub fn k_strata_kernel_segment_flow_matches_209e16f8_u(mut a0: Tstrata_types_TriggerEvent, mut a1: Tstrata_types_SegmentMembershipEvent) -> u8 {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_2: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_3: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_4: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_5: u8 = 0u8;
let mut v_6: Tstrata_types_SegmentId = Tstrata_types_SegmentId::__nm_zero();
let mut r_7: u8 = 0u8;
let mut v_8: Tstrata_types_LedgerUnit = Tstrata_types_LedgerUnit::__nm_zero();
let mut v_9: Tstrata_types_SettingId = Tstrata_types_SettingId::__nm_zero();
let mut v_10: Tstrata_types_ScheduleId = Tstrata_types_ScheduleId::__nm_zero();
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Tstrata_types_EventKind = Tstrata_types_EventKind::__nm_zero();
let mut r_13: u8 = 0u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C0(__f0) => {
v_0 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C1(__f0, __f1) => {
v_1 = __f0;
v_2 = __f1;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C2(__f0) => {
v_3 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
v_4 = __f0;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentDirection::C0 => {
r_5 = k_strata_types_SegmentId_eq_70eafeff_u(v_4, a1.f_0);
}
__nm_Tstrata_types_SegmentDirection::C1 => {
r_5 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_5;
}
__nm_Tstrata_types_TriggerEvent::C4(__f0) => {
v_6 = __f0;
{ let __nm_s = a1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentDirection::C0 => {
r_7 = 0u8;
}
__nm_Tstrata_types_SegmentDirection::C1 => {
r_7 = k_strata_types_SegmentId_eq_70eafeff_u(v_6, a1.f_0);
}
_ => {
__nm_trap();
}
}
}
r_13 = r_7;
}
__nm_Tstrata_types_TriggerEvent::C5(__f0) => {
v_8 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C6(__f0) => {
v_9 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C7(__f0) => {
v_10 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C8(__f0) => {
v_11 = __f0;
r_13 = 0u8;
}
__nm_Tstrata_types_TriggerEvent::C9(__f0) => {
v_12 = __f0;
r_13 = 0u8;
}
_ => {
__nm_trap();
}
}
}
return r_13;
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_1: Tstrata_kernel_segments_SegmentWrite = Tstrata_kernel_segments_SegmentWrite::__nm_zero();
let mut t_2: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut x_7: u64 = 0u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_10: Tstd_Map_b7f1bec7 = Tstd_Map_b7f1bec7::__nm_zero();
let mut t_11: Tstrata_kernel_segments_Segment = Tstrata_kernel_segments_Segment::__nm_zero();
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Segment>> = Arc::new(Vec::new());
let mut t_13: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_14: Tstrata_kernel_segments_BatchScope = Tstrata_kernel_segments_BatchScope::__nm_zero();
let mut t_15: Tstd_Option_9c2dd50d = Tstd_Option_9c2dd50d::__nm_zero();
let mut t_16: Tstrata_types_SegmentReason = Tstrata_types_SegmentReason::__nm_zero();
let mut t_17: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_18: Tstrata_kernel_segments_Batch = Tstrata_kernel_segments_Batch::__nm_zero();
let mut t_19: Tstrata_kernel_segments_BatchChange = Tstrata_kernel_segments_BatchChange::__nm_zero();
let mut t_20: Arc<Vec<Tstrata_kernel_segments_BatchChange>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segment_flow.restore_write");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = (t_2.f_4.clone()).wrapping_add(1u64);
if ((((t_6) < (t_2.f_4.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.segment_flow.restore_write", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
x_7 = t_6;
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_9 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_2.f_4)) };
t_10 = k_std_map_insert_7ddb8aa8_u(t_8, t_1.f_0, t_2.f_0.clone(), t_9);
t_11 = Tstrata_kernel_segments_Segment { f_0: t_2.f_0.clone(), f_1: t_2.f_1, f_2: t_2.f_2, f_3: t_2.f_3, f_4: x_7, f_5: t_2.f_5, f_6: t_2.f_6, f_7: t_2.f_7, f_8: t_2.f_8, f_9: t_2.f_9, f_10: t_2.f_10, f_11: t_2.f_11, f_12: 0u64, f_13: t_2.f_13 };
t_12 = { let mut __t = t_1.f_3; let __v = t_11; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_13 = { let mut __t = t_1.f_7; let __v = t_2.f_0.clone(); __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_14 = k_strata_kernel_segment_flow_restore_write_881eeed9_k9082b561();
t_15 = k_strata_kernel_segment_flow_restore_write_881eeed9_k38677da1();
t_16 = k_strata_kernel_segment_flow_restore_write_881eeed9_k37ee65e8();
t_17 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_18 = Tstrata_kernel_segments_Batch { f_0: t_2.f_0, f_1: t_14, f_2: x_7, f_3: t_15, f_4: t_16, f_5: 0u64, f_6: t_17 };
t_19 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_18)) };
t_20 = { let mut __t = t_1.f_8; let __v = t_19; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_1 = Tstrata_kernel_segments_SegmentWrite { f_0: t_10, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_12, f_4: t_1.f_4, f_5: t_1.f_5, f_6: t_1.f_6, f_7: t_13, f_8: t_20, f_9: t_1.f_9, f_10: t_1.f_10, f_11: t_1.f_11 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_segment_flow_restore_write_881eeed9_k37ee65e8__nm_init() -> Tstrata_types_SegmentReason {
return Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) };
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9_k37ee65e8() -> Tstrata_types_SegmentReason { __nm_konst(16314486031591777562u64, "k_strata_kernel_segment_flow_restore_write_881eeed9_k37ee65e8", k_strata_kernel_segment_flow_restore_write_881eeed9_k37ee65e8__nm_init) }

fn k_strata_kernel_segment_flow_restore_write_881eeed9_k38677da1__nm_init() -> Tstd_Option_9c2dd50d {
return Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) };
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9_k38677da1() -> Tstd_Option_9c2dd50d { __nm_konst(16585129169785872316u64, "k_strata_kernel_segment_flow_restore_write_881eeed9_k38677da1", k_strata_kernel_segment_flow_restore_write_881eeed9_k38677da1__nm_init) }

fn k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06__nm_init() -> Tstrata_kernel_segments_SegmentWrite {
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
return Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_10, f_11: t_11 };
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06() -> Tstrata_kernel_segments_SegmentWrite { __nm_konst(11768092098308063068u64, "k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06", k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06__nm_init) }

fn k_strata_kernel_segment_flow_restore_write_881eeed9_k9082b561__nm_init() -> Tstrata_kernel_segments_BatchScope {
return Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) };
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9_k9082b561() -> Tstrata_kernel_segments_BatchScope { __nm_konst(7452080682952158793u64, "k_strata_kernel_segment_flow_restore_write_881eeed9_k9082b561", k_strata_kernel_segment_flow_restore_write_881eeed9_k9082b561__nm_init) }

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_StateNeed { k_strata_kernel_segment_flow_subject_need_ef44f9b7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed>) };
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
let mut t_2: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a0.f_0)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(cp_1.f_2, cp_1.f_9, t_2)) };
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_Value = Tstrata_types_Value::__nm_zero();
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a0.f_2, a0.f_9, t_0)) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>>) };
}

fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_ka041cc78__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_ka041cc78() -> Tstrata_kernel_segments_Locate { __nm_konst(11602118924774708124u64, "k_strata_kernel_segment_flow_subject_of_8ce58c8c_ka041cc78", k_strata_kernel_segment_flow_subject_of_8ce58c8c_ka041cc78__nm_init) }

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_0(mut cp_6: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = a0; let __c1 = cp_6; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_4: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_5: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
t_4 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_ka041cc78();
t_5 = Tstrata_kernel_segments_Target { f_0: cp_2.f_0.clone(), f_1: a0, f_2: t_4 };
return k_strata_kernel_segments_locate_b6f1ef24_u(cp_2, cp_3, t_5);
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_kernel_segments_Segment, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstrata_kernel_segments_Locate = Tstrata_kernel_segments_Locate::__nm_zero();
let mut t_1: Tstrata_kernel_segments_Target = Tstrata_kernel_segments_Target::__nm_zero();
t_0 = k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50();
t_1 = Tstrata_kernel_segments_Target { f_0: a1.f_0.clone(), f_1: a2, f_2: t_0 };
return k_strata_kernel_segments_locate_b6f1ef24_u(a1, a0, t_1);
}

fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50__nm_init() -> Tstrata_kernel_segments_Locate {
return Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50() -> Tstrata_kernel_segments_Locate { __nm_konst(833936400306377565u64, "k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50", k_strata_kernel_segment_flow_subject_of_8ce58c8c_u_kb1e46e50__nm_init) }

