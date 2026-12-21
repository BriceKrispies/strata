#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmv_rt::*;
use nmv_std::*;
use nmv_std_array::*;
use nmv_std_char_cyc::*;
use nmv_std_cmp::*;
use nmv_std_crypto::*;
use nmv_std_eq::*;
use nmv_std_f64::*;
use nmv_std_int::*;
use nmv_std_json::*;
use nmv_std_set::*;
use nmv_std_utf8::*;
use nmv_strata_fn::*;
use nmv_strata_kernel_activation::*;
use nmv_strata_kernel_agents_cyc_1::*;
use nmv_strata_kernel_agents_cyc_2::*;
use nmv_strata_kernel_agents_cyc_3::*;
use nmv_strata_kernel_agents_cyc_4::*;
use nmv_strata_kernel_agents_cyc_5::*;
use nmv_strata_kernel_aggregates::*;
use nmv_strata_kernel_append_only::*;
use nmv_strata_kernel_approvals::*;
use nmv_strata_kernel_automation::*;
use nmv_strata_kernel_blocks::*;
use nmv_strata_kernel_canon::*;
use nmv_strata_kernel_capabilities::*;
use nmv_strata_kernel_debug_cyc_1::*;
use nmv_strata_kernel_debug_cyc_2::*;
use nmv_strata_kernel_declared_types::*;
use nmv_strata_kernel_intent::*;
use nmv_strata_kernel_json::*;
use nmv_strata_kernel_ledger_chain::*;
use nmv_strata_kernel_ledger_policy::*;
use nmv_strata_kernel_limits::*;
use nmv_strata_kernel_model::*;
use nmv_strata_kernel_normalise::*;
use nmv_strata_kernel_products::*;
use nmv_strata_kernel_query_plan::*;
use nmv_strata_kernel_search::*;
use nmv_strata_kernel_segments::*;
use nmv_strata_kernel_state::*;
use nmv_strata_kernel_templates::*;
use nmv_strata_kernel_types::*;
use nmv_strata_kernel_ui::*;
use nmv_strata_types_1::*;
use nmv_strata_types_2::*;

