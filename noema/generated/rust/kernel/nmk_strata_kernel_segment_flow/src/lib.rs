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

pub fn k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(mut a0: u8) -> Big {
return Big::S(256i64);
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>>) };
}

fn k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac__nm_init() -> Tstrata_types_Result_435492ef {
let mut t_0: Tstd_Option_2353a9db;
t_0 = __nm_c103f46c21149a0bd();
return Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_0)) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac() -> Tstrata_types_Result_435492ef { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac, k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac__nm_init)) }

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_0(mut cp_198: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Context) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>> {
return { let __c0 = a0; let __c1 = cp_198; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_1(mut cp_196: Tstrata_types_Context, mut cp_197: Tstrata_kernel_rules_Lookup, mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>> {
return { let __c0 = cp_196; let __c1 = cp_197; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_2(mut cp_193: Tstrata_types_Context, mut cp_194: Tstrata_kernel_rules_Lookup, mut cp_195: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>> {
return { let __c0 = cp_193; let __c1 = a0; let __c2 = cp_194; let __c3 = cp_195; (Arc::new(move |_a0: Tstd_Option_f8e46209| -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef> { k_strata_kernel_segment_flow_decide_abdfcfdf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_3(mut cp_189: Tstrata_types_Context, mut cp_190: Tstrata_kernel_segments_SegmentEvent, mut cp_191: Tstrata_kernel_rules_Lookup, mut cp_192: u64, mut a0: Tstd_Option_f8e46209) -> Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef> {
return { let __c0 = cp_189; let __c1 = cp_190; let __c2 = cp_191; let __c3 = cp_192; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> Tstrata_types_Result_435492ef { k_strata_kernel_segment_flow_decide_abdfcfdf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef>) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4(mut cp_5: Tstrata_types_Context, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut cp_12: Tstrata_kernel_rules_Lookup, mut cp_17: u64, mut cp_30: Tstd_Option_f8e46209, mut a0: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_6: Tstrata_types_Timestamp;
let mut r_8: u8;
let mut x_9: u8;
let mut r_188: Tstrata_types_Result_435492ef;
x_6 = cp_5.f_3;
{ let __nm_s = a0.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_8 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_7: u8;
v_7 = __f0.clone();
r_8 = v_7;
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
if (x_9) != 0 {
r_188 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
} else {
r_188 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o0(cp_10, cp_12, a0, cp_17, cp_30, x_6);
}
return r_188;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o0(mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut cp_12: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_TriggerDef, mut cp_17: u64, mut cp_30: Tstd_Option_f8e46209, mut x_6: Tstrata_types_Timestamp) -> Tstrata_types_Result_435492ef {
let mut x_11: u32;
let mut t_13: Tstrata_types_TenantSchema;
let mut r_16: Tstd_Option_83b42bd5;
let mut r_187: Tstrata_types_Result_435492ef;
let mut r_188: Tstrata_types_Result_435492ef;
x_11 = k_strata_kernel_segment_flow_hop_of_a94543e6(cp_10.f_4.clone());
t_13 = cp_12.f_0.f_5.clone();
{ let __nm_s = t_13.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_16 = __nm_cc3da4e6786e142aa();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_14: Tstd_Map_2d8a65c3;
let mut t_15: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
v_14 = __f0.clone();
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
let mut t_18: Tstrata_types_AutomationExceptionReason;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_AutomationDecline;
let mut t_24: Tstrata_types_Effect;
let mut t_25: Tstd_Option_2353a9db;
t_18 = __nm_cb12bb982467711d1();
t_19 = a0.f_3.f_0.clone();
t_20 = __nm_cat(t_19, &*{" does not exist"});
t_21 = __nm_cat(__nm_t46d131d99258791c(), &*{t_20});
t_22 = k_strata_kernel_segment_flow_detail_6221d682(t_21);
t_23 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_18, f_5: t_22 };
t_24 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_23)) };
t_25 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_24)) };
r_187 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_25)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
let mut v_26: Tstrata_types_AutomationDef;
v_26 = __f0;
r_187 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o1(v_26, cp_12, cp_30, x_6, cp_17, cp_10, a0, x_11, t_13);
}
_ => {
__nm_trap();
}
}
}
r_188 = r_187;
return r_188;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o1(mut v_26: Tstrata_types_AutomationDef, mut cp_12: Tstrata_kernel_rules_Lookup, mut cp_30: Tstd_Option_f8e46209, mut x_6: Tstrata_types_Timestamp, mut cp_17: u64, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut a0: Tstrata_types_TriggerDef, mut x_11: u32, mut t_13: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut r_186: Tstrata_types_Result_435492ef;
let mut r_187: Tstrata_types_Result_435492ef;
{ let __nm_s = v_26.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_186 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o2(v_26, cp_12, cp_30, x_6, cp_17, cp_10, a0, x_11, t_13);
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
let mut v_176: Tstrata_types_RoleId;
let mut t_177: Tstrata_types_AutomationExceptionReason;
let mut t_178: Arc<String>;
let mut t_179: Arc<String>;
let mut t_180: Arc<String>;
let mut t_181: Arc<String>;
let mut t_182: Arc<String>;
let mut t_183: Tstrata_types_AutomationDecline;
let mut t_184: Tstrata_types_Effect;
let mut t_185: Tstd_Option_2353a9db;
v_176 = __f0.clone();
t_177 = __nm_c163a6b78e20ccb53();
t_178 = v_26.f_0.f_0;
t_179 = __nm_cat(__nm_t5ce815966d03cba7(), &*{v_176.f_0});
t_180 = __nm_cat(t_178, &*{t_179});
t_181 = __nm_cat(__nm_t46d131d99258791c(), &*{t_180});
t_182 = k_strata_kernel_segment_flow_detail_6221d682(t_181);
t_183 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_177, f_5: t_182 };
t_184 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_183)) };
t_185 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_184)) };
r_186 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_185)) };
}
_ => {
__nm_trap();
}
}
}
r_187 = r_186;
return r_187;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o2(mut v_26: Tstrata_types_AutomationDef, mut cp_12: Tstrata_kernel_rules_Lookup, mut cp_30: Tstd_Option_f8e46209, mut x_6: Tstrata_types_Timestamp, mut cp_17: u64, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut a0: Tstrata_types_TriggerDef, mut x_11: u32, mut t_13: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_27: Tstrata_types_PrincipalId;
let mut x_28: Tstrata_types_Principal;
let mut x_29: Tstd_Set_a4e5261e;
let mut r_175: Tstrata_types_Result_435492ef;
let mut r_186: Tstrata_types_Result_435492ef;
t_27 = k_strata_kernel_automation_automation_prin_d898dc0a(v_26.f_0.clone());
x_28 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_27)) };
x_29 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_12.f_0.clone(), x_28.clone());
{ let __nm_s = cp_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_175 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_31: Tstrata_types_Record;
v_31 = __f0;
r_175 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o3(cp_12, x_28, v_31, x_6, cp_17, cp_10, x_29, a0, x_11, v_26, t_13);
}
_ => {
__nm_trap();
}
}
}
r_186 = r_175;
return r_186;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o3(mut cp_12: Tstrata_kernel_rules_Lookup, mut x_28: Tstrata_types_Principal, mut v_31: Tstrata_types_Record, mut x_6: Tstrata_types_Timestamp, mut cp_17: u64, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut x_29: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TriggerDef, mut x_11: u32, mut v_26: Tstrata_types_AutomationDef, mut t_13: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_32: Tstrata_types_Result_c4a3b3f7;
let mut r_174: Tstrata_types_Result_435492ef;
let mut r_175: Tstrata_types_Result_435492ef;
t_32 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_12.clone(), x_28.clone(), v_31, x_6.clone());
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_33: u8;
v_33 = __f0;
r_174 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o4(v_33, cp_17, cp_10, cp_12, x_6, x_28, x_29, a0, x_11, v_26, t_13);
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_173: Tstrata_types_DomainError;
v_173 = __f0;
r_174 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_173)) };
}
_ => {
__nm_trap();
}
}
}
r_175 = r_174;
return r_175;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o4(mut v_33: u8, mut cp_17: u64, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut cp_12: Tstrata_kernel_rules_Lookup, mut x_6: Tstrata_types_Timestamp, mut x_28: Tstrata_types_Principal, mut x_29: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TriggerDef, mut x_11: u32, mut v_26: Tstrata_types_AutomationDef, mut t_13: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_34: u8;
let mut r_172: Tstrata_types_Result_435492ef;
let mut r_174: Tstrata_types_Result_435492ef;
t_34 = ((v_33) ^ (1u8));
if (t_34) != 0 {
r_172 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
} else {
r_172 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o5(cp_17, cp_10, cp_12, x_6, x_28, x_29, a0, x_11, v_26, t_13);
}
r_174 = r_172;
return r_174;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o5(mut cp_17: u64, mut cp_10: Tstrata_kernel_segments_SegmentEvent, mut cp_12: Tstrata_kernel_rules_Lookup, mut x_6: Tstrata_types_Timestamp, mut x_28: Tstrata_types_Principal, mut x_29: Tstd_Set_a4e5261e, mut a0: Tstrata_types_TriggerDef, mut x_11: u32, mut v_26: Tstrata_types_AutomationDef, mut t_13: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut x_35: Tstd_Map_7ba94ddd;
let mut t_36: Tstd_Option_f8e46209;
let mut t_37: Tstd_Option_f8e46209;
let mut t_38: Tstd_Option_f8e46209;
let mut t_39: Tstd_Option_af2ab5ca;
let mut x_40: Tstrata_kernel_expr_Env;
let mut r_171: Tstrata_types_Result_435492ef;
let mut r_172: Tstrata_types_Result_435492ef;
x_35 = k_strata_kernel_segment_flow_event_params_b6b1d694_u(cp_17, cp_10);
t_36 = __nm_c2ad431bdd3230290();
t_37 = __nm_c2ad431bdd3230290();
t_38 = __nm_c2ad431bdd3230290();
t_39 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(cp_12)) };
x_40 = Tstrata_kernel_expr_Env { f_0: t_36, f_1: t_37, f_2: t_38, f_3: x_35.clone(), f_4: x_6, f_5: x_28, f_6: x_29, f_7: t_39 };
{ let __nm_s = a0.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_171 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o6(x_11, a0, cp_17, v_26, t_13, x_35, x_40);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_97: Tstrata_types_Expr;
v_97 = __f0.clone();
r_171 = k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o7(v_97, x_40, x_11, a0, cp_17, v_26, t_13, x_35);
}
_ => {
__nm_trap();
}
}
}
r_172 = r_171;
return r_172;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o6(mut x_11: u32, mut a0: Tstrata_types_TriggerDef, mut cp_17: u64, mut v_26: Tstrata_types_AutomationDef, mut t_13: Tstrata_types_TenantSchema, mut x_35: Tstd_Map_7ba94ddd, mut x_40: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_435492ef {
let mut t_41: u32;
let mut t_42: u8;
let mut r_96: Tstrata_types_Result_435492ef;
let mut r_171: Tstrata_types_Result_435492ef;
t_41 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_42 = (((x_11) > (t_41)) as u8);
if (t_42) != 0 {
let mut t_43: Tstrata_types_AutomationExceptionReason;
let mut t_44: Big;
let mut t_45: Arc<String>;
let mut t_46: u32;
let mut t_47: Big;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Tstrata_types_AutomationDecline;
let mut t_54: Tstrata_types_Effect;
let mut t_55: Tstd_Option_2353a9db;
t_43 = __nm_c40602d38fba5fd40();
t_44 = __nm_bofu(((x_11) as u128));
t_45 = __nm_bdec(t_44);
t_46 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_47 = __nm_bofu(((t_46) as u128));
t_48 = __nm_bdec(t_47);
t_49 = __nm_cat(__nm_t021579a5fcdf6514(), &*{t_48});
t_50 = __nm_cat(t_45, &*{t_49});
t_51 = __nm_cat(__nm_td35ca1217b241986(), &*{t_50});
t_52 = k_strata_kernel_segment_flow_detail_6221d682(t_51);
t_53 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_43, f_5: t_52 };
t_54 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_53)) };
t_55 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_54)) };
r_96 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_55)) };
} else {
let mut r_95: Tstrata_types_Result_435492ef;
{ let __nm_s = v_26.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_56: Tstrata_types_PrincipalId;
let mut t_57: Tstd_Option_ac72a09a;
let mut t_58: Tstrata_types_AutomationStart;
let mut t_59: Tstrata_types_Effect;
let mut t_60: Tstd_Option_2353a9db;
t_56 = k_strata_kernel_automation_automation_prin_d898dc0a(v_26.f_0.clone());
t_57 = __nm_ce976b50b3a22bcf2();
t_58 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_26.f_0, f_2: cp_17, f_3: x_11, f_4: t_56, f_5: v_26.f_6, f_6: t_13.f_0, f_7: t_57, f_8: x_35 };
t_59 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_58)) };
t_60 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_59)) };
r_95 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_60)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_61: Tstrata_types_Expr;
let mut t_62: Tstrata_types_Result_862bda5f;
let mut r_94: Tstrata_types_Result_435492ef;
v_61 = __f0;
t_62 = k_strata_kernel_expr_eval_1a19cd7b_u(v_61.clone(), x_40.clone());
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_63: Tstrata_types_Value;
let mut t_64: u8;
let mut r_80: Tstrata_types_Result_435492ef;
v_63 = __f0;
t_64 = k_strata_kernel_types_Value_is_null_1f043704(v_63.clone());
if (t_64) != 0 {
let mut t_65: Tstrata_types_AutomationExceptionReason;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstrata_types_AutomationDecline;
let mut t_71: Tstrata_types_Effect;
let mut t_72: Tstd_Option_2353a9db;
t_65 = __nm_c3c794c12b1b98a12();
t_66 = v_26.f_0.f_0;
t_67 = __nm_cat(t_66, &*{" is null"});
t_68 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_67});
t_69 = k_strata_kernel_segment_flow_detail_6221d682(t_68);
t_70 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_65, f_5: t_69 };
t_71 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_70)) };
t_72 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_71)) };
r_80 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_72)) };
} else {
let mut t_73: Tstrata_types_PrincipalId;
let mut t_74: Tstrata_types_Json;
let mut t_75: Arc<String>;
let mut t_76: Tstd_Option_ac72a09a;
let mut t_77: Tstrata_types_AutomationStart;
let mut t_78: Tstrata_types_Effect;
let mut t_79: Tstd_Option_2353a9db;
t_73 = k_strata_kernel_automation_automation_prin_d898dc0a(v_26.f_0.clone());
t_74 = k_strata_kernel_json_types_Value_9f8198f0(v_63);
t_75 = k_strata_kernel_canon_hash_of_d98d0076(t_74);
t_76 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_75)) };
t_77 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_26.f_0, f_2: cp_17, f_3: x_11, f_4: t_73, f_5: v_26.f_6, f_6: t_13.f_0, f_7: t_76, f_8: x_35 };
t_78 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_77)) };
t_79 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_78)) };
r_80 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_79)) };
}
r_94 = r_80;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut t_82: Tstd_Option_d7d56b19;
let mut r_93: Tstrata_types_Result_435492ef;
t_82 = k_strata_kernel_expr_missing_d44c9965_u(v_61, x_40);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_83: Tstrata_types_AutomationExceptionReason;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Tstrata_types_AutomationDecline;
let mut t_89: Tstrata_types_Effect;
let mut t_90: Tstd_Option_2353a9db;
t_83 = __nm_c3c794c12b1b98a12();
t_84 = v_26.f_0.f_0;
t_85 = __nm_cat(t_84, &*{" cannot be evaluated"});
t_86 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_85});
t_87 = k_strata_kernel_segment_flow_detail_6221d682(t_86);
t_88 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_83, f_5: t_87 };
t_89 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_88)) };
t_90 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_89)) };
r_93 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_90)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_91: Tstrata_types_StateNeed;
let mut t_92: Tstrata_types_DomainError;
v_91 = __f0;
t_92 = k_strata_kernel_rules_insufficient_f1fa08ec(v_91);
r_93 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_92)) };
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
r_95 = r_94;
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
}
r_171 = r_96;
return r_171;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_l_4_o7(mut v_97: Tstrata_types_Expr, mut x_40: Tstrata_kernel_expr_Env, mut x_11: u32, mut a0: Tstrata_types_TriggerDef, mut cp_17: u64, mut v_26: Tstrata_types_AutomationDef, mut t_13: Tstrata_types_TenantSchema, mut x_35: Tstd_Map_7ba94ddd) -> Tstrata_types_Result_435492ef {
let mut t_98: Tstrata_types_Result_f9bc265d;
let mut r_170: Tstrata_types_Result_435492ef;
let mut r_171: Tstrata_types_Result_435492ef;
t_98 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_97.clone(), x_40.clone());
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_99: u8;
let mut r_156: Tstrata_types_Result_435492ef;
v_99 = __f0;
if (v_99) != 0 {
let mut t_100: u32;
let mut t_101: u8;
let mut r_155: Tstrata_types_Result_435492ef;
t_100 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_101 = (((x_11) > (t_100)) as u8);
if (t_101) != 0 {
let mut t_102: Tstrata_types_AutomationExceptionReason;
let mut t_103: Big;
let mut t_104: Arc<String>;
let mut t_105: u32;
let mut t_106: Big;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Tstrata_types_AutomationDecline;
let mut t_113: Tstrata_types_Effect;
let mut t_114: Tstd_Option_2353a9db;
t_102 = __nm_c40602d38fba5fd40();
t_103 = __nm_bofu(((x_11) as u128));
t_104 = __nm_bdec(t_103);
t_105 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_106 = __nm_bofu(((t_105) as u128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(__nm_t021579a5fcdf6514(), &*{t_107});
t_109 = __nm_cat(t_104, &*{t_108});
t_110 = __nm_cat(__nm_td35ca1217b241986(), &*{t_109});
t_111 = k_strata_kernel_segment_flow_detail_6221d682(t_110);
t_112 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_102, f_5: t_111 };
t_113 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_112)) };
t_114 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_113)) };
r_155 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_114)) };
} else {
let mut r_154: Tstrata_types_Result_435492ef;
{ let __nm_s = v_26.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_115: Tstrata_types_PrincipalId;
let mut t_116: Tstd_Option_ac72a09a;
let mut t_117: Tstrata_types_AutomationStart;
let mut t_118: Tstrata_types_Effect;
let mut t_119: Tstd_Option_2353a9db;
t_115 = k_strata_kernel_automation_automation_prin_d898dc0a(v_26.f_0.clone());
t_116 = __nm_ce976b50b3a22bcf2();
t_117 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_26.f_0, f_2: cp_17, f_3: x_11, f_4: t_115, f_5: v_26.f_6, f_6: t_13.f_0, f_7: t_116, f_8: x_35 };
t_118 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_117)) };
t_119 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_118)) };
r_154 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_119)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_120: Tstrata_types_Expr;
let mut t_121: Tstrata_types_Result_862bda5f;
let mut r_153: Tstrata_types_Result_435492ef;
v_120 = __f0;
t_121 = k_strata_kernel_expr_eval_1a19cd7b_u(v_120.clone(), x_40.clone());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_122: Tstrata_types_Value;
let mut t_123: u8;
let mut r_139: Tstrata_types_Result_435492ef;
v_122 = __f0;
t_123 = k_strata_kernel_types_Value_is_null_1f043704(v_122.clone());
if (t_123) != 0 {
let mut t_124: Tstrata_types_AutomationExceptionReason;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Tstrata_types_AutomationDecline;
let mut t_130: Tstrata_types_Effect;
let mut t_131: Tstd_Option_2353a9db;
t_124 = __nm_c3c794c12b1b98a12();
t_125 = v_26.f_0.f_0;
t_126 = __nm_cat(t_125, &*{" is null"});
t_127 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_126});
t_128 = k_strata_kernel_segment_flow_detail_6221d682(t_127);
t_129 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_124, f_5: t_128 };
t_130 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_129)) };
t_131 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_130)) };
r_139 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_131)) };
} else {
let mut t_132: Tstrata_types_PrincipalId;
let mut t_133: Tstrata_types_Json;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Option_ac72a09a;
let mut t_136: Tstrata_types_AutomationStart;
let mut t_137: Tstrata_types_Effect;
let mut t_138: Tstd_Option_2353a9db;
t_132 = k_strata_kernel_automation_automation_prin_d898dc0a(v_26.f_0.clone());
t_133 = k_strata_kernel_json_types_Value_9f8198f0(v_122);
t_134 = k_strata_kernel_canon_hash_of_d98d0076(t_133);
t_135 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_134)) };
t_136 = Tstrata_types_AutomationStart { f_0: a0.f_0, f_1: v_26.f_0, f_2: cp_17, f_3: x_11, f_4: t_132, f_5: v_26.f_6, f_6: t_13.f_0, f_7: t_135, f_8: x_35 };
t_137 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_136)) };
t_138 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_137)) };
r_139 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_138)) };
}
r_153 = r_139;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut t_141: Tstd_Option_d7d56b19;
let mut r_152: Tstrata_types_Result_435492ef;
t_141 = k_strata_kernel_expr_missing_d44c9965_u(v_120, x_40);
{ let __nm_s = t_141;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_142: Tstrata_types_AutomationExceptionReason;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Arc<String>;
let mut t_146: Arc<String>;
let mut t_147: Tstrata_types_AutomationDecline;
let mut t_148: Tstrata_types_Effect;
let mut t_149: Tstd_Option_2353a9db;
t_142 = __nm_c3c794c12b1b98a12();
t_143 = v_26.f_0.f_0;
t_144 = __nm_cat(t_143, &*{" cannot be evaluated"});
t_145 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_144});
t_146 = k_strata_kernel_segment_flow_detail_6221d682(t_145);
t_147 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_142, f_5: t_146 };
t_148 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_147)) };
t_149 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_148)) };
r_152 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_149)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_150: Tstrata_types_StateNeed;
let mut t_151: Tstrata_types_DomainError;
v_150 = __f0;
t_151 = k_strata_kernel_rules_insufficient_f1fa08ec(v_150);
r_152 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_151)) };
}
_ => {
__nm_trap();
}
}
}
r_153 = r_152;
}
_ => {
__nm_trap();
}
}
}
r_154 = r_153;
}
_ => {
__nm_trap();
}
}
}
r_155 = r_154;
}
r_156 = r_155;
} else {
r_156 = k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac();
}
r_170 = r_156;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut t_158: Tstd_Option_d7d56b19;
let mut r_169: Tstrata_types_Result_435492ef;
t_158 = k_strata_kernel_expr_missing_d44c9965_u(v_97, x_40);
{ let __nm_s = t_158;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_159: Tstrata_types_AutomationExceptionReason;
let mut t_160: Arc<String>;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Arc<String>;
let mut t_164: Tstrata_types_AutomationDecline;
let mut t_165: Tstrata_types_Effect;
let mut t_166: Tstd_Option_2353a9db;
t_159 = __nm_c3c794c12b1b98a12();
t_160 = a0.f_0.f_0.clone();
t_161 = __nm_cat(t_160, &*{" cannot be evaluated"});
t_162 = __nm_cat(__nm_ta1fe67af7c60290e(), &*{t_161});
t_163 = k_strata_kernel_segment_flow_detail_6221d682(t_162);
t_164 = Tstrata_types_AutomationDecline { f_0: a0.f_0, f_1: a0.f_3, f_2: cp_17, f_3: x_11, f_4: t_159, f_5: t_163 };
t_165 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_164)) };
t_166 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_165)) };
r_169 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_166)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_167: Tstrata_types_StateNeed;
let mut t_168: Tstrata_types_DomainError;
v_167 = __f0;
t_168 = k_strata_kernel_rules_insufficient_f1fa08ec(v_167);
r_169 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_168)) };
}
_ => {
__nm_trap();
}
}
}
r_170 = r_169;
}
_ => {
__nm_trap();
}
}
}
r_171 = r_170;
return r_171;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_types_Context, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a4: Tstd_Option_f8e46209, mut a5: Tstrata_types_TriggerDef) -> Tstrata_types_Result_435492ef {
let mut x_0: Tstrata_types_Timestamp;
let mut r_2: u8;
let mut x_3: u8;
let mut r_178: Tstrata_types_Result_435492ef;
x_0 = a1.f_3;
{ let __nm_s = a5.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_2 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_1: u8;
v_1 = __f0.clone();
r_2 = v_1;
}
_ => {
__nm_trap();
}
}
}
x_3 = r_2;
if (x_3) != 0 {
r_178 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
} else {
r_178 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o0(a3, a0, a5, a2, a4, x_0);
}
return r_178;
}

fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723__nm_init() -> Tstrata_types_Result_435492ef {
let mut t_0: Tstd_Option_2353a9db;
t_0 = __nm_c103f46c21149a0bd();
return Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_0)) };
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723() -> Tstrata_types_Result_435492ef { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723, k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723__nm_init)) }

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o0(mut a3: Tstrata_kernel_segments_SegmentEvent, mut a0: Tstrata_kernel_rules_Lookup, mut a5: Tstrata_types_TriggerDef, mut a2: u64, mut a4: Tstd_Option_f8e46209, mut x_0: Tstrata_types_Timestamp) -> Tstrata_types_Result_435492ef {
let mut x_4: u32;
let mut t_5: Tstrata_types_TenantSchema;
let mut r_8: Tstd_Option_83b42bd5;
let mut r_177: Tstrata_types_Result_435492ef;
let mut r_178: Tstrata_types_Result_435492ef;
x_4 = k_strata_kernel_segment_flow_hop_of_a94543e6(a3.f_4.clone());
t_5 = a0.f_0.f_5.clone();
{ let __nm_s = t_5.f_11.clone();
match &*__nm_s.v {
__nm_Tstd_Option_cd1e9084::C0 => {
r_8 = __nm_cc3da4e6786e142aa();
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_6: Tstd_Map_2d8a65c3;
let mut t_7: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
v_6 = __f0.clone();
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
let mut t_9: Tstrata_types_AutomationExceptionReason;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_AutomationDecline;
let mut t_15: Tstrata_types_Effect;
let mut t_16: Tstd_Option_2353a9db;
t_9 = __nm_cb12bb982467711d1();
t_10 = a5.f_3.f_0.clone();
t_11 = __nm_cat(t_10, &*{" does not exist"});
t_12 = __nm_cat(__nm_t46d131d99258791c(), &*{t_11});
t_13 = k_strata_kernel_segment_flow_detail_6221d682(t_12);
t_14 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_9, f_5: t_13 };
t_15 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_14)) };
t_16 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_15)) };
r_177 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_16)) };
}
__nm_Tstd_Option_83b42bd5::C1(__f0) => {
let mut v_17: Tstrata_types_AutomationDef;
v_17 = __f0;
r_177 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o1(v_17, a0, a4, x_0, a2, a3, a5, x_4, t_5);
}
_ => {
__nm_trap();
}
}
}
r_178 = r_177;
return r_178;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o1(mut v_17: Tstrata_types_AutomationDef, mut a0: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Option_f8e46209, mut x_0: Tstrata_types_Timestamp, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a5: Tstrata_types_TriggerDef, mut x_4: u32, mut t_5: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut r_176: Tstrata_types_Result_435492ef;
let mut r_177: Tstrata_types_Result_435492ef;
{ let __nm_s = v_17.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
r_176 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o2(v_17, a0, a4, x_0, a2, a3, a5, x_4, t_5);
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
let mut v_166: Tstrata_types_RoleId;
let mut t_167: Tstrata_types_AutomationExceptionReason;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Arc<String>;
let mut t_172: Arc<String>;
let mut t_173: Tstrata_types_AutomationDecline;
let mut t_174: Tstrata_types_Effect;
let mut t_175: Tstd_Option_2353a9db;
v_166 = __f0.clone();
t_167 = __nm_c163a6b78e20ccb53();
t_168 = v_17.f_0.f_0;
t_169 = __nm_cat(__nm_t5ce815966d03cba7(), &*{v_166.f_0});
t_170 = __nm_cat(t_168, &*{t_169});
t_171 = __nm_cat(__nm_t46d131d99258791c(), &*{t_170});
t_172 = k_strata_kernel_segment_flow_detail_6221d682(t_171);
t_173 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_167, f_5: t_172 };
t_174 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_173)) };
t_175 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_174)) };
r_176 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_175)) };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_176;
return r_177;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o2(mut v_17: Tstrata_types_AutomationDef, mut a0: Tstrata_kernel_rules_Lookup, mut a4: Tstd_Option_f8e46209, mut x_0: Tstrata_types_Timestamp, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a5: Tstrata_types_TriggerDef, mut x_4: u32, mut t_5: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_18: Tstrata_types_PrincipalId;
let mut x_19: Tstrata_types_Principal;
let mut x_20: Tstd_Set_a4e5261e;
let mut r_165: Tstrata_types_Result_435492ef;
let mut r_176: Tstrata_types_Result_435492ef;
t_18 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
x_19 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(t_18)) };
x_20 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), x_19.clone());
{ let __nm_s = a4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_165 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_21: Tstrata_types_Record;
v_21 = __f0;
r_165 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o3(a0, x_19, v_21, x_0, a2, a3, x_20, a5, x_4, v_17, t_5);
}
_ => {
__nm_trap();
}
}
}
r_176 = r_165;
return r_176;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o3(mut a0: Tstrata_kernel_rules_Lookup, mut x_19: Tstrata_types_Principal, mut v_21: Tstrata_types_Record, mut x_0: Tstrata_types_Timestamp, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut x_20: Tstd_Set_a4e5261e, mut a5: Tstrata_types_TriggerDef, mut x_4: u32, mut v_17: Tstrata_types_AutomationDef, mut t_5: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_22: Tstrata_types_Result_c4a3b3f7;
let mut r_164: Tstrata_types_Result_435492ef;
let mut r_165: Tstrata_types_Result_435492ef;
t_22 = k_strata_kernel_read_visible_in_a16c2a52_u(a0.clone(), x_19.clone(), v_21, x_0.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_23: u8;
v_23 = __f0;
r_164 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o4(v_23, a2, a3, a0, x_0, x_19, x_20, a5, x_4, v_17, t_5);
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_163: Tstrata_types_DomainError;
v_163 = __f0;
r_164 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(v_163)) };
}
_ => {
__nm_trap();
}
}
}
r_165 = r_164;
return r_165;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o4(mut v_23: u8, mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp, mut x_19: Tstrata_types_Principal, mut x_20: Tstd_Set_a4e5261e, mut a5: Tstrata_types_TriggerDef, mut x_4: u32, mut v_17: Tstrata_types_AutomationDef, mut t_5: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut t_24: u8;
let mut r_162: Tstrata_types_Result_435492ef;
let mut r_164: Tstrata_types_Result_435492ef;
t_24 = ((v_23) ^ (1u8));
if (t_24) != 0 {
r_162 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
} else {
r_162 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o5(a2, a3, a0, x_0, x_19, x_20, a5, x_4, v_17, t_5);
}
r_164 = r_162;
return r_164;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o5(mut a2: u64, mut a3: Tstrata_kernel_segments_SegmentEvent, mut a0: Tstrata_kernel_rules_Lookup, mut x_0: Tstrata_types_Timestamp, mut x_19: Tstrata_types_Principal, mut x_20: Tstd_Set_a4e5261e, mut a5: Tstrata_types_TriggerDef, mut x_4: u32, mut v_17: Tstrata_types_AutomationDef, mut t_5: Tstrata_types_TenantSchema) -> Tstrata_types_Result_435492ef {
let mut x_25: Tstd_Map_7ba94ddd;
let mut t_26: Tstd_Option_f8e46209;
let mut t_27: Tstd_Option_f8e46209;
let mut t_28: Tstd_Option_f8e46209;
let mut t_29: Tstd_Option_af2ab5ca;
let mut x_30: Tstrata_kernel_expr_Env;
let mut r_161: Tstrata_types_Result_435492ef;
let mut r_162: Tstrata_types_Result_435492ef;
x_25 = k_strata_kernel_segment_flow_event_params_b6b1d694_u(a2, a3);
t_26 = __nm_c2ad431bdd3230290();
t_27 = __nm_c2ad431bdd3230290();
t_28 = __nm_c2ad431bdd3230290();
t_29 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C1(a0)) };
x_30 = Tstrata_kernel_expr_Env { f_0: t_26, f_1: t_27, f_2: t_28, f_3: x_25.clone(), f_4: x_0, f_5: x_19, f_6: x_20, f_7: t_29 };
{ let __nm_s = a5.f_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_161 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o6(x_4, a5, a2, v_17, t_5, x_25, x_30);
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_87: Tstrata_types_Expr;
v_87 = __f0.clone();
r_161 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_o7(v_87, x_30, x_4, a5, a2, v_17, t_5, x_25);
}
_ => {
__nm_trap();
}
}
}
r_162 = r_161;
return r_162;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o6(mut x_4: u32, mut a5: Tstrata_types_TriggerDef, mut a2: u64, mut v_17: Tstrata_types_AutomationDef, mut t_5: Tstrata_types_TenantSchema, mut x_25: Tstd_Map_7ba94ddd, mut x_30: Tstrata_kernel_expr_Env) -> Tstrata_types_Result_435492ef {
let mut t_31: u32;
let mut t_32: u8;
let mut r_86: Tstrata_types_Result_435492ef;
let mut r_161: Tstrata_types_Result_435492ef;
t_31 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_32 = (((x_4) > (t_31)) as u8);
if (t_32) != 0 {
let mut t_33: Tstrata_types_AutomationExceptionReason;
let mut t_34: Big;
let mut t_35: Arc<String>;
let mut t_36: u32;
let mut t_37: Big;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_AutomationDecline;
let mut t_44: Tstrata_types_Effect;
let mut t_45: Tstd_Option_2353a9db;
t_33 = __nm_c40602d38fba5fd40();
t_34 = __nm_bofu(((x_4) as u128));
t_35 = __nm_bdec(t_34);
t_36 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_37 = __nm_bofu(((t_36) as u128));
t_38 = __nm_bdec(t_37);
t_39 = __nm_cat(__nm_t021579a5fcdf6514(), &*{t_38});
t_40 = __nm_cat(t_35, &*{t_39});
t_41 = __nm_cat(__nm_td35ca1217b241986(), &*{t_40});
t_42 = k_strata_kernel_segment_flow_detail_6221d682(t_41);
t_43 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_33, f_5: t_42 };
t_44 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_43)) };
t_45 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_44)) };
r_86 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_45)) };
} else {
let mut r_85: Tstrata_types_Result_435492ef;
{ let __nm_s = v_17.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_46: Tstrata_types_PrincipalId;
let mut t_47: Tstd_Option_ac72a09a;
let mut t_48: Tstrata_types_AutomationStart;
let mut t_49: Tstrata_types_Effect;
let mut t_50: Tstd_Option_2353a9db;
t_46 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_47 = __nm_ce976b50b3a22bcf2();
t_48 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a2, f_3: x_4, f_4: t_46, f_5: v_17.f_6, f_6: t_5.f_0, f_7: t_47, f_8: x_25 };
t_49 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_48)) };
t_50 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_49)) };
r_85 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_50)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_51: Tstrata_types_Expr;
let mut t_52: Tstrata_types_Result_862bda5f;
let mut r_84: Tstrata_types_Result_435492ef;
v_51 = __f0;
t_52 = k_strata_kernel_expr_eval_1a19cd7b_u(v_51.clone(), x_30.clone());
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_53: Tstrata_types_Value;
let mut t_54: u8;
let mut r_70: Tstrata_types_Result_435492ef;
v_53 = __f0;
t_54 = k_strata_kernel_types_Value_is_null_1f043704(v_53.clone());
if (t_54) != 0 {
let mut t_55: Tstrata_types_AutomationExceptionReason;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Tstrata_types_AutomationDecline;
let mut t_61: Tstrata_types_Effect;
let mut t_62: Tstd_Option_2353a9db;
t_55 = __nm_c3c794c12b1b98a12();
t_56 = v_17.f_0.f_0;
t_57 = __nm_cat(t_56, &*{" is null"});
t_58 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_57});
t_59 = k_strata_kernel_segment_flow_detail_6221d682(t_58);
t_60 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_55, f_5: t_59 };
t_61 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_60)) };
t_62 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_61)) };
r_70 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_62)) };
} else {
let mut t_63: Tstrata_types_PrincipalId;
let mut t_64: Tstrata_types_Json;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Option_ac72a09a;
let mut t_67: Tstrata_types_AutomationStart;
let mut t_68: Tstrata_types_Effect;
let mut t_69: Tstd_Option_2353a9db;
t_63 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_64 = k_strata_kernel_json_types_Value_9f8198f0(v_53);
t_65 = k_strata_kernel_canon_hash_of_d98d0076(t_64);
t_66 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_65)) };
t_67 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a2, f_3: x_4, f_4: t_63, f_5: v_17.f_6, f_6: t_5.f_0, f_7: t_66, f_8: x_25 };
t_68 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_67)) };
t_69 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_68)) };
r_70 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_69)) };
}
r_84 = r_70;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut t_72: Tstd_Option_d7d56b19;
let mut r_83: Tstrata_types_Result_435492ef;
t_72 = k_strata_kernel_expr_missing_d44c9965_u(v_51, x_30);
{ let __nm_s = t_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_73: Tstrata_types_AutomationExceptionReason;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Tstrata_types_AutomationDecline;
let mut t_79: Tstrata_types_Effect;
let mut t_80: Tstd_Option_2353a9db;
t_73 = __nm_c3c794c12b1b98a12();
t_74 = v_17.f_0.f_0;
t_75 = __nm_cat(t_74, &*{" cannot be evaluated"});
t_76 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_75});
t_77 = k_strata_kernel_segment_flow_detail_6221d682(t_76);
t_78 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_73, f_5: t_77 };
t_79 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_78)) };
t_80 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_79)) };
r_83 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_80)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_81: Tstrata_types_StateNeed;
let mut t_82: Tstrata_types_DomainError;
v_81 = __f0;
t_82 = k_strata_kernel_rules_insufficient_f1fa08ec(v_81);
r_83 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_84 = r_83;
}
_ => {
__nm_trap();
}
}
}
r_85 = r_84;
}
_ => {
__nm_trap();
}
}
}
r_86 = r_85;
}
r_161 = r_86;
return r_161;
}