pub fn k_strata_kernel_holds_decide_2123c8c5_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a6: u64, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Option_8d0e0e39;
let mut r_3: Tstd_Option_e85340a8;
let mut x_4: Tstd_Option_e85340a8;
let mut r_315: Tstrata_types_Result_738e0f60;
t_0 = a1.f_5.f_23.clone();
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_3 = k_strata_kernel_holds_decide_2123c8c5_u_ka4c900a0();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_1: Tstd_Map_1df81b76;
let mut t_2: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
r_3 = k_std_map_get_6b3d96d6_u(t_2, v_1, a4.clone());
}
_ => {
__nm_trap();
}
}
}
x_4 = r_3;
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e85340a8::C0 => {
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_types_DomainError;
t_5 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_6 = k_strata_kernel_holds_decide_2123c8c5_u_ka46181d2();
t_7 = k_strata_kernel_holds_decide_2123c8c5_u_kedbb5d45();
t_8 = k_strata_kernel_holds_decide_2123c8c5_u_kf54ad5d3();
t_9 = __nm_cat(t_8, &*{a4.f_0});
t_10 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_5, t_6, t_7, t_9);
r_315 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_10)) };
}
__nm_Tstd_Option_e85340a8::C1(__f0) => {
let mut v_11: Tstrata_types_HeldOperation;
v_11 = __f0;
r_315 = k_strata_kernel_holds_decide_2123c8c5_u_o0(a2, v_11, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
__nm_trap();
}
}
}
return r_315;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o0(mut a2: Tstrata_types_Context, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut r_314: Tstrata_types_Result_738e0f60;
let mut r_315: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_22: Tstrata_types_PrincipalId;
v_22 = __f0.clone();
r_314 = k_strata_kernel_holds_decide_2123c8c5_u_o1(v_22, a2, v_11, a1, a4, a6, a5, a7, a0, a3);
}
_ => {
let mut t_12: Arc<Vec<Tstrata_types_Check>>;
let mut t_13: Tstrata_types_ErrorKind;
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_DomainError;
t_12 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_13 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_14 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_15 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_16 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_12, t_13, t_14, t_15);
r_314 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_16)) };
}
}
}
r_315 = r_314;
return r_315;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o1(mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_23: Tstd_Option_ac72a09a;
let mut r_25: u8;
let mut t_26: Tstd_Option_ac72a09a;
let mut r_28: u8;
let mut r_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut r_313: Tstrata_types_Result_738e0f60;
let mut r_314: Tstrata_types_Result_738e0f60;
t_23 = k_strata_kernel_automation_automation_name_41922c09(v_22.clone());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_25 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_25 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_26 = k_strata_kernel_agents_agent_named_60dd6bb0(v_22.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_30 = 1u8;
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
r_30 = 0u8;
}
_ => {
__nm_trap();
}
}
}
t_31 = ((r_28) & (r_30));
t_32 = ((r_25) & (t_31));
if (t_32) != 0 {
r_313 = k_strata_kernel_holds_decide_2123c8c5_u_o2(v_22, v_11, a1, a2, a4, a6, a5, a7, a0, a3);
} else {
let mut t_308: Arc<Vec<Tstrata_types_Check>>;
let mut t_309: Tstrata_types_ErrorKind;
let mut t_310: Arc<String>;
let mut t_311: Arc<String>;
let mut t_312: Tstrata_types_DomainError;
t_308 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_309 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_310 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_311 = k_strata_kernel_holds_decide_2123c8c5_u_k4a762b5a();
t_312 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_308, t_309, t_310, t_311);
r_313 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_312)) };
}
r_314 = r_313;
return r_314;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o11(mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut v_11: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a) -> Tstrata_types_Result_738e0f60 {
let mut t_150: Tstrata_kernel_rules_Lookup;
let mut t_151: Tstrata_types_Result_e830d00b;
let mut r_281: Tstrata_types_Result_738e0f60;
let mut r_282: Tstrata_types_Result_738e0f60;
t_150 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2.clone() };
t_151 = k_strata_kernel_holds_input_hash_829adf54_u(t_150, v_11.f_3.clone());
{ let __nm_s = t_151;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_152: Arc<String>;
v_152 = __f0;
r_281 = k_strata_kernel_holds_decide_2123c8c5_u_o12(v_152, v_11, a4, x_131, a2, a0, a3, v_22, a7, a1);
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_280: Tstrata_types_DomainError;
v_280 = __f0;
r_281 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_280)) };
}
_ => {
__nm_trap();
}
}
}
r_282 = r_281;
return r_282;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o12(mut v_152: Arc<String>, mut v_11: Tstrata_types_HeldOperation, mut a4: Tstrata_types_HeldOperationId, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState) -> Tstrata_types_Result_738e0f60 {
let mut t_153: u8;
let mut t_154: u8;
let mut r_279: Tstrata_types_Result_738e0f60;
let mut r_281: Tstrata_types_Result_738e0f60;
t_153 = __nm_seq(&*{v_152}, &*{v_11.f_8.clone()});
t_154 = ((t_153) ^ (1u8));
if (t_154) != 0 {
let mut t_155: Tstrata_types_ErrorKind;
let mut t_156: Arc<String>;
let mut t_157: Arc<String>;
let mut t_158: Arc<String>;
let mut t_159: Arc<String>;
let mut t_160: Arc<String>;
let mut t_161: Tstrata_types_DomainError;
t_155 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_156 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_157 = k_strata_kernel_holds_decide_2123c8c5_u_k5398562b();
t_158 = k_strata_kernel_holds_decide_2123c8c5_u_ke4184b46();
t_159 = __nm_cat(a4.f_0, &*{t_158});
t_160 = __nm_cat(t_157, &*{t_159});
t_161 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_131, t_155, t_156, t_160);
r_279 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_161)) };
} else {
r_279 = k_strata_kernel_holds_decide_2123c8c5_u_o13(v_11, x_131, a2, a0, a3, v_22, a7, a1, a4);
}
r_281 = r_279;
return r_281;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o13(mut v_11: Tstrata_types_HeldOperation, mut x_131: Arc<Vec<Tstrata_types_Check>>, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a4: Tstrata_types_HeldOperationId) -> Tstrata_types_Result_738e0f60 {
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_Check;
let mut x_164: Arc<Vec<Tstrata_types_Check>>;
let mut t_165: Tstrata_types_Principal;
let mut t_166: Tstd_Option_a1cfebd0;
let mut x_167: Tstrata_types_Context;
let mut t_168: Tstrata_types_Intent;
let mut x_169: Tstrata_types_Result_738e0f60;
let mut r_278: Tstrata_types_Result_738e0f60;
let mut r_279: Tstrata_types_Result_738e0f60;
t_162 = k_strata_kernel_holds_decide_2123c8c5_u_kb0c9e41b();
t_163 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_162, v_11.f_8.clone());
x_164 = { let mut __t = x_131; let __v = t_163; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_165 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_11.f_4.clone())) };
t_166 = k_strata_kernel_holds_decide_2123c8c5_u_k4dec1ab1();
x_167 = Tstrata_types_Context { f_0: a2.f_0, f_1: t_165, f_2: t_166, f_3: a2.f_3.clone(), f_4: a2.f_4, f_5: a2.f_5, f_6: a2.f_6, f_7: a2.f_7, f_8: a2.f_8, f_9: a2.f_9 };
t_168 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
x_169 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0, t_168, x_167, a3);
{ let __nm_s = x_169;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_170: Tstrata_types_TransitionResult;
let mut t_171: u64;
let mut t_172: Tstrata_types_HoldState;
let mut t_173: Tstd_Option_1e1b3699;
let mut t_174: Tstd_Option_b2614e51;
let mut x_175: Tstrata_types_HeldOperation;
let mut x_176: Tstrata_types_StateDelta;
let mut x_177: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_178: Big;
let mut t_179: Big;
let mut t_180: Arc<Vec<Big>>;
let mut t_181: Tstd_Option_fe180200;
let mut t_182: Tstd_Option_fe180200;
let mut t_184: u64;
let mut t_185: u64;
let mut x_206: Tstd_Option_fe180200;
let mut r_250: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut x_251: Arc<Vec<Tstrata_types_DeltaOp>>;
let mut t_252: Tstrata_types_StateDelta;
let mut t_253: Arc<Vec<Tstrata_types_Check>>;
let mut t_254: Tstrata_types_HoldState;
let mut t_255: u64;
let mut t_256: Tstrata_types_Output;
let mut t_257: Tstrata_types_TransitionResult;
v_170 = __f0;
t_171 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_171) < (v_11.f_9.clone())) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_172 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_173 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_22)) };
t_174 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(a2.f_3)) };
x_175 = Tstrata_types_HeldOperation { f_0: v_11.f_0.clone(), f_1: v_11.f_1, f_2: v_11.f_2, f_3: v_11.f_3, f_4: v_11.f_4, f_5: v_11.f_5, f_6: v_11.f_6, f_7: v_11.f_7, f_8: v_11.f_8, f_9: t_171, f_10: t_172, f_11: t_173, f_12: t_174, f_13: a7, f_14: v_11.f_14 };
x_176 = v_170.f_0;
x_177 = x_176.f_5;
t_178 = Big::S(0i64);
t_179 = __nm_bofu((((x_177.len() as u64)) as u128));
t_180 = k_std_array_range_b5e8a0dd_u(t_178, t_179);
t_181 = k_strata_kernel_holds_decide_2123c8c5_u_k7be926e9();
t_182 = t_181;
t_184 = 0u64;
t_185 = (t_180.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.holds.decide");
let mut t_183: Big;
let mut t_187: Big;
let mut t_188: Tstrata_types_DeltaOp;
let mut r_204: u8;
let mut r_205: Tstd_Option_fe180200;
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = t_180[__nm_ix(t_184)].clone();
t_187 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(t_183.clone(), Big::S(0i64))) | (__nm_ble(t_187, t_183.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_188 = x_177[__nm_ix(((__nm_btos(t_183.clone())) as u64))].clone();
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
r_204 = 1u8;
}
_ => {
r_204 = 0u8;
}
}
}
if (r_204) != 0 {
r_205 = Tstd_Option_fe180200 { v: Arc::new(__nm_Tstd_Option_fe180200::C1(t_183)) };
} else {
r_205 = t_182;
}
t_182 = r_205;
t_184 = (t_184).wrapping_add(1u64);
}
x_206 = t_182;
{ let __nm_s = x_206;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fe180200::C0 => {
let mut t_207: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_208: Tstd_Option_8d0e0e39;
let mut r_210: Tstd_Map_1df81b76;
let mut t_211: Tstd_Map_1df81b76;
let mut t_212: Tstd_Option_8d0e0e39;
let mut t_213: Tstrata_types_TenantSchema;
let mut t_214: Tstrata_types_DeltaOp;
t_207 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_208 = a1.f_5.f_23.clone();
{ let __nm_s = t_208;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_210 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_209: Tstd_Map_1df81b76;
v_209 = __f0;
r_210 = v_209;
}
_ => {
__nm_trap();
}
}
}
t_211 = k_std_map_insert_391452eb_u(t_207, r_210, v_11.f_0.clone(), x_175);
t_212 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_211)) };
t_213 = Tstrata_types_TenantSchema { f_23: t_212, ..a1.f_5 };
t_214 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_213)) };
r_250 = { let mut __t = x_177; let __v = t_214; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
__nm_Tstd_Option_fe180200::C1(__f0) => {
let mut v_215: Big;
let mut t_216: Big;
let mut t_217: Tstrata_types_DeltaOp;
let mut r_248: Tstrata_types_DeltaOp;
let mut t_249: Big;
v_215 = __f0;
t_216 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_216, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_217 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
{ let __nm_s = t_217;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_DeltaOp::C1(__f0) => {
let mut v_220: Tstrata_types_TenantSchema;
let mut t_221: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut r_223: Tstd_Map_1df81b76;
let mut t_224: Tstd_Map_1df81b76;
let mut t_225: Tstd_Option_8d0e0e39;
let mut t_226: Tstrata_types_TenantSchema;
v_220 = __f0;
t_221 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
{ let __nm_s = v_220.f_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_223 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_222: Tstd_Map_1df81b76;
v_222 = __f0;
r_223 = v_222;
}
_ => {
__nm_trap();
}
}
}
t_224 = k_std_map_insert_391452eb_u(t_221, r_223, v_11.f_0.clone(), x_175);
t_225 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_224)) };
t_226 = Tstrata_types_TenantSchema { f_0: v_220.f_0, f_1: v_220.f_1, f_2: v_220.f_2, f_3: v_220.f_3, f_4: v_220.f_4, f_5: v_220.f_5, f_6: v_220.f_6, f_7: v_220.f_7, f_8: v_220.f_8, f_9: v_220.f_9, f_10: v_220.f_10, f_11: v_220.f_11, f_12: v_220.f_12, f_13: v_220.f_13, f_14: v_220.f_14, f_15: v_220.f_15, f_16: v_220.f_16, f_17: v_220.f_17, f_18: v_220.f_18, f_19: v_220.f_19, f_20: v_220.f_20, f_21: v_220.f_21, f_22: v_220.f_22, f_23: t_225, f_24: v_220.f_24 };
r_248 = Tstrata_types_DeltaOp { v: Arc::new(__nm_Tstrata_types_DeltaOp::C1(t_226)) };
}
_ => {
let mut t_219: Big;
t_219 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_219, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_248 = x_177[__nm_ix(((__nm_btos(v_215.clone())) as u64))].clone();
}
}
}
t_249 = __nm_bofu((((x_177.len() as u64)) as u128));
if (((__nm_blt(v_215.clone(), Big::S(0i64))) | (__nm_ble(t_249, v_215.clone())))) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
r_250 = { let mut __t = x_177; let __i = __nm_ix(((__nm_btos(v_215)) as u64)); let __v = r_248; __nm_set("strata.kernel.holds.decide", &mut __t, __i, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_251 = r_250;
t_252 = Tstrata_types_StateDelta { f_0: x_176.f_0, f_1: x_176.f_1, f_2: x_176.f_2, f_3: x_176.f_3, f_4: x_176.f_4, f_5: x_251 };
t_253 = k_std_array_concat_a022c4f7_u(x_164, v_170.f_3);
t_254 = k_strata_kernel_holds_decide_2123c8c5_u_k18955a8a();
t_255 = (v_11.f_9.clone()).wrapping_add(1u64);
if ((((t_255) < (v_11.f_9)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.decide", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_256 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C12(v_11.f_0, t_254, t_255)) };
t_257 = Tstrata_types_TransitionResult { f_0: t_252, f_1: v_170.f_1, f_2: v_170.f_2, f_3: t_253, f_4: t_256 };
r_278 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_257)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_258: Tstrata_types_DomainError;
let mut t_259: Tstrata_types_ErrorKind;
let mut t_260: u8;
let mut r_277: Tstrata_types_Result_738e0f60;
v_258 = __f0;
t_259 = k_strata_kernel_holds_decide_2123c8c5_u_k23b35884();
t_260 = k_strata_types_ErrorKind_eq_2f326402_u(v_258.f_0.clone(), t_259);
if (t_260) != 0 {
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_258)) };
} else {
let mut t_261: Tstrata_types_ErrorKind;
let mut t_262: Arc<String>;
let mut t_263: Arc<String>;
let mut t_264: Arc<String>;
let mut t_265: Tstrata_types_DomainError;
let mut t_266: Arc<Vec<Tstrata_types_Check>>;
let mut t_267: Arc<String>;
let mut t_268: Arc<String>;
let mut t_269: Arc<String>;
let mut t_270: Arc<String>;
let mut t_271: Arc<String>;
let mut t_272: Arc<String>;
let mut t_273: Arc<String>;
let mut t_274: Tstrata_types_Check;
let mut t_275: Arc<Vec<Tstrata_types_Check>>;
let mut t_276: Tstrata_types_DomainError;
t_261 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_262 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_263 = __nm_cat(t_262, &*{v_258.f_1.clone()});
t_264 = __nm_cat(a4.f_0, &*{t_263});
t_265 = k_strata_kernel_intent_DomainError_new_996df661_u(t_261, t_264);
t_266 = k_std_array_concat_a022c4f7_u(x_164, v_258.f_2);
t_267 = k_strata_kernel_holds_decide_2123c8c5_u_k00ad9ebe();
t_268 = k_strata_kernel_holds_decide_2123c8c5_u_k1b21ef11();
t_269 = v_11.f_4.f_0;
t_270 = k_strata_kernel_holds_decide_2123c8c5_u_k7ca5f592();
t_271 = __nm_cat(t_270, &*{v_258.f_1});
t_272 = __nm_cat(t_269, &*{t_271});
t_273 = __nm_cat(t_268, &*{t_272});
t_274 = k_strata_kernel_intent_Check_fail_a37ca752_u(t_267, t_273);
t_275 = { let mut __t = t_266; let __v = t_274; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_276 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_265, t_275);
r_277 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_276)) };
}
r_278 = r_277;
}
_ => {
__nm_trap();
}
}
}
r_279 = r_278;
return r_279;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o2(mut v_22: Tstrata_types_PrincipalId, mut v_11: Tstrata_types_HeldOperation, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_33: Arc<Vec<Tstrata_types_Check>>;
let mut t_34: Arc<String>;
let mut t_35: Tstrata_types_Check;
let mut x_36: Arc<Vec<Tstrata_types_Check>>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Grant;
let mut t_39: Tstd_Set_1aa56dfa;
let mut t_40: u8;
let mut r_307: Tstrata_types_Result_738e0f60;
let mut r_313: Tstrata_types_Result_738e0f60;
t_33 = k_strata_kernel_holds_decide_2123c8c5_u_k66193b8b();
t_34 = k_strata_kernel_holds_decide_2123c8c5_u_ke68b6a03();
t_35 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_34, v_22.f_0.clone());
x_36 = { let mut __t = t_33; let __v = t_35; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_37 = v_11.f_2.f_0.clone();
t_38 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_37)) };
t_39 = k_std_set_singleton_448112f6(t_38);
t_40 = k_strata_kernel_rules_holds_any_eacfda35_u(a1.clone(), a2.f_1.clone(), t_39);
if (t_40) != 0 {
r_307 = k_strata_kernel_holds_decide_2123c8c5_u_o3(v_11, x_36, a1, a2, v_22, a4, a6, a5, a7, a0, a3);
} else {
let mut t_298: Tstrata_types_ErrorKind;
let mut t_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Arc<String>;
let mut t_302: Arc<String>;
let mut t_303: Arc<String>;
let mut t_304: Arc<String>;
let mut t_305: Arc<String>;
let mut t_306: Tstrata_types_DomainError;
t_298 = k_strata_kernel_holds_decide_2123c8c5_u_k50053f90();
t_299 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_300 = k_strata_kernel_holds_decide_2123c8c5_u_kc487ec5c();
t_301 = k_strata_kernel_holds_decide_2123c8c5_u_k171f3f52();
t_302 = v_11.f_2.f_0;
t_303 = __nm_cat(t_301, &*{t_302});
t_304 = __nm_cat(a4.f_0, &*{t_303});
t_305 = __nm_cat(t_300, &*{t_304});
t_306 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_36, t_298, t_299, t_305);
r_307 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_306)) };
}
r_313 = r_307;
return r_313;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o3(mut v_11: Tstrata_types_HeldOperation, mut x_36: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut v_22: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_Check;
let mut x_44: Arc<Vec<Tstrata_types_Check>>;
let mut t_45: u8;
let mut r_46: Tstd_Option_6699705b;
let mut x_47: Tstd_Option_6699705b;
let mut r_297: Tstrata_types_Result_738e0f60;
let mut r_307: Tstrata_types_Result_738e0f60;
t_41 = k_strata_kernel_holds_decide_2123c8c5_u_kbf96751c();
t_42 = v_11.f_2.f_0.clone();
t_43 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_41, t_42);
x_44 = { let mut __t = x_36; let __v = t_43; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_45 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_45) != 0 {
r_46 = k_strata_kernel_ledger_transaction_approva_8343325b_u(a2.f_1.clone(), v_11.f_4.clone(), v_11.f_5.clone());
} else {
r_46 = k_strata_kernel_holds_decide_2123c8c5_u_kc4c3adf1();
}
x_47 = r_46;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
r_297 = k_strata_kernel_holds_decide_2123c8c5_u_o4(a1, v_11, x_44, v_22, a4, a6, a2, a5, a7, a0, a3);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_294: Tstrata_types_DomainError;
let mut t_295: Arc<Vec<Tstrata_types_Check>>;
let mut t_296: Tstrata_types_DomainError;
v_294 = __f0;
t_295 = k_std_array_concat_a022c4f7_u(x_44, v_294.f_2);
t_296 = Tstrata_types_DomainError { f_0: v_294.f_0, f_1: v_294.f_1, f_2: t_295, f_3: v_294.f_3 };
r_297 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_296)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_297;
return r_307;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o4(mut a1: Tstrata_types_TenantState, mut v_11: Tstrata_types_HeldOperation, mut x_44: Arc<Vec<Tstrata_types_Check>>, mut v_22: Tstrata_types_PrincipalId, mut a4: Tstrata_types_HeldOperationId, mut a6: u64, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_48: u8;
let mut r_52: Arc<Vec<Tstrata_types_Check>>;
let mut x_53: Arc<Vec<Tstrata_types_Check>>;
let mut t_54: u8;
let mut r_56: u8;
let mut t_57: u8;
let mut r_293: Tstrata_types_Result_738e0f60;
let mut r_297: Tstrata_types_Result_738e0f60;
t_48 = k_strata_kernel_holds_holds_ledger_transac_5e8ac985_u(a1.clone(), v_11.f_3.clone());
if (t_48) != 0 {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstrata_types_Check;
t_49 = k_strata_kernel_holds_decide_2123c8c5_u_k9f911d5c();
t_50 = k_strata_kernel_holds_decide_2123c8c5_u_kd5257847();
t_51 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_49, t_50);
r_52 = { let mut __t = x_44; let __v = t_51; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
} else {
r_52 = x_44;
}
x_53 = r_52;
t_54 = k_strata_types_PrincipalId_eq_f32e258b_u(v_22.clone(), v_11.f_4.clone());
{ let __nm_s = v_11.f_5.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_55: Tstrata_types_PrincipalId;
v_55 = __f0.clone();
r_56 = k_strata_types_PrincipalId_eq_f32e258b_u(v_55, v_22.clone());
}
_ => {
__nm_trap();
}
}
}
t_57 = ((t_54) | (r_56));
if (t_57) != 0 {
let mut t_58: Tstrata_types_ErrorKind;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_DomainError;
t_58 = k_strata_kernel_holds_decide_2123c8c5_u_k80a27a58();
t_59 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_60 = k_strata_kernel_holds_decide_2123c8c5_u_k569aa1d3();
t_61 = k_strata_kernel_holds_decide_2123c8c5_u_kbf85492e();
t_62 = __nm_cat(a4.f_0, &*{t_61});
t_63 = __nm_cat(t_60, &*{t_62});
t_64 = __nm_cat(v_22.f_0, &*{t_63});
t_65 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_53, t_58, t_59, t_64);
r_293 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_65)) };
} else {
r_293 = k_strata_kernel_holds_decide_2123c8c5_u_o5(v_22, x_53, v_11, a6, a4, a2, a5, a1, a7, a0, a3);
}
r_297 = r_293;
return r_297;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o5(mut v_22: Tstrata_types_PrincipalId, mut x_53: Arc<Vec<Tstrata_types_Check>>, mut v_11: Tstrata_types_HeldOperation, mut a6: u64, mut a4: Tstrata_types_HeldOperationId, mut a2: Tstrata_types_Context, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_66: Arc<String>;
let mut t_67: Tstrata_types_Check;
let mut x_68: Arc<Vec<Tstrata_types_Check>>;
let mut t_69: Tstrata_types_HoldState;
let mut t_70: u8;
let mut t_71: u8;
let mut t_72: u8;
let mut t_73: u8;
let mut t_74: u8;
let mut r_292: Tstrata_types_Result_738e0f60;
let mut r_293: Tstrata_types_Result_738e0f60;
t_66 = k_strata_kernel_holds_decide_2123c8c5_u_kc54c9fd4();
t_67 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_66, v_22.f_0.clone());
x_68 = { let mut __t = x_53; let __v = t_67; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_69 = k_strata_kernel_holds_decide_2123c8c5_u_k221209e7();
t_70 = k_strata_types_HoldState_eq_953db6cf_u(v_11.f_10.clone(), t_69);
t_71 = ((t_70) ^ (1u8));
t_72 = (((v_11.f_9.clone()) == (a6)) as u8);
t_73 = ((t_72) ^ (1u8));
t_74 = ((t_71) | (t_73));
if (t_74) != 0 {
r_292 = k_strata_kernel_holds_decide_2123c8c5_u_o6(v_11, a6, a4, x_68);
} else {
r_292 = k_strata_kernel_holds_decide_2123c8c5_u_o7(a6, x_68, v_11, a2, a4, a5, a1, v_22, a7, a0, a3);
}
r_293 = r_292;
return r_293;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o7(mut a6: u64, mut x_68: Arc<Vec<Tstrata_types_Check>>, mut v_11: Tstrata_types_HeldOperation, mut a2: Tstrata_types_Context, mut a4: Tstrata_types_HeldOperationId, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_22: Tstrata_types_PrincipalId, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_92: Arc<String>;
let mut t_93: Big;
let mut t_94: Arc<String>;
let mut t_95: Tstrata_types_Check;
let mut x_96: Arc<Vec<Tstrata_types_Check>>;
let mut t_97: i64;
let mut t_98: Big;
let mut t_99: i64;
let mut t_100: Big;
let mut t_101: u8;
let mut r_291: Tstrata_types_Result_738e0f60;
let mut r_292: Tstrata_types_Result_738e0f60;
t_92 = k_strata_kernel_holds_decide_2123c8c5_u_kc1d896fb();
t_93 = __nm_bofu(((a6) as u128));
t_94 = __nm_bdec(t_93);
t_95 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_92, t_94);
x_96 = { let mut __t = x_68; let __v = t_95; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_97 = v_11.f_7.f_0.clone();
t_98 = __nm_bofs(((t_97) as i128));
t_99 = a2.f_3.f_0.clone();
t_100 = __nm_bofs(((t_99) as i128));
t_101 = __nm_blt(t_98, t_100);
if (t_101) != 0 {
let mut t_102: Tstrata_types_ErrorKind;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: i64;
let mut t_106: Big;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Tstrata_types_DomainError;
t_102 = k_strata_kernel_holds_decide_2123c8c5_u_k5558f534();
t_103 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_104 = k_strata_kernel_holds_decide_2123c8c5_u_kd397a75a();
t_105 = v_11.f_7.f_0;
t_106 = __nm_bofs(((t_105) as i128));
t_107 = __nm_bdec(t_106);
t_108 = __nm_cat(t_104, &*{t_107});
t_109 = __nm_cat(a4.f_0, &*{t_108});
t_110 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_96, t_102, t_103, t_109);
r_291 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_110)) };
} else {
r_291 = k_strata_kernel_holds_decide_2123c8c5_u_o8(v_11, x_96, a5, a1, v_22, a2, a7, a0, a4, a3);
}
r_292 = r_291;
return r_292;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o8(mut v_11: Tstrata_types_HeldOperation, mut x_96: Arc<Vec<Tstrata_types_Check>>, mut a5: Tstrata_types_HoldDecision, mut a1: Tstrata_types_TenantState, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_111: Arc<String>;
let mut t_112: i64;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Tstrata_types_Check;
let mut x_116: Arc<Vec<Tstrata_types_Check>>;
let mut t_117: Tstrata_types_HoldDecision;
let mut t_118: u8;
let mut r_122: Tstd_Option_ac72a09a;
let mut x_123: Tstd_Option_ac72a09a;
let mut r_290: Tstrata_types_Result_738e0f60;
let mut r_291: Tstrata_types_Result_738e0f60;
t_111 = k_strata_kernel_holds_decide_2123c8c5_u_k646abc70();
t_112 = v_11.f_7.f_0.clone();
t_113 = __nm_bofs(((t_112) as i128));
t_114 = __nm_bdec(t_113);
t_115 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_111, t_114);
x_116 = { let mut __t = x_96; let __v = t_115; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
t_117 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_118 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_117);
if (t_118) != 0 {
let mut r_121: Tstd_Option_ac72a09a;
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_121 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_119: Tstrata_types_PrincipalId;
let mut t_120: Tstrata_types_Intent;
v_119 = __f0.clone();
t_120 = k_strata_kernel_holds_intent_of_c57e0e9d(v_11.f_3.clone());
r_121 = k_strata_kernel_agents_recheck_7d5b1f0e_u(a1.clone(), v_119, t_120);
}
_ => {
__nm_trap();
}
}
}
r_122 = r_121;
} else {
r_122 = k_strata_kernel_holds_decide_2123c8c5_u_kf45edfbb();
}
x_123 = r_122;
{ let __nm_s = x_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_290 = k_strata_kernel_holds_decide_2123c8c5_u_o9(a5, v_11, x_116, v_22, a2, a7, a1, a0, a4, a3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_283: Arc<String>;
let mut t_284: Tstrata_types_ErrorKind;
let mut t_285: Arc<String>;
let mut t_286: Arc<String>;
let mut t_287: Arc<String>;
let mut t_288: Arc<String>;
let mut t_289: Tstrata_types_DomainError;
v_283 = __f0;
t_284 = k_strata_kernel_holds_decide_2123c8c5_u_ka57cb1dd();
t_285 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_286 = k_strata_kernel_holds_decide_2123c8c5_u_kd1e477bb();
t_287 = __nm_cat(t_286, &*{v_283});
t_288 = __nm_cat(a4.f_0, &*{t_287});
t_289 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_116, t_284, t_285, t_288);
r_290 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_289)) };
}
_ => {
__nm_trap();
}
}
}
r_291 = r_290;
return r_291;
}