pub fn k_strata_kernel_segment_flow_decide_abdfcfdf_u_o7(mut v_87: Tstrata_types_Expr, mut x_30: Tstrata_kernel_expr_Env, mut x_4: u32, mut a5: Tstrata_types_TriggerDef, mut a2: u64, mut v_17: Tstrata_types_AutomationDef, mut t_5: Tstrata_types_TenantSchema, mut x_25: Tstd_Map_7ba94ddd) -> Tstrata_types_Result_435492ef {
let mut t_88: Tstrata_types_Result_f9bc265d;
let mut r_160: Tstrata_types_Result_435492ef;
let mut r_161: Tstrata_types_Result_435492ef;
t_88 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_87.clone(), x_30.clone());
{ let __nm_s = t_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_89: u8;
let mut r_146: Tstrata_types_Result_435492ef;
v_89 = __f0;
if (v_89) != 0 {
let mut t_90: u32;
let mut t_91: u8;
let mut r_145: Tstrata_types_Result_435492ef;
t_90 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_91 = (((x_4) > (t_90)) as u8);
if (t_91) != 0 {
let mut t_92: Tstrata_types_AutomationExceptionReason;
let mut t_93: Big;
let mut t_94: Arc<String>;
let mut t_95: u32;
let mut t_96: Big;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_types_AutomationDecline;
let mut t_103: Tstrata_types_Effect;
let mut t_104: Tstd_Option_2353a9db;
t_92 = __nm_c40602d38fba5fd40();
t_93 = __nm_bofu(((x_4) as u128));
t_94 = __nm_bdec(t_93);
t_95 = k_strata_kernel_triggers_HOP_LIMIT_f7030fd7(0u8);
t_96 = __nm_bofu(((t_95) as u128));
t_97 = __nm_bdec(t_96);
t_98 = __nm_cat(__nm_t021579a5fcdf6514(), &*{t_97});
t_99 = __nm_cat(t_94, &*{t_98});
t_100 = __nm_cat(__nm_td35ca1217b241986(), &*{t_99});
t_101 = k_strata_kernel_segment_flow_detail_6221d682(t_100);
t_102 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_92, f_5: t_101 };
t_103 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_102)) };
t_104 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_103)) };
r_145 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_104)) };
} else {
let mut r_144: Tstrata_types_Result_435492ef;
{ let __nm_s = v_17.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
let mut t_105: Tstrata_types_PrincipalId;
let mut t_106: Tstd_Option_ac72a09a;
let mut t_107: Tstrata_types_AutomationStart;
let mut t_108: Tstrata_types_Effect;
let mut t_109: Tstd_Option_2353a9db;
t_105 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_106 = __nm_ce976b50b3a22bcf2();
t_107 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a2, f_3: x_4, f_4: t_105, f_5: v_17.f_6, f_6: t_5.f_0, f_7: t_106, f_8: x_25 };
t_108 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_107)) };
t_109 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_108)) };
r_144 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_109)) };
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_110: Tstrata_types_Expr;
let mut t_111: Tstrata_types_Result_862bda5f;
let mut r_143: Tstrata_types_Result_435492ef;
v_110 = __f0;
t_111 = k_strata_kernel_expr_eval_1a19cd7b_u(v_110.clone(), x_30.clone());
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_862bda5f::C0(__f0) => {
let mut v_112: Tstrata_types_Value;
let mut t_113: u8;
let mut r_129: Tstrata_types_Result_435492ef;
v_112 = __f0;
t_113 = k_strata_kernel_types_Value_is_null_1f043704(v_112.clone());
if (t_113) != 0 {
let mut t_114: Tstrata_types_AutomationExceptionReason;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Tstrata_types_AutomationDecline;
let mut t_120: Tstrata_types_Effect;
let mut t_121: Tstd_Option_2353a9db;
t_114 = __nm_c3c794c12b1b98a12();
t_115 = v_17.f_0.f_0;
t_116 = __nm_cat(t_115, &*{" is null"});
t_117 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_116});
t_118 = k_strata_kernel_segment_flow_detail_6221d682(t_117);
t_119 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_114, f_5: t_118 };
t_120 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_119)) };
t_121 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_120)) };
r_129 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_121)) };
} else {
let mut t_122: Tstrata_types_PrincipalId;
let mut t_123: Tstrata_types_Json;
let mut t_124: Arc<String>;
let mut t_125: Tstd_Option_ac72a09a;
let mut t_126: Tstrata_types_AutomationStart;
let mut t_127: Tstrata_types_Effect;
let mut t_128: Tstd_Option_2353a9db;
t_122 = k_strata_kernel_automation_automation_prin_d898dc0a(v_17.f_0.clone());
t_123 = k_strata_kernel_json_types_Value_9f8198f0(v_112);
t_124 = k_strata_kernel_canon_hash_of_d98d0076(t_123);
t_125 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_124)) };
t_126 = Tstrata_types_AutomationStart { f_0: a5.f_0, f_1: v_17.f_0, f_2: a2, f_3: x_4, f_4: t_122, f_5: v_17.f_6, f_6: t_5.f_0, f_7: t_125, f_8: x_25 };
t_127 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C2(t_126)) };
t_128 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_127)) };
r_129 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_128)) };
}
r_143 = r_129;
}
__nm_Tstrata_types_Result_862bda5f::C1(__f0) => {
let mut t_131: Tstd_Option_d7d56b19;
let mut r_142: Tstrata_types_Result_435492ef;
t_131 = k_strata_kernel_expr_missing_d44c9965_u(v_110, x_30);
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_132: Tstrata_types_AutomationExceptionReason;
let mut t_133: Arc<String>;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Tstrata_types_AutomationDecline;
let mut t_138: Tstrata_types_Effect;
let mut t_139: Tstd_Option_2353a9db;
t_132 = __nm_c3c794c12b1b98a12();
t_133 = v_17.f_0.f_0;
t_134 = __nm_cat(t_133, &*{" cannot be evaluated"});
t_135 = __nm_cat(__nm_tc6c71468e283e449(), &*{t_134});
t_136 = k_strata_kernel_segment_flow_detail_6221d682(t_135);
t_137 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_132, f_5: t_136 };
t_138 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_137)) };
t_139 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_138)) };
r_142 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_139)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_140: Tstrata_types_StateNeed;
let mut t_141: Tstrata_types_DomainError;
v_140 = __f0;
t_141 = k_strata_kernel_rules_insufficient_f1fa08ec(v_140);
r_142 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_141)) };
}
_ => {
__nm_trap();
}
}
}
r_143 = r_142;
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
r_145 = r_144;
}
r_146 = r_145;
} else {
r_146 = k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723();
}
r_160 = r_146;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
let mut t_148: Tstd_Option_d7d56b19;
let mut r_159: Tstrata_types_Result_435492ef;
t_148 = k_strata_kernel_expr_missing_d44c9965_u(v_87, x_30);
{ let __nm_s = t_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d7d56b19::C0 => {
let mut t_149: Tstrata_types_AutomationExceptionReason;
let mut t_150: Arc<String>;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Tstrata_types_AutomationDecline;
let mut t_155: Tstrata_types_Effect;
let mut t_156: Tstd_Option_2353a9db;
t_149 = __nm_c3c794c12b1b98a12();
t_150 = a5.f_0.f_0.clone();
t_151 = __nm_cat(t_150, &*{" cannot be evaluated"});
t_152 = __nm_cat(__nm_ta1fe67af7c60290e(), &*{t_151});
t_153 = k_strata_kernel_segment_flow_detail_6221d682(t_152);
t_154 = Tstrata_types_AutomationDecline { f_0: a5.f_0, f_1: a5.f_3, f_2: a2, f_3: x_4, f_4: t_149, f_5: t_153 };
t_155 = Tstrata_types_Effect { v: Arc::new(__nm_Tstrata_types_Effect::C3(t_154)) };
t_156 = Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C1(t_155)) };
r_159 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C0(t_156)) };
}
__nm_Tstd_Option_d7d56b19::C1(__f0) => {
let mut v_157: Tstrata_types_StateNeed;
let mut t_158: Tstrata_types_DomainError;
v_157 = __f0;
t_158 = k_strata_kernel_rules_insufficient_f1fa08ec(v_157);
r_159 = Tstrata_types_Result_435492ef { v: Arc::new(__nm_Tstrata_types_Result_435492ef::C1(t_158)) };
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
}
_ => {
__nm_trap();
}
}
}
r_161 = r_160;
return r_161;
}