pub fn k_strata_kernel_holds_decide_2123c8c5_u_o9(mut a5: Tstrata_types_HoldDecision, mut v_11: Tstrata_types_HeldOperation, mut x_116: Arc<Vec<Tstrata_types_Check>>, mut v_22: Tstrata_types_PrincipalId, mut a2: Tstrata_types_Context, mut a7: Tstd_Option_ac72a09a, mut a1: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a4: Tstrata_types_HeldOperationId, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_124: Tstrata_types_HoldDecision;
let mut t_125: u8;
let mut r_130: Arc<Vec<Tstrata_types_Check>>;
let mut x_131: Arc<Vec<Tstrata_types_Check>>;
let mut t_132: Tstrata_types_HoldDecision;
let mut t_133: u8;
let mut r_282: Tstrata_types_Result_738e0f60;
let mut r_290: Tstrata_types_Result_738e0f60;
t_124 = k_strata_kernel_holds_decide_2123c8c5_u_k01efc4e3();
t_125 = k_strata_types_HoldDecision_eq_7f08681b_u(a5.clone(), t_124);
if (t_125) != 0 {
let mut r_129: Arc<Vec<Tstrata_types_Check>>;
{ let __nm_s = v_11.f_14.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_129 = x_116;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_126: Tstrata_types_PrincipalId;
let mut t_127: Arc<String>;
let mut t_128: Tstrata_types_Check;
v_126 = __f0.clone();
t_127 = k_strata_kernel_holds_decide_2123c8c5_u_k75f37c8e();
t_128 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_127, v_126.f_0);
r_129 = { let mut __t = x_116; let __v = t_128; __nm_push("strata.kernel.holds.decide", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_130 = r_129;
} else {
r_130 = x_116;
}
x_131 = r_130;
t_132 = k_strata_kernel_holds_decide_2123c8c5_u_kcc646acf();
t_133 = k_strata_types_HoldDecision_eq_7f08681b_u(a5, t_132);
if (t_133) != 0 {
r_282 = k_strata_kernel_holds_decide_2123c8c5_u_o10(v_11, v_22, a2, a7, a1, x_131);
} else {
r_282 = k_strata_kernel_holds_decide_2123c8c5_u_o11(a1, a0, v_11, a4, x_131, a2, a3, v_22, a7);
}
r_290 = r_282;
return r_290;
}

pub fn k_strata_kernel_holds_file_a8909d19_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: Tstrata_types_HeldChange, mut a5: Tstrata_types_CapabilityName, mut a6: Tstd_Option_f944c8a9, mut a7: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut r_1: Tstd_Option_1e1b3699;
let mut x_2: Tstd_Option_1e1b3699;
let mut r_151: Tstrata_types_Result_738e0f60;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_1 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_0: Tstrata_types_AgentCall;
v_0 = __f0.clone();
r_1 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_0.f_0)) };
}
_ => {
__nm_trap();
}
}
}
x_2 = r_1;
{ let __nm_s = a2.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_13: Tstrata_types_PrincipalId;
v_13 = __f0.clone();
r_151 = k_strata_kernel_holds_file_a8909d19_u_o0(v_13, a6, a1, a5, a4, a0, a2, a3, a7, x_2);
}
_ => {
let mut t_3: Arc<Vec<Tstrata_types_Check>>;
let mut t_4: Tstrata_types_ErrorKind;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_DomainError;
t_3 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_4 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_5 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_6 = k_strata_kernel_holds_file_a8909d19_u_k28a4d935();
t_7 = k_strata_kernel_holds_refuse_fb6a6ea4_u(t_3, t_4, t_5, t_6);
r_151 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_7)) };
}
}
}
return r_151;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o0(mut v_13: Tstrata_types_PrincipalId, mut a6: Tstd_Option_f944c8a9, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699) -> Tstrata_types_Result_738e0f60 {
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Check;
let mut x_17: Arc<Vec<Tstrata_types_Check>>;
let mut r_19: Tstd_Option_ac72a09a;
let mut x_20: Tstd_Option_ac72a09a;
let mut r_150: Tstrata_types_Result_738e0f60;
let mut r_151: Tstrata_types_Result_738e0f60;
t_14 = k_strata_kernel_holds_file_a8909d19_u_k08b76974();
t_15 = k_strata_kernel_holds_file_a8909d19_u_kb9406d8b();
t_16 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_15, v_13.f_0.clone());
x_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f944c8a9::C0 => {
r_19 = k_strata_kernel_holds_approver_problem_c6c0a820_u(a1.f_5.clone(), a5.f_0.clone());
}
__nm_Tstd_Option_f944c8a9::C1(__f0) => {
r_19 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
}
_ => {
__nm_trap();
}
}
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_150 = k_strata_kernel_holds_file_a8909d19_u_o1(a1, x_17, a4, a0, a2, a3, a5, v_13, a7, x_2, a6);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_146: Arc<String>;
let mut t_147: Tstrata_types_ErrorKind;
let mut t_148: Arc<String>;
let mut t_149: Tstrata_types_DomainError;
v_146 = __f0;
t_147 = k_strata_kernel_holds_file_a8909d19_u_kff279ff7();
t_148 = k_strata_kernel_holds_file_a8909d19_u_k6b1e9161();
t_149 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_147, t_148, v_146);
r_150 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_149)) };
}
_ => {
__nm_trap();
}
}
}
r_151 = r_150;
return r_151;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o1(mut a1: Tstrata_types_TenantState, mut x_17: Arc<Vec<Tstrata_types_Check>>, mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a5: Tstrata_types_CapabilityName, mut v_13: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_21: Tstd_Option_8d0e0e39;
let mut r_23: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_24: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut t_27: Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>;
let mut t_28: Arc<Vec<Tstrata_types_HeldOperation>>;
let mut x_29: Big;
let mut t_30: Big;
let mut t_31: u8;
let mut r_145: Tstrata_types_Result_738e0f60;
let mut r_150: Tstrata_types_Result_738e0f60;
t_21 = a1.f_5.f_23.clone();
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_23 = k_strata_kernel_holds_file_a8909d19_u_ke3d7f03e();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_22: Tstd_Map_1df81b76;
v_22 = __f0;
r_23 = k_std_map_values_074bcf29(v_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_27 = { (Arc::new(move |_a0: Tstrata_types_HeldOperation| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_25(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperation) -> u8>) };
t_28 = k_std_array_filter_006e2f36_u(t_27, x_24);
x_29 = __nm_bofu(((({t_28}.len() as u64)) as u128));
t_30 = k_strata_kernel_holds_MAX_PENDING_HOLDS_9b3aa698(0u8);
t_31 = __nm_ble(t_30, x_29.clone());
if (t_31) != 0 {
let mut t_32: Tstrata_types_ErrorKind;
let mut t_33: Arc<String>;
let mut t_34: Arc<String>;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_DomainError;
t_32 = k_strata_kernel_holds_file_a8909d19_u_k333c4262();
t_33 = k_strata_kernel_holds_file_a8909d19_u_ka3a622f3();
t_34 = __nm_bdec(x_29);
t_35 = k_strata_kernel_holds_file_a8909d19_u_k198988e5();
t_36 = __nm_cat(t_34, &*{t_35});
t_37 = k_strata_kernel_holds_refuse_fb6a6ea4_u(x_17, t_32, t_33, t_36);
r_145 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(t_37)) };
} else {
r_145 = k_strata_kernel_holds_file_a8909d19_u_o2(a4, a0, a2, a3, x_17, a1, a5, v_13, a7, x_2, a6);
}
r_150 = r_145;
return r_150;
}

pub fn k_strata_kernel_holds_file_a8909d19_u_o2(mut a4: Tstrata_types_HeldChange, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut x_17: Arc<Vec<Tstrata_types_Check>>, mut a1: Tstrata_types_TenantState, mut a5: Tstrata_types_CapabilityName, mut v_13: Tstrata_types_PrincipalId, mut a7: Tstd_Option_1e1b3699, mut x_2: Tstd_Option_1e1b3699, mut a6: Tstd_Option_f944c8a9) -> Tstrata_types_Result_738e0f60 {
let mut t_38: Tstrata_types_Intent;
let mut t_39: Tstrata_types_Result_738e0f60;
let mut r_144: Tstrata_types_Result_738e0f60;
let mut r_145: Tstrata_types_Result_738e0f60;
t_38 = k_strata_kernel_holds_intent_of_c57e0e9d(a4.clone());
t_39 = k_strata_kernel_transition_transition_unhe_f2afef14_u(a0.clone(), t_38, a2.clone(), a3);
{ let __nm_s = t_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_40: Tstrata_types_TransitionResult;
let mut x_41: Arc<Vec<Tstrata_types_Check>>;
let mut t_42: Tstrata_kernel_rules_Lookup;
let mut t_43: Tstrata_types_Result_e830d00b;
let mut r_142: Tstrata_types_Result_738e0f60;
v_40 = __f0;
x_41 = k_std_array_concat_a022c4f7_u(x_17, v_40.f_3);
t_42 = Tstrata_kernel_rules_Lookup { f_0: a1.clone(), f_1: a0.f_2 };
t_43 = k_strata_kernel_holds_input_hash_829adf54_u(t_42, a4.clone());
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e830d00b::C0(__f0) => {
let mut v_44: Arc<String>;
let mut t_45: Tstd_Option_8d0e0e39;
let mut r_47: Tstd_Map_1df81b76;
let mut x_48: Tstd_Map_1df81b76;
let mut t_49: Arc<Vec<Tstrata_types_HeldOperationId>>;
let mut t_50: u64;
let mut t_52: u64;
let mut t_53: u64;
let mut x_58: u64;
let mut t_59: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_78: Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>;
let mut t_79: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut t_80: Arc<Vec<Tstd_Tuple2_e6fda874>>;
let mut x_81: Tstd_Map_1df81b76;
let mut t_82: Arc<String>;
let mut t_83: u64;
let mut t_84: Big;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Tstrata_types_Result_07e2054f;
let mut r_91: Tstrata_types_HeldOperationId;
let mut x_92: Tstrata_types_HeldOperationId;
let mut t_93: i64;
let mut t_94: Big;
let mut t_95: i64;
let mut t_96: Big;
let mut x_97: Big;
let mut t_98: Big;
let mut t_99: u8;
let mut r_103: Big;
let mut x_104: Big;
let mut t_105: i64;
let mut x_106: Tstrata_types_Timestamp;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Big;
let mut t_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Arc<String>;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: Arc<String>;
let mut t_122: Arc<String>;
let mut t_123: Tstrata_types_Check;
let mut x_124: Arc<Vec<Tstrata_types_Check>>;
let mut r_128: Tstd_Option_1e1b3699;
let mut x_129: Tstd_Option_1e1b3699;
let mut t_130: Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>;
let mut t_131: Tstrata_types_HoldState;
let mut t_132: Tstd_Option_1e1b3699;
let mut t_133: Tstd_Option_b2614e51;
let mut t_134: Tstd_Option_ac72a09a;
let mut t_135: Tstrata_types_HeldOperation;
let mut t_136: Tstd_Map_1df81b76;
let mut t_137: Tstd_Option_8d0e0e39;
let mut t_138: Tstrata_types_TenantSchema;
let mut t_139: Tstrata_types_Output;
let mut t_140: Tstrata_types_TransitionResult;
v_44 = __f0;
t_45 = a1.f_5.f_23.clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8d0e0e39::C0 => {
r_47 = k_std_map_empty_4fdcabe6();
}
__nm_Tstd_Option_8d0e0e39::C1(__f0) => {
let mut v_46: Tstd_Map_1df81b76;
v_46 = __f0;
r_47 = v_46;
}
_ => {
__nm_trap();
}
}
}
x_48 = r_47;
t_49 = k_std_map_keys_5249b320(x_48.clone());
t_50 = 0u64;
t_52 = 0u64;
t_53 = (t_49.len() as u64);
'l_L_54: loop {
__nm_tick("strata.kernel.holds.file");
let mut t_51: Tstrata_types_HeldOperationId;
let mut x_55: u64;
let mut t_56: u8;
let mut r_57: u64;
if ((((t_52) >= (t_53)) as u8)) != 0 {
break 'l_L_54;
} else {
}
t_51 = t_49[__nm_ix(t_52)].clone();
x_55 = k_strata_kernel_holds_number_of_8700ed1c(t_51);
t_56 = (((t_50) < (x_55)) as u8);
if (t_56) != 0 {
r_57 = x_55;
} else {
r_57 = t_50;
}
t_50 = r_57;
t_52 = (t_52).wrapping_add(1u64);
}
x_58 = t_50;
t_59 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_78 = { let __c0 = x_58; let __c1 = a2.clone(); (Arc::new(move |_a0: Tstd_Tuple2_e6fda874| -> u8 { k_strata_kernel_holds_file_a8909d19_u_l_60(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_e6fda874) -> u8>) };
t_79 = k_std_map_entries_8e3646ce(x_48);
t_80 = k_std_array_filter_3eb33eb5_u(t_78, t_79);
x_81 = k_std_map_of_entries_752415e7_u(t_59, t_80);
t_82 = k_strata_kernel_holds_file_a8909d19_u_k2cc1ff61();
t_83 = (x_58).wrapping_add(1u64);
if ((((t_83) < (x_58)) as u8)) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("u64 overflow"))});
} else {
}
t_84 = __nm_bofu(((t_83) as u128));
t_85 = __nm_bdec(t_84);
t_86 = __nm_cat(t_82, &*{t_85});
t_87 = k_strata_kernel_model_HeldOperationId_new_11c7084d(t_86);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_07e2054f::C0(__f0) => {
let mut v_88: Tstrata_types_HeldOperationId;
v_88 = __f0;
r_91 = v_88;
}
__nm_Tstrata_types_Result_07e2054f::C1(__f0) => {
let mut r_90: Tstrata_types_HeldOperationId;
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("h-<n> is a hold id"))});
r_91 = r_90;
}
_ => {
__nm_trap();
}
}
}
x_92 = r_91;
t_93 = a2.f_3.f_0.clone();
t_94 = __nm_bofs(((t_93) as i128));
t_95 = k_strata_kernel_holds_HOLD_LIFETIME_MS_9701f018(0u8);
t_96 = __nm_bofs(((t_95) as i128));
x_97 = __nm_badd(t_94, t_96);
t_98 = Big::S(9223372036854775807i64);
t_99 = __nm_blt(t_98, x_97.clone());
if (t_99) != 0 {
r_103 = Big::S(9223372036854775807i64);
} else {
let mut t_100: Big;
let mut t_101: u8;
let mut r_102: Big;
t_100 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
t_101 = __nm_blt(x_97.clone(), t_100);
if (t_101) != 0 {
r_102 = k_strata_kernel_holds_file_a8909d19_u_k458e5e7d();
} else {
r_102 = x_97;
}
r_103 = r_102;
}
x_104 = r_103;
if (((__nm_blt(x_104.clone(), Big::S(-9223372036854775808i64))) | (__nm_blt(Big::S(9223372036854775807i64), x_104.clone())))) != 0 {
__nm_fail("strata.kernel.holds.file", &*{Arc::new(String::from("i64 out of range"))});
} else {
}
t_105 = ((__nm_btos(x_104)) as i64);
x_106 = Tstrata_types_Timestamp { f_0: t_105 };
t_107 = k_strata_kernel_holds_file_a8909d19_u_k3515895d();
t_108 = k_strata_kernel_holds_file_a8909d19_u_k5aaebd1e();
t_109 = k_strata_kernel_holds_file_a8909d19_u_kfd40b843();
t_110 = k_strata_kernel_holds_intent_name_02dcf8c8(a4.clone());
t_111 = k_strata_kernel_holds_file_a8909d19_u_ke791b547();
t_112 = k_strata_kernel_holds_file_a8909d19_u_kcd049a68();
t_113 = __nm_bofs(((x_106.f_0.clone()) as i128));
t_114 = __nm_bdec(t_113);
t_115 = __nm_cat(t_112, &*{t_114});
t_116 = __nm_cat(a5.f_0.clone(), &*{t_115});
t_117 = __nm_cat(t_111, &*{t_116});
t_118 = __nm_cat(t_110, &*{t_117});
t_119 = __nm_cat(t_109, &*{t_118});
t_120 = __nm_cat(v_13.f_0.clone(), &*{t_119});
t_121 = __nm_cat(t_108, &*{t_120});
t_122 = __nm_cat(x_92.f_0.clone(), &*{t_121});
t_123 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(t_107, t_122);
x_124 = { let mut __t = x_41; let __v = t_123; __nm_push("strata.kernel.holds.file", &mut __t, __v); __t };
{ let __nm_s = a7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut r_126: Tstd_Option_1e1b3699;
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_126 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
r_126 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_13.clone())) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_126;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_127: Tstrata_types_PrincipalId;
v_127 = __f0;
r_128 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_127)) };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
t_130 = { (Arc::new(move |_a0: Tstrata_types_HeldOperationId| -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering> { k_strata_types_HeldOperationId_cmp_996c561b(_a0) }) as Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Arc<dyn Fn(Tstrata_types_HeldOperationId) -> Tstd_Ordering>>) };
t_131 = k_strata_kernel_holds_file_a8909d19_u_k5e1bf241();
t_132 = k_strata_kernel_holds_file_a8909d19_u_k380c3197();
t_133 = k_strata_kernel_holds_file_a8909d19_u_k701dabcd();
t_134 = k_strata_kernel_holds_file_a8909d19_u_k1a3b3189();
t_135 = Tstrata_types_HeldOperation { f_0: x_92.clone(), f_1: a6, f_2: a5.clone(), f_3: a4, f_4: v_13, f_5: x_129, f_6: a2.f_3, f_7: x_106.clone(), f_8: v_44, f_9: 1u64, f_10: t_131, f_11: t_132, f_12: t_133, f_13: t_134, f_14: x_2 };
t_136 = k_std_map_insert_391452eb_u(t_130, x_81, x_92.clone(), t_135);
t_137 = Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C1(t_136)) };
t_138 = Tstrata_types_TenantSchema { f_23: t_137, ..a1.f_5.clone() };
t_139 = Tstrata_types_Output { v: Arc::new(__nm_Tstrata_types_Output::C11(x_92, a5, x_106)) };
t_140 = k_strata_kernel_holds_schema_transition_47fcf75e_u(a1, t_138, x_124, t_139);
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(t_140)) };
}
__nm_Tstrata_types_Result_e830d00b::C1(__f0) => {
let mut v_141: Tstrata_types_DomainError;
v_141 = __f0;
r_142 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_141)) };
}
_ => {
__nm_trap();
}
}
}
r_144 = r_142;
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_143: Tstrata_types_DomainError;
v_143 = __f0;
r_144 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_143)) };
}
_ => {
__nm_trap();
}
}
}
r_145 = r_144;
return r_145;
}