pub fn k_strata_kernel_segment_flow_detail_6221d682(mut a0: Arc<String>) -> Arc<String> {
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_4: Arc<String>;
t_0 = k_std_str_char_len_96e96389(a0.clone());
t_1 = k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(0u8);
t_2 = __nm_ble(t_0, t_1);
if (t_2) != 0 {
r_4 = a0;
} else {
let mut t_3: Big;
t_3 = k_strata_kernel_segment_flow_MAX_DETAIL_af2bcc9a(0u8);
r_4 = k_std_str_prefix_chars_8554a0ae_u(a0, t_3);
}
return r_4;
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694(mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Tstd_Map_7ba94ddd { k_strata_kernel_segment_flow_event_params_b6b1d694_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd>) };
}

fn k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5__nm_init() -> Arc<Vec<Tstd_Tuple2_21f6e423>> {
return Arc::new(Vec::<Tstd_Tuple2_21f6e423>::new());
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5() -> Arc<Vec<Tstd_Tuple2_21f6e423>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5, k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5__nm_init)) }

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_l_0(mut cp_3: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_4: u8;
let mut r_5: i64;
let mut t_6: Tstrata_types_Value;
let mut t_7: Tstd_Tuple2_21f6e423;
let mut t_8: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_9: i64;
let mut t_10: Tstrata_types_Value;
let mut t_11: Tstd_Tuple2_21f6e423;
let mut t_12: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_13: u32;
let mut t_14: i64;
let mut t_15: Tstrata_types_Value;
let mut t_16: Tstd_Tuple2_21f6e423;
let mut t_17: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_18: Tstrata_types_PrincipalId;
let mut t_19: Tstrata_types_Value;
let mut t_20: Tstd_Tuple2_21f6e423;
let mut t_21: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_22: Tstrata_types_SegmentId;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_Value;
let mut t_25: Tstd_Tuple2_21f6e423;
let mut t_26: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_27: Tstrata_types_SegmentReason;
let mut r_28: Arc<String>;
let mut t_29: Tstrata_types_Value;
let mut t_30: Tstd_Tuple2_21f6e423;
let mut t_31: Arc<Vec<Tstd_Tuple2_21f6e423>>;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5();
t_4 = (((9223372036854775807u64) < (cp_3)) as u8);
if (t_4) != 0 {
r_5 = (9223372036854775807u64 as i64);
} else {
r_5 = ((cp_3) as i64);
}
t_6 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_5)) };
t_7 = Tstd_Tuple2_21f6e423 { f_0: __nm_t96f984919dbd5782(), f_1: t_6 };
t_8 = { let mut __t = t_2; let __v = t_7; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_9 = a0.f_1.f_0;
t_10 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_9)) };
t_11 = Tstd_Tuple2_21f6e423 { f_0: __nm_tc817a3adc1156a35(), f_1: t_10 };
t_12 = { let mut __t = t_8; let __v = t_11; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_13 = k_strata_kernel_segment_flow_hop_of_a94543e6(a0.f_4.clone());
t_14 = ((t_13) as i64);
t_15 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_14)) };
t_16 = Tstd_Tuple2_21f6e423 { f_0: __nm_t31c0f884b2fdd60b(), f_1: t_15 };
t_17 = { let mut __t = t_12; let __v = t_16; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_18 = a0.f_4.f_1.clone();
t_19 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_18.f_0)) };
t_20 = Tstd_Tuple2_21f6e423 { f_0: __nm_tacf0b59b6e907f81(), f_1: t_19 };
t_21 = { let mut __t = t_17; let __v = t_20; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_22 = a0.f_4.f_0.clone();
t_23 = t_22.f_0.f_0;
t_24 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_23)) };
t_25 = Tstd_Tuple2_21f6e423 { f_0: __nm_t0280cf22e7cc2887(), f_1: t_24 };
t_26 = { let mut __t = t_21; let __v = t_25; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_27 = a0.f_4.f_3;
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentReason::C0 => {
r_28 = __nm_t05591014fe49d888();
}
__nm_Tstrata_types_SegmentReason::C1 => {
r_28 = __nm_t707379f7567b82aa();
}
__nm_Tstrata_types_SegmentReason::C2 => {
r_28 = __nm_te1cb0eeed7e12968();
}
__nm_Tstrata_types_SegmentReason::C3 => {
r_28 = __nm_tb2f9799a699d43bc();
}
_ => {
__nm_trap();
}
}
}
t_29 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_28)) };
t_30 = Tstd_Tuple2_21f6e423 { f_0: __nm_t646173217113f18f(), f_1: t_29 };
t_31 = { let mut __t = t_26; let __v = t_30; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
return k_std_map_of_entries_2a251d8e_u(t_1, t_31);
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u(mut a0: u64, mut a1: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Map_7ba94ddd {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_2: u8;
let mut r_3: i64;
let mut t_4: Tstrata_types_Value;
let mut t_5: Tstd_Tuple2_21f6e423;
let mut t_6: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_7: i64;
let mut t_8: Tstrata_types_Value;
let mut t_9: Tstd_Tuple2_21f6e423;
let mut t_10: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_11: u32;
let mut t_12: i64;
let mut t_13: Tstrata_types_Value;
let mut t_14: Tstd_Tuple2_21f6e423;
let mut t_15: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_16: Tstrata_types_PrincipalId;
let mut t_17: Tstrata_types_Value;
let mut t_18: Tstd_Tuple2_21f6e423;
let mut t_19: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_20: Tstrata_types_SegmentId;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Value;
let mut t_23: Tstd_Tuple2_21f6e423;
let mut t_24: Arc<Vec<Tstd_Tuple2_21f6e423>>;
let mut t_25: Tstrata_types_SegmentReason;
let mut r_26: Arc<String>;
let mut t_27: Tstrata_types_Value;
let mut t_28: Tstd_Tuple2_21f6e423;
let mut t_29: Arc<Vec<Tstd_Tuple2_21f6e423>>;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af();
t_2 = (((9223372036854775807u64) < (a0)) as u8);
if (t_2) != 0 {
r_3 = (9223372036854775807u64 as i64);
} else {
r_3 = ((a0) as i64);
}
t_4 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(r_3)) };
t_5 = Tstd_Tuple2_21f6e423 { f_0: __nm_t96f984919dbd5782(), f_1: t_4 };
t_6 = { let mut __t = t_1; let __v = t_5; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_7 = a1.f_1.f_0;
t_8 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C4(t_7)) };
t_9 = Tstd_Tuple2_21f6e423 { f_0: __nm_tc817a3adc1156a35(), f_1: t_8 };
t_10 = { let mut __t = t_6; let __v = t_9; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_11 = k_strata_kernel_segment_flow_hop_of_a94543e6(a1.f_4.clone());
t_12 = ((t_11) as i64);
t_13 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C2(t_12)) };
t_14 = Tstd_Tuple2_21f6e423 { f_0: __nm_t31c0f884b2fdd60b(), f_1: t_13 };
t_15 = { let mut __t = t_10; let __v = t_14; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_16 = a1.f_4.f_1.clone();
t_17 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_16.f_0)) };
t_18 = Tstd_Tuple2_21f6e423 { f_0: __nm_tacf0b59b6e907f81(), f_1: t_17 };
t_19 = { let mut __t = t_15; let __v = t_18; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_20 = a1.f_4.f_0.clone();
t_21 = t_20.f_0.f_0;
t_22 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_21)) };
t_23 = Tstd_Tuple2_21f6e423 { f_0: __nm_t0280cf22e7cc2887(), f_1: t_22 };
t_24 = { let mut __t = t_19; let __v = t_23; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
t_25 = a1.f_4.f_3;
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SegmentReason::C0 => {
r_26 = __nm_t05591014fe49d888();
}
__nm_Tstrata_types_SegmentReason::C1 => {
r_26 = __nm_t707379f7567b82aa();
}
__nm_Tstrata_types_SegmentReason::C2 => {
r_26 = __nm_te1cb0eeed7e12968();
}
__nm_Tstrata_types_SegmentReason::C3 => {
r_26 = __nm_tb2f9799a699d43bc();
}
_ => {
__nm_trap();
}
}
}
t_27 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(r_26)) };
t_28 = Tstd_Tuple2_21f6e423 { f_0: __nm_t646173217113f18f(), f_1: t_27 };
t_29 = { let mut __t = t_24; let __v = t_28; __nm_push("strata.kernel.segment_flow.event_params", &mut __t, __v); __t };
return k_std_map_of_entries_2a251d8e_u(t_0, t_29);
}

fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af__nm_init() -> Arc<Vec<Tstd_Tuple2_21f6e423>> {
return Arc::new(Vec::<Tstd_Tuple2_21f6e423>::new());
}

pub fn k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af() -> Arc<Vec<Tstd_Tuple2_21f6e423>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af, k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af__nm_init)) }

pub fn k_strata_kernel_segment_flow_hop_of_a94543e6(mut a0: Tstrata_types_SegmentMembershipEvent) -> u32 {
let mut t_0: u8;
let mut r_1: u32;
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
let mut r_15: u8;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
let mut v_6: Tstrata_types_SegmentId;
let mut r_7: u8;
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
let mut v_8: Tstrata_types_SegmentId;
let mut r_9: u8;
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
_ => {
r_15 = 0u8;
}
}
}
return r_15;
}

pub fn k_strata_kernel_segment_flow_matches_209e16f8_u(mut a0: Tstrata_types_TriggerEvent, mut a1: Tstrata_types_SegmentMembershipEvent) -> u8 {
let mut r_13: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_TriggerEvent::C3(__f0) => {
let mut v_4: Tstrata_types_SegmentId;
let mut r_5: u8;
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
let mut v_6: Tstrata_types_SegmentId;
let mut r_7: u8;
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
_ => {
r_13 = 0u8;
}
}
}
return r_13;
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Tstrata_kernel_segments_SegmentWrite;
let mut t_1: Tstrata_kernel_segments_SegmentWrite;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.kernel.segment_flow.restore_write");
let mut t_2: Tstrata_kernel_segments_Segment;
let mut t_6: u64;
let mut x_7: u64;
let mut t_8: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_dc91a3d8;
let mut t_10: Tstd_Map_b7f1bec7;
let mut t_11: Tstrata_kernel_segments_Segment;
let mut t_12: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_13: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_14: Tstrata_kernel_segments_BatchScope;
let mut t_15: Tstd_Option_9c2dd50d;
let mut t_16: Tstrata_types_SegmentReason;
let mut t_17: Tstrata_types_Timestamp;
let mut t_18: Tstrata_kernel_segments_Batch;
let mut t_19: Tstrata_kernel_segments_BatchChange;
let mut t_20: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0[__nm_ix(t_3)].clone();
t_6 = (t_2.f_4.clone()).wrapping_add(1u64);
if ((((t_6) < (t_2.f_4.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.segment_flow.restore_write", &*{"u64 overflow"});
} else {
}
x_7 = t_6;
t_8 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_9 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_2.f_4)) };
t_10 = k_std_map_insert_7ddb8aa8_u(t_8, t_1.f_0, t_2.f_0.clone(), t_9);
t_11 = Tstrata_kernel_segments_Segment { f_0: t_2.f_0.clone(), f_1: t_2.f_1, f_2: t_2.f_2, f_3: t_2.f_3, f_4: x_7, f_5: t_2.f_5, f_6: t_2.f_6, f_7: t_2.f_7, f_8: t_2.f_8, f_9: t_2.f_9, f_10: t_2.f_10, f_11: t_2.f_11, f_12: 0u64, f_13: t_2.f_13 };
t_12 = { let mut __t = t_1.f_3; let __v = t_11; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_13 = { let mut __t = t_1.f_7; let __v = t_2.f_0.clone(); __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_14 = __nm_caef44d0f6b8c03c3();
t_15 = __nm_c0dea5eb309ec0d97();
t_16 = __nm_cbde3cbe25a328e16();
t_17 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_18 = Tstrata_kernel_segments_Batch { f_0: t_2.f_0, f_1: t_14, f_2: x_7, f_3: t_15, f_4: t_16, f_5: 0u64, f_6: t_17 };
t_19 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_18)) };
t_20 = { let mut __t = t_1.f_8; let __v = t_19; __nm_push("strata.kernel.segment_flow.restore_write", &mut __t, __v); __t };
t_1 = Tstrata_kernel_segments_SegmentWrite { f_0: t_10, f_1: t_1.f_1, f_2: t_1.f_2, f_3: t_12, f_4: t_1.f_4, f_5: t_1.f_5, f_6: t_1.f_6, f_7: t_13, f_8: t_20, f_9: t_1.f_9, f_10: t_1.f_10, f_11: t_1.f_11 };
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06__nm_init() -> Tstrata_kernel_segments_SegmentWrite {
let mut t_0: Tstd_Map_b7f1bec7;
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_2: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_4: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_5: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_7: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_8: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_9: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_10: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_11: Tstd_Option_52fe3950;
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
t_11 = __nm_c32259c4b779414b1();
return Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_10, f_11: t_11 };
}