pub fn k_strata_kernel_transition_decide_intent_e70eb5f4_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_12: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u(a0.clone(), a1.clone(), a2, a3, a4);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
let mut t_2: Tstrata_types_Result_bf6b37d9;
let mut r_10: Tstrata_types_Result_0c0a3f10;
v_1 = __f0;
t_2 = k_strata_kernel_append_only_guard_35a2ce08_u(a0.clone(), a1, v_1.f_0.clone());
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_4: Tstd_Tuple2_e69f42ba;
let mut r_8: Tstrata_types_Result_0c0a3f10;
t_4 = k_strata_kernel_summary_maintain_32b32b98_u(a0, v_1.f_0);
{ let __nm_s = t_4.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_6: Tstd_Tuple2_4c634254;
t_6 = Tstd_Tuple2_4c634254 { f_0: t_4.f_1, f_1: v_1.f_1 };
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_6)) };
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_7: Tstrata_types_DomainError;
v_7 = __f0;
r_8 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_7)) };
}
_ => {
__nm_trap();
}
}
}
r_10 = r_8;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_9: Tstrata_types_DomainError;
v_9 = __f0;
r_10 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_9)) };
}
_ => {
__nm_trap();
}
}
}
r_12 = r_10;
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_11: Tstrata_types_DomainError;
v_11 = __f0;
r_12 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_11)) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_0: u8;
let mut t_1: u8;
let mut r_516: Tstrata_types_Result_0c0a3f10;
t_0 = k_strata_types_TenantId_eq_dc38ce95_u(a0.f_0.clone(), a2.f_0.clone());
t_1 = ((t_0) ^ (1u8));
if (t_1) != 0 {
let mut t_2: Tstrata_types_ErrorKind;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_DomainError;
t_2 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_3 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_4 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k82e6bbfa();
t_5 = a0.f_0.f_0;
t_6 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k6dacb3dd();
t_7 = a2.f_0.f_0;
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = __nm_cat(t_5, &*{t_8});
t_10 = __nm_cat(t_4, &*{t_9});
t_11 = k_strata_kernel_transition_refuse_021db25a_u(t_2, t_3, t_10);
r_516 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_11)) };
} else {
r_516 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(a1, a2, a0, a3, a4);
}
return r_516;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o0(mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut t_12: Tstrata_types_Result_bf6b37d9;
let mut r_515: Tstrata_types_Result_0c0a3f10;
let mut r_516: Tstrata_types_Result_0c0a3f10;
t_12 = k_strata_kernel_transition_refuse_reserved_96e57e9b_u(a1.clone(), a2.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_515 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(a1, a0, a2, a3, a4);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_514: Tstrata_types_DomainError;
v_514 = __f0;
r_515 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_514)) };
}
_ => {
__nm_trap();
}
}
}
r_516 = r_515;
return r_516;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o1(mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8) -> Tstrata_types_Result_0c0a3f10 {
let mut r_83: Tstd_Option_5aae9829;
let mut x_84: Tstd_Option_5aae9829;
let mut r_89: Tstd_Option_1e1b3699;
let mut r_513: Tstrata_types_Result_0c0a3f10;
let mut r_515: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut v_14: Arc<String>;
let mut v_15: Tstrata_types_PrincipalId;
let mut t_16: Tstd_Tuple2_5c9deaf4;
v_14 = __f0.clone();
v_15 = __f1.clone();
t_16 = Tstd_Tuple2_5c9deaf4 { f_0: v_14, f_1: v_15 };
r_83 = Tstd_Option_5aae9829 { v: Arc::new(__nm_Tstd_Option_5aae9829::C1(t_16)) };
}
_ => {
r_83 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k5647ee8a();
}
}
}
x_84 = r_83;
{ let __nm_s = x_84.clone();
match &*__nm_s.v {
__nm_Tstd_Option_5aae9829::C0 => {
r_89 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut v_85: Tstd_Tuple2_5c9deaf4;
let mut t_86: Tstd_Option_ac72a09a;
let mut r_88: Tstd_Option_1e1b3699;
v_85 = __f0.clone();
t_86 = k_strata_kernel_agents_agent_named_60dd6bb0(v_85.f_1.clone());
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_88 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_88 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_85.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_89;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_513 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(a0, x_84, a2, a3, a4, a1);
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_505: Tstrata_types_PrincipalId;
let mut t_506: Tstrata_types_ErrorKind;
let mut t_507: Arc<String>;
let mut t_508: Arc<String>;
let mut t_509: Arc<String>;
let mut t_510: Arc<String>;
let mut t_511: Arc<String>;
let mut t_512: Tstrata_types_DomainError;
v_505 = __f0;
t_506 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke1d7f392();
t_507 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k937f09b2();
t_508 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb2b872a9();
t_509 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kadfc43c2();
t_510 = __nm_cat(v_505.f_0, &*{t_509});
t_511 = __nm_cat(t_508, &*{t_510});
t_512 = k_strata_kernel_transition_refuse_021db25a_u(t_506, t_507, t_511);
r_513 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_512)) };
}
_ => {
__nm_trap();
}
}
}
r_515 = r_513;
return r_515;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(mut v_101: Tstrata_types_TenantState, mut a0: Tstrata_types_State, mut a2: Tstrata_types_Context, mut a1: Tstrata_types_Intent, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut x_145: Tstrata_kernel_rules_Lookup;
let mut x_146: Tstrata_kernel_transition_Draft;
let mut r_492: Tstrata_types_Result_0c0a3f10;
let mut r_494: Tstrata_types_Result_0c0a3f10;
x_145 = Tstrata_kernel_rules_Lookup { f_0: v_101.clone(), f_1: a0.f_2.clone() };
x_146 = k_strata_kernel_transition_Draft_new_92826f61_u(v_101.clone(), a2.clone(), x_145.clone());
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C0(__f0, __f1) => {
let mut r_149: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("handled above"))});
r_492 = r_149;
}
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
let mut v_150: Arc<Vec<Tstrata_types_SchemaChange>>;
let mut v_151: Tstd_Option_5fb31810;
let mut v_152: Tstrata_types_ExistingData;
v_150 = __f0;
v_151 = __f1;
v_152 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o11(x_146, x_145, v_150, v_151, v_152, a3, a2);
}
__nm_Tstrata_types_Intent::C2(__f0, __f1) => {
let mut v_163: Tstrata_types_PrincipalId;
let mut v_164: Tstrata_types_RoleId;
v_163 = __f0;
v_164 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o12(x_146, v_163, v_164, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C3(__f0, __f1, __f2, __f3) => {
let mut v_175: Tstrata_types_PrincipalId;
let mut v_176: Tstrata_types_RoleId;
let mut v_177: Tstrata_types_ObjectTypeId;
let mut v_178: Tstrata_types_Expr;
v_175 = __f0;
v_176 = __f1;
v_177 = __f2;
v_178 = __f3;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o13(x_146, v_175, v_176, v_177, v_178, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C4(__f0, __f1) => {
let mut v_189: Tstrata_types_PrincipalId;
let mut v_190: Tstrata_types_RoleId;
v_189 = __f0;
v_190 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o14(x_146, v_189, v_190, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C5(__f0, __f1) => {
let mut v_201: Tstrata_types_TeamId;
let mut v_202: Arc<String>;
v_201 = __f0;
v_202 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o15(x_146, v_201, v_202, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C6(__f0, __f1) => {
let mut v_213: Tstrata_types_TeamId;
let mut v_214: Tstrata_types_RoleId;
v_213 = __f0;
v_214 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o16(x_146, v_213, v_214, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C7(__f0, __f1) => {
let mut v_225: Tstrata_types_TeamId;
let mut v_226: Tstrata_types_RoleId;
v_225 = __f0;
v_226 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o17(x_146, v_225, v_226, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C8(__f0, __f1) => {
let mut v_237: Tstrata_types_TeamId;
let mut v_238: Tstrata_types_PrincipalId;
v_237 = __f0;
v_238 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o18(x_146, v_237, v_238, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C9(__f0, __f1) => {
let mut v_249: Tstrata_types_TeamId;
let mut v_250: Tstrata_types_PrincipalId;
v_249 = __f0;
v_250 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o19(x_146, v_249, v_250, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C10(__f0, __f1, __f2) => {
let mut v_261: Tstrata_types_InvitationId;
let mut v_262: Arc<String>;
let mut v_263: Tstd_Set_a4e5261e;
v_261 = __f0;
v_262 = __f1;
v_263 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o20(x_146, v_261, v_262, v_263, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C11(__f0) => {
let mut v_274: Tstrata_types_InvitationId;
v_274 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o21(x_146, v_274, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C12(__f0) => {
let mut v_285: Tstrata_types_InvitationId;
v_285 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o22(x_146, v_285, x_145, a2, a3);
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_296: Tstrata_types_ObjectTypeId;
let mut v_297: Tstd_Map_53439446;
v_296 = __f0;
v_297 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o23(x_146, x_145, v_296, v_297, a2, a3);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_308: Tstrata_types_ObjectTypeId;
let mut v_309: Tstrata_types_RecordId;
let mut v_310: Tstd_Map_53439446;
let mut v_311: Tstd_Option_dc91a3d8;
v_308 = __f0;
v_309 = __f1;
v_310 = __f2;
v_311 = __f3;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o24(x_146, x_145, v_308, v_309, v_310, v_311, a2, a3);
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
let mut v_322: Tstrata_types_ObjectTypeId;
let mut v_323: Tstrata_types_RecordId;
let mut v_324: Tstd_Option_dc91a3d8;
v_322 = __f0;
v_323 = __f1;
v_324 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o25(x_146, x_145, v_322, v_323, v_324, a2, a3);
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
let mut v_335: Tstrata_types_PrincipalId;
let mut v_336: Tstd_Option_e247e6e2;
let mut v_337: Tstd_Option_9c2dd50d;
let mut v_338: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut v_339: Arc<Vec<Tstrata_types_InvitationId>>;
v_335 = __f0;
v_336 = __f1;
v_337 = __f2;
v_338 = __f3;
v_339 = __f4;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o26(x_146, x_145, v_335, v_336, v_337, v_338, v_339, a2, a3);
}
__nm_Tstrata_types_Intent::C17(__f0, __f1, __f2, __f3, __f4) => {
let mut v_350: Tstrata_types_SettingId;
let mut v_351: Tstrata_types_SettingLevel;
let mut v_352: Tstd_Option_55a4d743;
let mut v_353: Tstd_Option_c822ccc5;
let mut v_354: u64;
v_350 = __f0;
v_351 = __f1;
v_352 = __f2;
v_353 = __f3;
v_354 = __f4;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o27(v_101, a2, v_350, v_351, v_352, v_353, v_354, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_369: Tstrata_types_TenantOperationId;
let mut v_370: Tstd_Map_7ba94ddd;
let mut v_371: Arc<String>;
let mut x_372: Tstrata_types_Result_738e0f60;
let mut r_375: Tstrata_types_Result_738e0f60;
let mut r_379: Tstrata_types_Result_0c0a3f10;
v_369 = __f0;
v_370 = __f1;
v_371 = __f2;
x_372 = k_strata_kernel_operations_invoke_e24596bf_u(v_101, a0.f_2, a2.clone(), v_369, v_370, v_371);
{ let __nm_s = x_372;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_373: Tstrata_types_TransitionResult;
v_373 = __f0;
r_375 = k_strata_kernel_triggers_after_decision_22e27e8d_u(x_145, a2, v_373);
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_374: Tstrata_types_DomainError;
v_374 = __f0;
r_375 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_374)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_375;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_376: Tstrata_types_TransitionResult;
let mut t_377: Tstd_Tuple2_4c634254;
v_376 = __f0;
t_377 = Tstd_Tuple2_4c634254 { f_0: v_376, f_1: a3 };
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_377)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_378: Tstrata_types_DomainError;
v_378 = __f0;
r_379 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_378)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_379;
}
__nm_Tstrata_types_Intent::C19(__f0) => {
let mut v_380: Arc<Vec<Tstrata_types_LedgerPostingRequest>>;
v_380 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o28(a0, v_380, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
let mut v_395: Tstrata_types_LedgerTransaction;
v_395 = __f0;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o29(a0, v_395, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
let mut v_410: Tstrata_types_LedgerUnit;
let mut v_411: Tstrata_types_Timestamp;
v_410 = __f0;
v_411 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o30(a0, v_410, v_411, a2, x_146, x_145, a3);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
let mut v_426: Tstrata_types_ObjectTypeId;
let mut v_427: Arc<Vec<Tstrata_types_RecordId>>;
v_426 = __f0;
v_427 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o31(x_145, a2, v_426, v_427, x_146, a3);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
let mut v_442: Tstrata_types_ObjectTypeId;
let mut v_443: Tstd_Option_9c2dd50d;
v_442 = __f0;
v_443 = __f1;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o32(x_145, v_101, a2, v_442, v_443, x_146, a3);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
let mut v_461: Tstrata_types_HeldChange;
let mut v_462: Tstrata_types_CapabilityName;
let mut v_463: Tstd_Option_1e1b3699;
let mut t_464: Tstd_Option_f944c8a9;
let mut t_465: Tstrata_types_Result_738e0f60;
let mut r_469: Tstrata_types_Result_0c0a3f10;
v_461 = __f0;
v_462 = __f1;
v_463 = __f2;
t_464 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
t_465 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_461, v_462, t_464, v_463);
{ let __nm_s = t_465;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_466: Tstrata_types_TransitionResult;
let mut t_467: Tstd_Tuple2_4c634254;
v_466 = __f0;
t_467 = Tstd_Tuple2_4c634254 { f_0: v_466, f_1: a3 };
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_467)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_468: Tstrata_types_DomainError;
v_468 = __f0;
r_469 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_468)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_469;
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
let mut v_470: Tstrata_types_HeldOperationId;
let mut v_471: Tstrata_types_HoldDecision;
let mut v_472: u64;
let mut v_473: Tstd_Option_ac72a09a;
let mut t_474: Tstrata_types_Result_738e0f60;
let mut r_478: Tstrata_types_Result_0c0a3f10;
v_470 = __f0;
v_471 = __f1;
v_472 = __f2;
v_473 = __f3;
t_474 = k_strata_kernel_holds_decide_2123c8c5_u(a0, v_101, a2, a3.clone(), v_470, v_471, v_472, v_473);
{ let __nm_s = t_474;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_475: Tstrata_types_TransitionResult;
let mut t_476: Tstd_Tuple2_4c634254;
v_475 = __f0;
t_476 = Tstd_Tuple2_4c634254 { f_0: v_475, f_1: a3 };
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_476)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_477: Tstrata_types_DomainError;
v_477 = __f0;
r_478 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_477)) };
}
_ => {
__nm_trap();
}
}
}
r_492 = r_478;
}
__nm_Tstrata_types_Intent::C26(__f0, __f1, __f2) => {
let mut v_479: Tstrata_types_PrincipalId;
let mut v_480: Tstrata_types_RoleId;
let mut v_481: Tstrata_types_ObjectTypeId;
v_479 = __f0;
v_480 = __f1;
v_481 = __f2;
r_492 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o33(x_146, v_479, v_480, v_481, x_145, a2, a3);
}
_ => {
__nm_trap();
}
}
}
r_494 = r_492;
return r_494;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o2(mut a0: Tstrata_types_State, mut x_84: Tstd_Option_5aae9829, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook, mut a4: u8, mut a1: Tstrata_types_Intent) -> Tstrata_types_Result_0c0a3f10 {
let mut r_504: Tstrata_types_Result_0c0a3f10;
let mut r_513: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = a0.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o3(x_84, a2, a3);
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_101: Tstrata_types_TenantState;
v_101 = __f0.clone();
r_504 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(x_84, v_101, a2, a4, a1, a0, a3);
}
_ => {
__nm_trap();
}
}
}
r_513 = r_504;
return r_513;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o4(mut x_84: Tstd_Option_5aae9829, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_503: Tstrata_types_Result_0c0a3f10;
let mut r_504: Tstrata_types_Result_0c0a3f10;
{ let __nm_s = x_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5aae9829::C0 => {
r_503 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(v_101, a2, a4, a1, a0, a3);
}
__nm_Tstd_Option_5aae9829::C1(__f0) => {
let mut t_499: Tstrata_types_ErrorKind;
let mut t_500: Arc<String>;
let mut t_501: Arc<String>;
let mut t_502: Tstrata_types_DomainError;
t_499 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k7d67a22f();
t_500 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k591bfde1();
t_501 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_ke03e263b();
t_502 = k_strata_kernel_transition_refuse_021db25a_u(t_499, t_500, t_501);
r_503 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_502)) };
}
_ => {
__nm_trap();
}
}
}
r_504 = r_503;
return r_504;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o5(mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a4: u8, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut t_102: u8;
let mut t_103: u8;
let mut r_497: Tstrata_types_Result_0c0a3f10;
let mut r_503: Tstrata_types_Result_0c0a3f10;
t_102 = k_strata_types_TenantId_eq_dc38ce95_u(v_101.f_0.clone(), a2.f_0.clone());
t_103 = ((t_102) ^ (1u8));
if (t_103) != 0 {
let mut t_104: Tstrata_types_ErrorKind;
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Tstrata_types_DomainError;
t_104 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0a9b27af();
t_105 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k697ef80c();
t_106 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_kb39595ce();
t_107 = k_strata_kernel_transition_refuse_021db25a_u(t_104, t_105, t_106);
r_497 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(t_107)) };
} else {
r_497 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(a4, a2, v_101, a1, a0, a3);
}
r_503 = r_497;
return r_503;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o6(mut a4: u8, mut a2: Tstrata_types_Context, mut v_101: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_130: Tstd_Option_db2de815;
let mut r_496: Tstrata_types_Result_0c0a3f10;
let mut r_497: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(a2.clone(), v_101.clone(), a1.clone(), a0.clone(), a3.clone());
} else {
r_130 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_130;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_496 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(a4, a1, v_101, a2, a0, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_495: Tstrata_types_Result_0c0a3f10;
v_495 = __f0;
r_496 = v_495;
}
_ => {
__nm_trap();
}
}
}
r_497 = r_496;
return r_497;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o7(mut a2: Tstrata_types_Context, mut v_101: Tstrata_types_TenantState, mut a1: Tstrata_types_Intent, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut r_129: Tstd_Option_db2de815;
let mut r_130: Tstd_Option_db2de815;
{ let __nm_s = a2.f_9.clone();
match &*__nm_s.v {
__nm_Tstd_Option_b1f4c429::C0 => {
r_129 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_b1f4c429::C1(__f0) => {
let mut v_108: Tstrata_types_AgentCall;
let mut t_109: Tstrata_types_Result_43d5a869;
let mut r_128: Tstd_Option_db2de815;
v_108 = __f0.clone();
t_109 = k_strata_kernel_agents_gate_3956e953_u(v_101.clone(), a2.clone(), v_108, a1.clone());
{ let __nm_s = t_109;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_43d5a869::C0(__f0) => {
let mut v_110: Tstrata_kernel_agents_Gate;
let mut r_125: Tstd_Option_db2de815;
v_110 = __f0;
{ let __nm_s = v_110;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_agents_Gate::C0 => {
r_125 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstrata_kernel_agents_Gate::C1(__f0) => {
let mut v_111: Tstrata_types_CapabilityName;
let mut t_112: Tstd_Option_78041ebc;
let mut r_124: Tstrata_types_Result_0c0a3f10;
v_111 = __f0;
t_112 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
let mut r_113: Tstrata_types_Result_0c0a3f10;
__nm_fail("strata.kernel.transition.decide_unguarded", &*{Arc::new(String::from("the gate holds a holdable change"))});
r_124 = r_113;
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_114: Tstrata_types_HeldChange;
let mut t_115: Tstd_Option_e1c79640;
let mut r_117: Tstd_Option_f944c8a9;
let mut t_118: Tstd_Option_1e1b3699;
let mut t_119: Tstrata_types_Result_738e0f60;
let mut r_123: Tstrata_types_Result_0c0a3f10;
v_114 = __f0;
t_115 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_114.clone());
{ let __nm_s = t_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_117 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k2e0b8a02();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_116: Tstrata_types_HoldRule;
v_116 = __f0;
r_117 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_116.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_118 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_119 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_114, v_111, r_117, t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_120: Tstrata_types_TransitionResult;
let mut t_121: Tstd_Tuple2_4c634254;
v_120 = __f0;
t_121 = Tstd_Tuple2_4c634254 { f_0: v_120, f_1: a3 };
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_121)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_122: Tstrata_types_DomainError;
v_122 = __f0;
r_123 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_122)) };
}
_ => {
__nm_trap();
}
}
}
r_124 = r_123;
}
_ => {
__nm_trap();
}
}
}
r_125 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_124)) };
}
_ => {
__nm_trap();
}
}
}
r_128 = r_125;
}
__nm_Tstrata_types_Result_43d5a869::C1(__f0) => {
let mut v_126: Tstrata_types_DomainError;
let mut t_127: Tstrata_types_Result_0c0a3f10;
v_126 = __f0;
t_127 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_126)) };
r_128 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(t_127)) };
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
return r_130;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o8(mut a4: u8, mut a1: Tstrata_types_Intent, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
let mut r_144: Tstd_Option_db2de815;
let mut r_494: Tstrata_types_Result_0c0a3f10;
let mut r_496: Tstrata_types_Result_0c0a3f10;
if (a4) != 0 {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(a1.clone(), v_101.clone(), a2.clone(), a0.clone(), a3.clone());
} else {
r_144 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
{ let __nm_s = r_144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_db2de815::C0 => {
r_494 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o10(v_101, a0, a2, a1, a3);
}
__nm_Tstd_Option_db2de815::C1(__f0) => {
let mut v_493: Tstrata_types_Result_0c0a3f10;
v_493 = __f0;
r_494 = v_493;
}
_ => {
__nm_trap();
}
}
}
r_496 = r_494;
return r_496;
}

pub fn k_strata_kernel_transition_decide_unguarde_5a2bc332_u_o9(mut a1: Tstrata_types_Intent, mut v_101: Tstrata_types_TenantState, mut a2: Tstrata_types_Context, mut a0: Tstrata_types_State, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstd_Option_db2de815 {
let mut t_131: Tstd_Option_78041ebc;
let mut r_143: Tstd_Option_db2de815;
let mut r_144: Tstd_Option_db2de815;
t_131 = k_strata_kernel_holds_change_of_433a459d(a1);
{ let __nm_s = t_131;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_78041ebc::C0 => {
r_143 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_78041ebc::C1(__f0) => {
let mut v_132: Tstrata_types_HeldChange;
let mut t_133: Tstd_Option_e1c79640;
let mut r_142: Tstd_Option_db2de815;
v_132 = __f0;
t_133 = k_strata_kernel_holds_rule_holding_1b376d7c_u(v_101.clone(), a2.clone(), v_132.clone());
{ let __nm_s = t_133;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e1c79640::C0 => {
r_142 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k0cf8151f();
}
__nm_Tstd_Option_e1c79640::C1(__f0) => {
let mut v_134: Tstrata_types_HoldRule;
let mut t_135: Tstd_Option_f944c8a9;
let mut t_136: Tstd_Option_1e1b3699;
let mut t_137: Tstrata_types_Result_738e0f60;
let mut r_141: Tstrata_types_Result_0c0a3f10;
v_134 = __f0;
t_135 = Tstd_Option_f944c8a9 { v: Arc::new(__nm_Tstd_Option_f944c8a9::C1(v_134.f_0)) };
t_136 = k_strata_kernel_transition_decide_unguarde_5a2bc332_u_k246f7791();
t_137 = k_strata_kernel_holds_file_a8909d19_u(a0, v_101, a2, a3.clone(), v_132, v_134.f_4, t_135, t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_738e0f60::C0(__f0) => {
let mut v_138: Tstrata_types_TransitionResult;
let mut t_139: Tstd_Tuple2_4c634254;
v_138 = __f0;
t_139 = Tstd_Tuple2_4c634254 { f_0: v_138, f_1: a3 };
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C0(t_139)) };
}
__nm_Tstrata_types_Result_738e0f60::C1(__f0) => {
let mut v_140: Tstrata_types_DomainError;
v_140 = __f0;
r_141 = Tstrata_types_Result_0c0a3f10 { v: Arc::new(__nm_Tstrata_types_Result_0c0a3f10::C1(v_140)) };
}
_ => {
__nm_trap();
}
}
}
r_142 = Tstd_Option_db2de815 { v: Arc::new(__nm_Tstd_Option_db2de815::C1(r_141)) };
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
return r_144;
}

pub fn k_strata_kernel_transition_transition_3bc2a4c6_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstd_Map_59c400e5;
let mut t_1: Tstd_Map_3fb0a56e;
let mut t_2: Tstd_Map_f6f6da5f;
let mut t_3: Tstrata_kernel_evolution_PinBook;
let mut t_4: Tstrata_types_Result_0c0a3f10;
let mut r_7: Tstrata_types_Result_738e0f60;
t_0 = k_std_map_empty_8547e1e9();
t_1 = k_std_map_empty_1508a53d();
t_2 = k_std_map_empty_4822490b();
t_3 = Tstrata_kernel_evolution_PinBook { f_0: t_0, f_1: t_1, f_2: t_2 };
t_4 = k_strata_kernel_transition_transition_pinn_cb4d19b3_u(a0, a1, a2, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_5: Tstd_Tuple2_4c634254;
v_5 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_5.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_6: Tstrata_types_DomainError;
v_6 = __f0;
r_7 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_kernel_transition_transition_pinn_cb4d19b3_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_0c0a3f10 {
return k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 1u8);
}

pub fn k_strata_kernel_transition_transition_unhe_f2afef14_u(mut a0: Tstrata_types_State, mut a1: Tstrata_types_Intent, mut a2: Tstrata_types_Context, mut a3: Tstrata_kernel_evolution_PinBook) -> Tstrata_types_Result_738e0f60 {
let mut t_0: Tstrata_types_Result_0c0a3f10;
let mut r_3: Tstrata_types_Result_738e0f60;
t_0 = k_strata_kernel_transition_decide_intent_e70eb5f4_u(a0, a1, a2, a3, 0u8);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c0a3f10::C0(__f0) => {
let mut v_1: Tstd_Tuple2_4c634254;
v_1 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C0(v_1.f_0)) };
}
__nm_Tstrata_types_Result_0c0a3f10::C1(__f0) => {
let mut v_2: Tstrata_types_DomainError;
v_2 = __f0;
r_3 = Tstrata_types_Result_738e0f60 { v: Arc::new(__nm_Tstrata_types_Result_738e0f60::C1(v_2)) };
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