pub fn k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06() -> Tstrata_kernel_segments_SegmentWrite { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06, k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06__nm_init)) }

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_StateNeed { k_strata_kernel_segment_flow_subject_need_ef44f9b7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed>) };
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
let mut t_2: Tstrata_types_Value;
t_2 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a0.f_0)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(cp_1.f_2, cp_1.f_9, t_2)) };
}

pub fn k_strata_kernel_segment_flow_subject_need_ef44f9b7_u(mut a0: Tstrata_kernel_segments_Segment, mut a1: Tstrata_types_PrincipalId) -> Tstrata_types_StateNeed {
let mut t_0: Tstrata_types_Value;
t_0 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(a1.f_0)) };
return Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(a0.f_2, a0.f_9, t_0)) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>>) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_0(mut cp_6: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = a0; let __c1 = cp_6; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_3: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_4: Tstrata_kernel_segments_Locate;
let mut t_5: Tstrata_kernel_segments_Target;
t_4 = __nm_cc98479472dc3784f();
t_5 = Tstrata_kernel_segments_Target { f_0: cp_2.f_0.clone(), f_1: a0, f_2: t_4 };
return k_strata_kernel_segments_locate_b6f1ef24_u(cp_2, cp_3, t_5);
}

pub fn k_strata_kernel_segment_flow_subject_of_8ce58c8c_u(mut a0: Tstrata_kernel_rules_Lookup, mut a1: Tstrata_kernel_segments_Segment, mut a2: Tstrata_types_PrincipalId) -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstrata_kernel_segments_Locate;
let mut t_1: Tstrata_kernel_segments_Target;
t_0 = __nm_cc98479472dc3784f();
t_1 = Tstrata_kernel_segments_Target { f_0: a1.f_0.clone(), f_1: a2, f_2: t_0 };
return k_strata_kernel_segments_locate_b6f1ef24_u(a1, a0, t_1);
}

struct __nm_Ks {
__nm_c0dea5eb309ec0d97: std::cell::RefCell<Option<Tstd_Option_9c2dd50d>>,
__nm_c103f46c21149a0bd: std::cell::RefCell<Option<Tstd_Option_2353a9db>>,
__nm_c163a6b78e20ccb53: std::cell::RefCell<Option<Tstrata_types_AutomationExceptionReason>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c32259c4b779414b1: std::cell::RefCell<Option<Tstd_Option_52fe3950>>,
__nm_c3c794c12b1b98a12: std::cell::RefCell<Option<Tstrata_types_AutomationExceptionReason>>,
__nm_c40602d38fba5fd40: std::cell::RefCell<Option<Tstrata_types_AutomationExceptionReason>>,
__nm_caef44d0f6b8c03c3: std::cell::RefCell<Option<Tstrata_kernel_segments_BatchScope>>,
__nm_cb12bb982467711d1: std::cell::RefCell<Option<Tstrata_types_AutomationExceptionReason>>,
__nm_cbde3cbe25a328e16: std::cell::RefCell<Option<Tstrata_types_SegmentReason>>,
__nm_cc3da4e6786e142aa: std::cell::RefCell<Option<Tstd_Option_83b42bd5>>,
__nm_cc98479472dc3784f: std::cell::RefCell<Option<Tstrata_kernel_segments_Locate>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_t021579a5fcdf6514: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0280cf22e7cc2887: std::cell::RefCell<Option<Arc<String>>>,
__nm_t05591014fe49d888: std::cell::RefCell<Option<Arc<String>>>,
__nm_t31c0f884b2fdd60b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t46d131d99258791c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5ce815966d03cba7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t646173217113f18f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t707379f7567b82aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96f984919dbd5782: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta1fe67af7c60290e: std::cell::RefCell<Option<Arc<String>>>,
__nm_tacf0b59b6e907f81: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb2f9799a699d43bc: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc6c71468e283e449: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc817a3adc1156a35: std::cell::RefCell<Option<Arc<String>>>,
__nm_td35ca1217b241986: std::cell::RefCell<Option<Arc<String>>>,
__nm_te1cb0eeed7e12968: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac: std::cell::RefCell<Option<Tstrata_types_Result_435492ef>>,
k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723: std::cell::RefCell<Option<Tstrata_types_Result_435492ef>>,
k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_21f6e423>>>>,
k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_21f6e423>>>>,
k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06: std::cell::RefCell<Option<Tstrata_kernel_segments_SegmentWrite>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0dea5eb309ec0d97: std::cell::RefCell::new(None), __nm_c103f46c21149a0bd: std::cell::RefCell::new(None), __nm_c163a6b78e20ccb53: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c32259c4b779414b1: std::cell::RefCell::new(None), __nm_c3c794c12b1b98a12: std::cell::RefCell::new(None), __nm_c40602d38fba5fd40: std::cell::RefCell::new(None), __nm_caef44d0f6b8c03c3: std::cell::RefCell::new(None), __nm_cb12bb982467711d1: std::cell::RefCell::new(None), __nm_cbde3cbe25a328e16: std::cell::RefCell::new(None), __nm_cc3da4e6786e142aa: std::cell::RefCell::new(None), __nm_cc98479472dc3784f: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_t021579a5fcdf6514: std::cell::RefCell::new(None), __nm_t0280cf22e7cc2887: std::cell::RefCell::new(None), __nm_t05591014fe49d888: std::cell::RefCell::new(None), __nm_t31c0f884b2fdd60b: std::cell::RefCell::new(None), __nm_t46d131d99258791c: std::cell::RefCell::new(None), __nm_t5ce815966d03cba7: std::cell::RefCell::new(None), __nm_t646173217113f18f: std::cell::RefCell::new(None), __nm_t707379f7567b82aa: std::cell::RefCell::new(None), __nm_t96f984919dbd5782: std::cell::RefCell::new(None), __nm_ta1fe67af7c60290e: std::cell::RefCell::new(None), __nm_tacf0b59b6e907f81: std::cell::RefCell::new(None), __nm_tb2f9799a699d43bc: std::cell::RefCell::new(None), __nm_tc6c71468e283e449: std::cell::RefCell::new(None), __nm_tc817a3adc1156a35: std::cell::RefCell::new(None), __nm_td35ca1217b241986: std::cell::RefCell::new(None), __nm_te1cb0eeed7e12968: std::cell::RefCell::new(None), k_strata_kernel_segment_flow_decide_abdfcfdf_k1fbd37ac: std::cell::RefCell::new(None), k_strata_kernel_segment_flow_decide_abdfcfdf_u_k48b91723: std::cell::RefCell::new(None), k_strata_kernel_segment_flow_event_params_b6b1d694_k9ab62ea5: std::cell::RefCell::new(None), k_strata_kernel_segment_flow_event_params_b6b1d694_u_k33db06af: std::cell::RefCell::new(None), k_strata_kernel_segment_flow_restore_write_881eeed9_k63799b06: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0dea5eb309ec0d97() -> Tstd_Option_9c2dd50d { __NM_KS.with(|k| __nm_kget(&k.__nm_c0dea5eb309ec0d97, || Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) })) }
#[inline]
fn __nm_c103f46c21149a0bd() -> Tstd_Option_2353a9db { __NM_KS.with(|k| __nm_kget(&k.__nm_c103f46c21149a0bd, || Tstd_Option_2353a9db { v: Arc::new(__nm_Tstd_Option_2353a9db::C0) })) }
#[inline]
fn __nm_c163a6b78e20ccb53() -> Tstrata_types_AutomationExceptionReason { __NM_KS.with(|k| __nm_kget(&k.__nm_c163a6b78e20ccb53, || Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C2) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c32259c4b779414b1() -> Tstd_Option_52fe3950 { __NM_KS.with(|k| __nm_kget(&k.__nm_c32259c4b779414b1, || Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) })) }
#[inline]
fn __nm_c3c794c12b1b98a12() -> Tstrata_types_AutomationExceptionReason { __NM_KS.with(|k| __nm_kget(&k.__nm_c3c794c12b1b98a12, || Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C6) })) }
#[inline]
fn __nm_c40602d38fba5fd40() -> Tstrata_types_AutomationExceptionReason { __NM_KS.with(|k| __nm_kget(&k.__nm_c40602d38fba5fd40, || Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C0) })) }
#[inline]
fn __nm_caef44d0f6b8c03c3() -> Tstrata_kernel_segments_BatchScope { __NM_KS.with(|k| __nm_kget(&k.__nm_caef44d0f6b8c03c3, || Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) })) }
#[inline]
fn __nm_cb12bb982467711d1() -> Tstrata_types_AutomationExceptionReason { __NM_KS.with(|k| __nm_kget(&k.__nm_cb12bb982467711d1, || Tstrata_types_AutomationExceptionReason { v: Arc::new(__nm_Tstrata_types_AutomationExceptionReason::C4) })) }
#[inline]
fn __nm_cbde3cbe25a328e16() -> Tstrata_types_SegmentReason { __NM_KS.with(|k| __nm_kget(&k.__nm_cbde3cbe25a328e16, || Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) })) }
#[inline]
fn __nm_cc3da4e6786e142aa() -> Tstd_Option_83b42bd5 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc3da4e6786e142aa, || Tstd_Option_83b42bd5 { v: Arc::new(__nm_Tstd_Option_83b42bd5::C0) })) }
#[inline]
fn __nm_cc98479472dc3784f() -> Tstrata_kernel_segments_Locate { __NM_KS.with(|k| __nm_kget(&k.__nm_cc98479472dc3784f, || Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_t021579a5fcdf6514() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t021579a5fcdf6514, || Arc::new(String::from(" is past the hop limit of ")))) }
#[inline]
fn __nm_t0280cf22e7cc2887() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0280cf22e7cc2887, || Arc::new(String::from("segment")))) }
#[inline]
fn __nm_t05591014fe49d888() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t05591014fe49d888, || Arc::new(String::from("change")))) }
#[inline]
fn __nm_t31c0f884b2fdd60b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t31c0f884b2fdd60b, || Arc::new(String::from("hop")))) }
#[inline]
fn __nm_t46d131d99258791c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t46d131d99258791c, || Arc::new(String::from("automation ")))) }
#[inline]
fn __nm_t5ce815966d03cba7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5ce815966d03cba7, || Arc::new(String::from(" is suspended: its definer may not confer role ")))) }
#[inline]
fn __nm_t646173217113f18f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t646173217113f18f, || Arc::new(String::from("reason")))) }
#[inline]
fn __nm_t707379f7567b82aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t707379f7567b82aa, || Arc::new(String::from("predicate-change")))) }
#[inline]
fn __nm_t96f984919dbd5782() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96f984919dbd5782, || Arc::new(String::from("seq")))) }
#[inline]
fn __nm_ta1fe67af7c60290e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta1fe67af7c60290e, || Arc::new(String::from("the condition of trigger ")))) }
#[inline]
fn __nm_tacf0b59b6e907f81() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tacf0b59b6e907f81, || Arc::new(String::from("person")))) }
#[inline]
fn __nm_tb2f9799a699d43bc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb2f9799a699d43bc, || Arc::new(String::from("erasure")))) }
#[inline]
fn __nm_tc6c71468e283e449() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc6c71468e283e449, || Arc::new(String::from("the run key of automation ")))) }
#[inline]
fn __nm_tc817a3adc1156a35() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc817a3adc1156a35, || Arc::new(String::from("at")))) }
#[inline]
fn __nm_td35ca1217b241986() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td35ca1217b241986, || Arc::new(String::from("hop ")))) }
#[inline]
fn __nm_te1cb0eeed7e12968() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te1cb0eeed7e12968, || Arc::new(String::from("refresh")))) }

