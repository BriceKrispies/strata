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
use nmk_strata_kernel_agents_cyc_7::*;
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

pub fn k_strata_kernel_segments_count_plan_f0a52508(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> { k_strata_kernel_segments_count_plan_f0a52508_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_0(mut cp_30: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan> {
return { let __c0 = cp_30; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_kernel_segments_CountPlan { k_strata_kernel_segments_count_plan_f0a52508_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan>) };
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_24: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_CountPlan {
let mut x_3: Tstrata_kernel_segments_Reads;
let mut t_4: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_5: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_6: Arc<Vec<Tstrata_types_FieldId>>;
let mut x_7: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_21: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_22: u8;
let mut t_23: u8;
let mut t_25: Tstrata_types_Action;
let mut t_26: Tstrata_types_Resource;
let mut t_27: u8;
let mut t_28: u8;
let mut r_29: Tstrata_kernel_segments_CountPlan;
x_3 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_2.f_5.clone(), a0.clone());
t_4 = k_std_set_elements_78e553b6(x_3.f_0);
t_5 = k_strata_kernel_segments_count_plan_f0a52508_k87567ba8();
t_6 = { let mut __t = t_5; let __v = a0.f_9; __nm_push("strata.kernel.segments.count_plan", &mut __t, __v); __t };
x_7 = k_std_array_concat_02eb6597_u(t_4, t_6);
t_21 = { let __c0 = cp_2.f_5.clone(); let __c1 = a0.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_count_plan_f0a52508_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_22 = k_std_array_any_5fb98682_u(t_21, x_7);
t_23 = ((t_22) ^ (1u8));
t_25 = __nm_cd8553772cad69445();
t_26 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(a0.f_2)) };
t_27 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_2, cp_24, t_25, t_26);
t_28 = ((t_23) & (t_27));
if (t_28) != 0 {
r_29 = __nm_c0eb429d6e86eaeb8();
} else {
r_29 = __nm_c413ac458c7895ab9();
}
return r_29;
}

pub fn k_strata_kernel_segments_count_plan_f0a52508_l_8(mut cp_9: Tstrata_types_TenantSchema, mut cp_11: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_10: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_c840c1c2;
let mut r_20: u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_72d7be2b_u(t_10, cp_9.f_1, cp_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_13: Tstrata_types_ObjectTypeDef;
let mut t_14: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_0e9265c3;
let mut r_19: u8;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_57f6cd71_u(t_14, v_13.f_2, a0);
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_16: Tstrata_types_FieldDef;
let mut r_18: u8;
v_16 = __f0;
{ let __nm_s = v_16.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_18 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_18 = 1u8;
}
_ => {
__nm_trap();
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
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
return r_20;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_targets_b0650388_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>>) };
}

fn k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e__nm_init() -> Tstrata_kernel_segments_Evaluation {
let mut t_0: Tstd_Option_b2614e51;
let mut t_1: Arc<Vec<Tstrata_types_RecordId>>;
t_0 = __nm_c1fc3093bbf8bbf02();
t_1 = Arc::new(Vec::<Tstrata_types_RecordId>::new());
return Tstrata_kernel_segments_Evaluation { f_0: 0u8, f_1: t_0, f_2: t_1 };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e() -> Tstrata_kernel_segments_Evaluation { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e, k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e__nm_init)) }

fn k_strata_kernel_segments_decide_targets_b0650388_k95abd524__nm_init() -> Tstrata_kernel_segments_Decided {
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
let mut t_12: Tstrata_kernel_segments_SegmentWrite;
let mut t_13: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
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
t_12 = Tstrata_kernel_segments_SegmentWrite { f_0: t_0, f_1: t_1, f_2: t_2, f_3: t_3, f_4: t_4, f_5: t_5, f_6: t_6, f_7: t_7, f_8: t_8, f_9: t_9, f_10: t_10, f_11: t_11 };
t_13 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_14 = Arc::new(Vec::<Tstrata_types_Check>::new());
return Tstrata_kernel_segments_Decided { f_0: t_12, f_1: t_13, f_2: t_14 };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_k95abd524() -> Tstrata_kernel_segments_Decided { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_decide_targets_b0650388_k95abd524, k_strata_kernel_segments_decide_targets_b0650388_k95abd524__nm_init)) }

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_0(mut cp_404: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = a0; let __c1 = cp_404; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_targets_b0650388_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_1(mut cp_402: Tstrata_types_State, mut cp_403: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_402; let __c1 = a0; let __c2 = cp_403; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_targets_b0650388_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_2(mut cp_399: Tstrata_types_State, mut cp_400: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_401: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_399; let __c1 = a0; let __c2 = cp_400; let __c3 = cp_401; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_targets_b0650388_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3(mut cp_4: Tstrata_types_State, mut cp_10: Tstrata_kernel_segments_Rows, mut cp_11: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_33: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
let mut r_398: Tstrata_types_Result_3861bb73;
{ let __nm_s = cp_4.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_5: Tstrata_types_ErrorKind;
let mut t_6: Tstrata_types_DomainError;
t_5 = __nm_cf0c71234f1891674();
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_5, __nm_t76cd6a221d564827());
r_398 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(t_6)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_7: Tstrata_types_TenantState;
v_7 = __f0.clone();
r_398 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o0(v_7, cp_4, cp_11, cp_33, cp_10, a0);
}
_ => {
__nm_trap();
}
}
}
return r_398;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o0(mut v_7: Tstrata_types_TenantState, mut cp_4: Tstrata_types_State, mut cp_11: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_33: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_10: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_types_Result_3861bb73 {
let mut x_8: Tstrata_kernel_rules_Lookup;
let mut x_9: Tstrata_kernel_segments_Decided;
let mut t_12: Tstd_Set_f609819e;
let mut t_13: Tstd_Tuple2_fada4cb3;
let mut t_14: Tstrata_types_Result_44c501b1;
let mut t_15: Tstrata_types_Result_44c501b1;
let mut t_17: u64;
let mut t_18: u64;
let mut r_397: Tstrata_types_Result_3861bb73;
let mut r_398: Tstrata_types_Result_3861bb73;
x_8 = Tstrata_kernel_rules_Lookup { f_0: v_7, f_1: cp_4.f_2.clone() };
x_9 = k_strata_kernel_segments_decide_targets_b0650388_k95abd524();
t_12 = k_std_set_empty_dfc58152();
t_13 = Tstd_Tuple2_fada4cb3 { f_0: x_9, f_1: t_12 };
t_14 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_13)) };
t_15 = t_14;
t_17 = 0u64;
t_18 = (cp_11.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.decide_targets");
let mut t_16: Tstrata_kernel_segments_Target;
let mut r_394: Tstrata_types_Result_44c501b1;
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
t_16 = cp_11[__nm_ix(t_17)].clone();
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
let mut v_20: Tstd_Tuple2_fada4cb3;
v_20 = __f0;
r_394 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o1(t_16, v_20, cp_33.clone(), cp_10.clone(), x_8.clone(), a0.clone(), cp_4.clone());
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
let mut v_393: Tstrata_types_DomainError;
v_393 = __f0;
r_394 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_393)) };
}
_ => {
__nm_trap();
}
}
}
t_15 = r_394;
t_17 = (t_17).wrapping_add(1u64);
}
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_44c501b1::C0(__f0) => {
let mut v_395: Tstd_Tuple2_fada4cb3;
v_395 = __f0;
r_397 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(v_395.f_0)) };
}
__nm_Tstrata_types_Result_44c501b1::C1(__f0) => {
let mut v_396: Tstrata_types_DomainError;
v_396 = __f0;
r_397 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_396)) };
}
_ => {
__nm_trap();
}
}
}
r_398 = r_397;
return r_398;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o1(mut t_16: Tstrata_kernel_segments_Target, mut v_20: Tstd_Tuple2_fada4cb3, mut cp_33: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_10: Tstrata_kernel_segments_Rows, mut x_8: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Occasion, mut cp_4: Tstrata_types_State) -> Tstrata_types_Result_44c501b1 {
let mut x_21: Tstd_Tuple2_8b48a8ec;
let mut t_22: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_23: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_26: u8;
let mut r_392: Tstrata_types_Result_44c501b1;
let mut r_394: Tstrata_types_Result_44c501b1;
x_21 = Tstd_Tuple2_8b48a8ec { f_0: t_16.f_0.clone(), f_1: t_16.f_1.clone() };
t_22 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_23 = k_std_Tuple2_cmp_4dab94eb(t_22);
t_24 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_25 = (&*(t_23))(t_24);
t_26 = k_std_set_has_51e6e3b1_u(t_25, v_20.f_1.clone(), x_21.clone());
if (t_26) != 0 {
let mut t_27: Tstd_Tuple2_fada4cb3;
t_27 = Tstd_Tuple2_fada4cb3 { f_0: v_20.f_0, f_1: v_20.f_1 };
r_392 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_27)) };
} else {
r_392 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o2(v_20, x_21, cp_33, t_16, cp_10, x_8, a0, cp_4);
}
r_394 = r_392;
return r_394;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o10(mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_169: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Decided {
let mut t_172: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_173: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_174: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_175: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_176: Tstd_Option_b2614e51;
let mut r_193: Tstrata_kernel_segments_Decided;
let mut r_221: Tstrata_kernel_segments_Decided;
t_172 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_173 = k_std_Tuple2_cmp_4dab94eb(t_172);
t_174 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_175 = (&*(t_173))(t_174);
t_176 = k_std_map_get_ddb72bdb_u(t_175, cp_10.f_2, x_21);
{ let __nm_s = t_176;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_193 = x_169;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut t_178: Tstd_Map_b7f1bec7;
let mut t_179: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_180: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_181: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_182: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_183: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_184: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_185: Tstrata_kernel_segments_WakeChange;
let mut t_186: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_187: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_188: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_189: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_190: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_191: Tstd_Option_52fe3950;
let mut t_192: Tstrata_kernel_segments_SegmentWrite;
t_178 = x_169.f_0.f_0.clone();
t_179 = x_169.f_0.f_1.clone();
t_180 = x_169.f_0.f_2.clone();
t_181 = x_169.f_0.f_3.clone();
t_182 = x_169.f_0.f_4.clone();
t_183 = x_169.f_0.f_5.clone();
t_184 = x_169.f_0.f_6.clone();
t_185 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(v_46.f_0, t_16.f_1)) };
t_186 = { let mut __t = t_184; let __v = t_185; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_187 = x_169.f_0.f_7.clone();
t_188 = x_169.f_0.f_8.clone();
t_189 = x_169.f_0.f_9.clone();
t_190 = x_169.f_0.f_10.clone();
t_191 = x_169.f_0.f_11;
t_192 = Tstrata_kernel_segments_SegmentWrite { f_0: t_178, f_1: t_179, f_2: t_180, f_3: t_181, f_4: t_182, f_5: t_183, f_6: t_186, f_7: t_187, f_8: t_188, f_9: t_189, f_10: t_190, f_11: t_191 };
r_193 = Tstrata_kernel_segments_Decided { f_0: t_192, f_1: x_169.f_1, f_2: x_169.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_221 = r_193;
return r_221;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o11(mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut v_194: Tstrata_types_Timestamp, mut x_169: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Decided {
let mut t_195: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>;
let mut t_196: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_197: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_198: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_199: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_200: Tstd_Option_b2614e51;
let mut t_201: Tstd_Option_b2614e51;
let mut t_202: u8;
let mut t_203: u8;
let mut r_220: Tstrata_kernel_segments_Decided;
let mut r_221: Tstrata_kernel_segments_Decided;
t_195 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_196 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_197 = k_std_Tuple2_cmp_4dab94eb(t_196);
t_198 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_199 = (&*(t_197))(t_198);
t_200 = k_std_map_get_ddb72bdb_u(t_199, cp_10.f_2, x_21);
t_201 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_194.clone())) };
t_202 = k_std_Option_eq_39d8a494_u(t_195, t_200, t_201);
t_203 = ((t_202) ^ (1u8));
if (t_203) != 0 {
let mut t_204: Tstd_Map_b7f1bec7;
let mut t_205: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_206: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_207: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_208: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_209: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_210: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_211: Tstrata_kernel_segments_Wake;
let mut t_212: Tstrata_kernel_segments_WakeChange;
let mut t_213: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_214: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_215: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_216: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_217: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_218: Tstd_Option_52fe3950;
let mut t_219: Tstrata_kernel_segments_SegmentWrite;
t_204 = x_169.f_0.f_0.clone();
t_205 = x_169.f_0.f_1.clone();
t_206 = x_169.f_0.f_2.clone();
t_207 = x_169.f_0.f_3.clone();
t_208 = x_169.f_0.f_4.clone();
t_209 = x_169.f_0.f_5.clone();
t_210 = x_169.f_0.f_6.clone();
t_211 = Tstrata_kernel_segments_Wake { f_0: v_46.f_0, f_1: t_16.f_1, f_2: v_194 };
t_212 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_211)) };
t_213 = { let mut __t = t_210; let __v = t_212; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_214 = x_169.f_0.f_7.clone();
t_215 = x_169.f_0.f_8.clone();
t_216 = x_169.f_0.f_9.clone();
t_217 = x_169.f_0.f_10.clone();
t_218 = x_169.f_0.f_11;
t_219 = Tstrata_kernel_segments_SegmentWrite { f_0: t_204, f_1: t_205, f_2: t_206, f_3: t_207, f_4: t_208, f_5: t_209, f_6: t_213, f_7: t_214, f_8: t_215, f_9: t_216, f_10: t_217, f_11: t_218 };
r_220 = Tstrata_kernel_segments_Decided { f_0: t_219, f_1: x_169.f_1, f_2: x_169.f_2 };
} else {
r_220 = x_169;
}
r_221 = r_220;
return r_221;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o12(mut v_46: Tstrata_kernel_segments_Segment, mut cp_4: Tstrata_types_State, mut v_224: Tstrata_types_Record, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion, mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_87: Tstrata_kernel_segments_Decided, mut x_32: Tstd_Set_f609819e) -> Tstrata_types_Result_44c501b1 {
let mut x_225: Tstrata_types_Result_472c5b80;
let mut r_377: Tstrata_types_Result_44c501b1;
let mut r_378: Tstrata_types_Result_44c501b1;
x_225 = k_strata_kernel_segments_evaluate_4531040b_u(v_46.clone(), cp_4, v_224, t_16.f_1.clone(), a0.f_3.clone());
{ let __nm_s = x_225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
let mut v_226: Tstrata_kernel_segments_Evaluation;
v_226 = __f0;
r_377 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o13(v_226, cp_10, x_21, x_87, v_46, t_16, a0, x_32);
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
let mut v_357: Tstrata_types_DomainError;
v_357 = __f0;
r_377 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o18(v_357, x_87, x_32);
}
_ => {
__nm_trap();
}
}
}
r_378 = r_377;
return r_378;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o13(mut v_226: Tstrata_kernel_segments_Evaluation, mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_87: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion, mut x_32: Tstd_Set_f609819e) -> Tstrata_types_Result_44c501b1 {
let mut x_227: u8;
let mut x_228: Tstd_Option_b2614e51;
let mut t_229: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_230: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_231: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_232: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_233: Tstd_Option_083e88ae;
let mut r_301: Tstrata_kernel_segments_Decided;
let mut x_302: Tstrata_kernel_segments_Decided;
let mut t_303: u8;
let mut r_304: Tstd_Option_b2614e51;
let mut r_354: Tstrata_kernel_segments_Decided;
let mut x_355: Tstrata_kernel_segments_Decided;
let mut t_356: Tstd_Tuple2_fada4cb3;
let mut r_377: Tstrata_types_Result_44c501b1;
x_227 = v_226.f_0;
x_228 = v_226.f_1;
t_229 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_230 = k_std_Tuple2_cmp_4dab94eb(t_229);
t_231 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_232 = (&*(t_230))(t_231);
t_233 = k_std_map_get_3c6714a7_u(t_232, cp_10.f_1.clone(), x_21.clone());
{ let __nm_s = t_233;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
r_301 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o14(x_227, x_87, v_46.clone(), t_16.clone(), a0);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut v_257: Tstrata_kernel_segments_Membership;
v_257 = __f0;
r_301 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o15(x_227, v_257, v_46.clone(), x_87, t_16.clone(), a0);
}
_ => {
__nm_trap();
}
}
}
x_302 = r_301;
t_303 = ((v_46.f_5.clone()) & (v_46.f_6.clone()));
if (t_303) != 0 {
r_304 = x_228;
} else {
r_304 = __nm_c1fc3093bbf8bbf02();
}
{ let __nm_s = r_304;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_354 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o16(cp_10, x_21, x_302, v_46, t_16);
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_327: Tstrata_types_Timestamp;
v_327 = __f0;
r_354 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o17(cp_10, x_21, v_327, x_302, v_46, t_16);
}
_ => {
__nm_trap();
}
}
}
x_355 = r_354;
t_356 = Tstd_Tuple2_fada4cb3 { f_0: x_355, f_1: x_32 };
r_377 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_356)) };
return r_377;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o14(mut x_227: u8, mut x_87: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_kernel_segments_Decided {
let mut r_256: Tstrata_kernel_segments_Decided;
let mut r_301: Tstrata_kernel_segments_Decided;
if (x_227) != 0 {
let mut t_234: Tstd_Map_b7f1bec7;
let mut t_235: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_236: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_237: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_238: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_239: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_240: Tstd_Option_083e88ae;
let mut t_241: Tstrata_kernel_segments_Membership;
let mut t_242: Tstd_Option_083e88ae;
let mut t_243: Tstrata_kernel_segments_MembershipChange;
let mut t_244: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_245: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_246: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_247: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_248: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_249: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_250: Tstd_Option_52fe3950;
let mut t_251: Tstrata_kernel_segments_SegmentWrite;
let mut t_252: Tstrata_types_SegmentDirection;
let mut t_253: u64;
let mut t_254: Tstrata_types_SegmentMembershipEvent;
let mut t_255: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
t_234 = x_87.f_0.f_0.clone();
t_235 = x_87.f_0.f_1.clone();
t_236 = x_87.f_0.f_2.clone();
t_237 = x_87.f_0.f_3.clone();
t_238 = x_87.f_0.f_4.clone();
t_239 = x_87.f_0.f_5.clone();
t_240 = __nm_c3da3b07290ff0df4();
t_241 = Tstrata_kernel_segments_Membership { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: v_46.f_4.clone(), f_3: a0.f_3 };
t_242 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_241)) };
t_243 = Tstrata_kernel_segments_MembershipChange { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: t_240, f_3: t_242 };
t_244 = { let mut __t = t_239; let __v = t_243; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_245 = x_87.f_0.f_6.clone();
t_246 = x_87.f_0.f_7.clone();
t_247 = x_87.f_0.f_8.clone();
t_248 = x_87.f_0.f_9.clone();
t_249 = x_87.f_0.f_10.clone();
t_250 = x_87.f_0.f_11;
t_251 = Tstrata_kernel_segments_SegmentWrite { f_0: t_234, f_1: t_235, f_2: t_236, f_3: t_237, f_4: t_238, f_5: t_244, f_6: t_245, f_7: t_246, f_8: t_247, f_9: t_248, f_10: t_249, f_11: t_250 };
t_252 = __nm_cc7bcbcda3c2642e2();
t_253 = (a0.f_1).wrapping_add(1u64);
t_254 = Tstrata_types_SegmentMembershipEvent { f_0: v_46.f_0, f_1: t_16.f_1, f_2: t_252, f_3: a0.f_0, f_4: v_46.f_4, f_5: a0.f_2, f_6: t_253 };
t_255 = { let mut __t = x_87.f_1; let __v = t_254; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_256 = Tstrata_kernel_segments_Decided { f_0: t_251, f_1: t_255, f_2: x_87.f_2 };
} else {
r_256 = x_87;
}
r_301 = r_256;
return r_301;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o15(mut x_227: u8, mut v_257: Tstrata_kernel_segments_Membership, mut v_46: Tstrata_kernel_segments_Segment, mut x_87: Tstrata_kernel_segments_Decided, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_kernel_segments_Decided {
let mut r_300: Tstrata_kernel_segments_Decided;
let mut r_301: Tstrata_kernel_segments_Decided;
if (x_227) != 0 {
let mut t_258: u8;
let mut t_259: u8;
let mut r_278: Tstrata_kernel_segments_Decided;
t_258 = (((v_257.f_2.clone()) == (v_46.f_4.clone())) as u8);
t_259 = ((t_258) ^ (1u8));
if (t_259) != 0 {
let mut t_260: Tstd_Map_b7f1bec7;
let mut t_261: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_262: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_263: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_264: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_265: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_266: Tstd_Option_083e88ae;
let mut t_267: Tstrata_kernel_segments_Membership;
let mut t_268: Tstd_Option_083e88ae;
let mut t_269: Tstrata_kernel_segments_MembershipChange;
let mut t_270: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_271: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_272: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_273: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_274: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_275: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_276: Tstd_Option_52fe3950;
let mut t_277: Tstrata_kernel_segments_SegmentWrite;
t_260 = x_87.f_0.f_0.clone();
t_261 = x_87.f_0.f_1.clone();
t_262 = x_87.f_0.f_2.clone();
t_263 = x_87.f_0.f_3.clone();
t_264 = x_87.f_0.f_4.clone();
t_265 = x_87.f_0.f_5.clone();
t_266 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_257.clone())) };
t_267 = Tstrata_kernel_segments_Membership { f_0: v_257.f_0, f_1: v_257.f_1, f_2: v_46.f_4, f_3: v_257.f_3 };
t_268 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_267)) };
t_269 = Tstrata_kernel_segments_MembershipChange { f_0: v_46.f_0, f_1: t_16.f_1, f_2: t_266, f_3: t_268 };
t_270 = { let mut __t = t_265; let __v = t_269; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_271 = x_87.f_0.f_6.clone();
t_272 = x_87.f_0.f_7.clone();
t_273 = x_87.f_0.f_8.clone();
t_274 = x_87.f_0.f_9.clone();
t_275 = x_87.f_0.f_10.clone();
t_276 = x_87.f_0.f_11;
t_277 = Tstrata_kernel_segments_SegmentWrite { f_0: t_260, f_1: t_261, f_2: t_262, f_3: t_263, f_4: t_264, f_5: t_270, f_6: t_271, f_7: t_272, f_8: t_273, f_9: t_274, f_10: t_275, f_11: t_276 };
r_278 = Tstrata_kernel_segments_Decided { f_0: t_277, f_1: x_87.f_1, f_2: x_87.f_2 };
} else {
r_278 = x_87;
}
r_300 = r_278;
} else {
let mut t_279: Tstd_Map_b7f1bec7;
let mut t_280: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_281: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_282: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_283: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_284: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_285: Tstd_Option_083e88ae;
let mut t_286: Tstd_Option_083e88ae;
let mut t_287: Tstrata_kernel_segments_MembershipChange;
let mut t_288: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_289: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_290: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_291: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_292: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_293: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_294: Tstd_Option_52fe3950;
let mut t_295: Tstrata_kernel_segments_SegmentWrite;
let mut t_296: Tstrata_types_SegmentDirection;
let mut t_297: u64;
let mut t_298: Tstrata_types_SegmentMembershipEvent;
let mut t_299: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
t_279 = x_87.f_0.f_0.clone();
t_280 = x_87.f_0.f_1.clone();
t_281 = x_87.f_0.f_2.clone();
t_282 = x_87.f_0.f_3.clone();
t_283 = x_87.f_0.f_4.clone();
t_284 = x_87.f_0.f_5.clone();
t_285 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_257)) };
t_286 = __nm_c3da3b07290ff0df4();
t_287 = Tstrata_kernel_segments_MembershipChange { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: t_285, f_3: t_286 };
t_288 = { let mut __t = t_284; let __v = t_287; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_289 = x_87.f_0.f_6.clone();
t_290 = x_87.f_0.f_7.clone();
t_291 = x_87.f_0.f_8.clone();
t_292 = x_87.f_0.f_9.clone();
t_293 = x_87.f_0.f_10.clone();
t_294 = x_87.f_0.f_11;
t_295 = Tstrata_kernel_segments_SegmentWrite { f_0: t_279, f_1: t_280, f_2: t_281, f_3: t_282, f_4: t_283, f_5: t_288, f_6: t_289, f_7: t_290, f_8: t_291, f_9: t_292, f_10: t_293, f_11: t_294 };
t_296 = __nm_c5840282fcc5a4c2a();
t_297 = (a0.f_1).wrapping_add(1u64);
t_298 = Tstrata_types_SegmentMembershipEvent { f_0: v_46.f_0, f_1: t_16.f_1, f_2: t_296, f_3: a0.f_0, f_4: v_46.f_4, f_5: a0.f_2, f_6: t_297 };
t_299 = { let mut __t = x_87.f_1; let __v = t_298; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_300 = Tstrata_kernel_segments_Decided { f_0: t_295, f_1: t_299, f_2: x_87.f_2 };
}
r_301 = r_300;
return r_301;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o16(mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_302: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Decided {
let mut t_305: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_306: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_307: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_308: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_309: Tstd_Option_b2614e51;
let mut r_326: Tstrata_kernel_segments_Decided;
let mut r_354: Tstrata_kernel_segments_Decided;
t_305 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_306 = k_std_Tuple2_cmp_4dab94eb(t_305);
t_307 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_308 = (&*(t_306))(t_307);
t_309 = k_std_map_get_ddb72bdb_u(t_308, cp_10.f_2, x_21);
{ let __nm_s = t_309;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_326 = x_302;
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut t_311: Tstd_Map_b7f1bec7;
let mut t_312: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_313: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_314: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_315: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_316: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_317: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_318: Tstrata_kernel_segments_WakeChange;
let mut t_319: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_320: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_321: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_322: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_323: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_324: Tstd_Option_52fe3950;
let mut t_325: Tstrata_kernel_segments_SegmentWrite;
t_311 = x_302.f_0.f_0.clone();
t_312 = x_302.f_0.f_1.clone();
t_313 = x_302.f_0.f_2.clone();
t_314 = x_302.f_0.f_3.clone();
t_315 = x_302.f_0.f_4.clone();
t_316 = x_302.f_0.f_5.clone();
t_317 = x_302.f_0.f_6.clone();
t_318 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(v_46.f_0, t_16.f_1)) };
t_319 = { let mut __t = t_317; let __v = t_318; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_320 = x_302.f_0.f_7.clone();
t_321 = x_302.f_0.f_8.clone();
t_322 = x_302.f_0.f_9.clone();
t_323 = x_302.f_0.f_10.clone();
t_324 = x_302.f_0.f_11;
t_325 = Tstrata_kernel_segments_SegmentWrite { f_0: t_311, f_1: t_312, f_2: t_313, f_3: t_314, f_4: t_315, f_5: t_316, f_6: t_319, f_7: t_320, f_8: t_321, f_9: t_322, f_10: t_323, f_11: t_324 };
r_326 = Tstrata_kernel_segments_Decided { f_0: t_325, f_1: x_302.f_1, f_2: x_302.f_2 };
}
_ => {
__nm_trap();
}
}
}
r_354 = r_326;
return r_354;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o17(mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut v_327: Tstrata_types_Timestamp, mut x_302: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target) -> Tstrata_kernel_segments_Decided {
let mut t_328: Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>;
let mut t_329: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_330: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_331: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_332: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_333: Tstd_Option_b2614e51;
let mut t_334: Tstd_Option_b2614e51;
let mut t_335: u8;
let mut t_336: u8;
let mut r_353: Tstrata_kernel_segments_Decided;
let mut r_354: Tstrata_kernel_segments_Decided;
t_328 = { (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8> { k_strata_types_Timestamp_eq_9e38908b(_a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> u8>>) };
t_329 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_330 = k_std_Tuple2_cmp_4dab94eb(t_329);
t_331 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_332 = (&*(t_330))(t_331);
t_333 = k_std_map_get_ddb72bdb_u(t_332, cp_10.f_2, x_21);
t_334 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(v_327.clone())) };
t_335 = k_std_Option_eq_39d8a494_u(t_328, t_333, t_334);
t_336 = ((t_335) ^ (1u8));
if (t_336) != 0 {
let mut t_337: Tstd_Map_b7f1bec7;
let mut t_338: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_339: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_340: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_341: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_342: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_343: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_344: Tstrata_kernel_segments_Wake;
let mut t_345: Tstrata_kernel_segments_WakeChange;
let mut t_346: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_347: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_348: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_349: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_350: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_351: Tstd_Option_52fe3950;
let mut t_352: Tstrata_kernel_segments_SegmentWrite;
t_337 = x_302.f_0.f_0.clone();
t_338 = x_302.f_0.f_1.clone();
t_339 = x_302.f_0.f_2.clone();
t_340 = x_302.f_0.f_3.clone();
t_341 = x_302.f_0.f_4.clone();
t_342 = x_302.f_0.f_5.clone();
t_343 = x_302.f_0.f_6.clone();
t_344 = Tstrata_kernel_segments_Wake { f_0: v_46.f_0, f_1: t_16.f_1, f_2: v_327 };
t_345 = Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C0(t_344)) };
t_346 = { let mut __t = t_343; let __v = t_345; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_347 = x_302.f_0.f_7.clone();
t_348 = x_302.f_0.f_8.clone();
t_349 = x_302.f_0.f_9.clone();
t_350 = x_302.f_0.f_10.clone();
t_351 = x_302.f_0.f_11;
t_352 = Tstrata_kernel_segments_SegmentWrite { f_0: t_337, f_1: t_338, f_2: t_339, f_3: t_340, f_4: t_341, f_5: t_342, f_6: t_346, f_7: t_347, f_8: t_348, f_9: t_349, f_10: t_350, f_11: t_351 };
r_353 = Tstrata_kernel_segments_Decided { f_0: t_352, f_1: x_302.f_1, f_2: x_302.f_2 };
} else {
r_353 = x_302;
}
r_354 = r_353;
return r_354;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o18(mut v_357: Tstrata_types_DomainError, mut x_87: Tstrata_kernel_segments_Decided, mut x_32: Tstd_Set_f609819e) -> Tstrata_types_Result_44c501b1 {
let mut t_358: Tstrata_types_ErrorKind;
let mut t_359: u8;
let mut r_376: Tstrata_types_Result_44c501b1;
let mut r_377: Tstrata_types_Result_44c501b1;
t_358 = __nm_ce70b61e8b007f039();
t_359 = k_strata_types_ErrorKind_eq_2f326402_u(v_357.f_0.clone(), t_358);
if (t_359) != 0 {
let mut t_360: Tstd_Map_b7f1bec7;
let mut t_361: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_362: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_363: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_364: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_365: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_366: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_367: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_368: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_369: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_370: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_371: Tstd_Option_52fe3950;
let mut t_372: Tstrata_kernel_segments_SegmentWrite;
let mut t_373: Arc<Vec<Tstrata_types_Check>>;
let mut t_374: Tstrata_kernel_segments_Decided;
let mut t_375: Tstd_Tuple2_fada4cb3;
t_360 = x_87.f_0.f_0.clone();
t_361 = x_87.f_0.f_1.clone();
t_362 = x_87.f_0.f_2.clone();
t_363 = x_87.f_0.f_3.clone();
t_364 = x_87.f_0.f_4.clone();
t_365 = x_87.f_0.f_5.clone();
t_366 = x_87.f_0.f_6.clone();
t_367 = x_87.f_0.f_7.clone();
t_368 = x_87.f_0.f_8.clone();
t_369 = x_87.f_0.f_9.clone();
t_370 = x_87.f_0.f_10.clone();
t_371 = x_87.f_0.f_11;
t_372 = Tstrata_kernel_segments_SegmentWrite { f_0: t_360, f_1: t_361, f_2: t_362, f_3: t_363, f_4: t_364, f_5: t_365, f_6: t_366, f_7: t_367, f_8: t_368, f_9: t_369, f_10: t_370, f_11: t_371 };
t_373 = k_std_array_concat_a022c4f7_u(x_87.f_2, v_357.f_2);
t_374 = Tstrata_kernel_segments_Decided { f_0: t_372, f_1: x_87.f_1, f_2: t_373 };
t_375 = Tstd_Tuple2_fada4cb3 { f_0: t_374, f_1: x_32 };
r_376 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_375)) };
} else {
r_376 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_357)) };
}
r_377 = r_376;
return r_377;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o2(mut v_20: Tstd_Tuple2_fada4cb3, mut x_21: Tstd_Tuple2_8b48a8ec, mut cp_33: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut t_16: Tstrata_kernel_segments_Target, mut cp_10: Tstrata_kernel_segments_Rows, mut x_8: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Occasion, mut cp_4: Tstrata_types_State) -> Tstrata_types_Result_44c501b1 {
let mut t_28: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_29: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_31: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut x_32: Tstd_Set_f609819e;
let mut t_34: Tstd_Option_156801cc;
let mut t_35: Tstd_Option_156801cc;
let mut t_37: u64;
let mut t_38: u64;
let mut x_44: Tstd_Option_156801cc;
let mut r_391: Tstrata_types_Result_44c501b1;
let mut r_392: Tstrata_types_Result_44c501b1;
t_28 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_29 = k_std_Tuple2_cmp_4dab94eb(t_28);
t_30 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_31 = (&*(t_29))(t_30);
x_32 = k_std_set_insert_0b86739c_u(t_31, v_20.f_1.clone(), x_21.clone());
t_34 = __nm_c0b418dca518a5a36();
t_35 = t_34;
t_37 = 0u64;
t_38 = (cp_33.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.segments.decide_targets");
let mut t_36: Tstrata_kernel_segments_Segment;
let mut r_43: Tstd_Option_156801cc;
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
t_36 = cp_33[__nm_ix(t_37)].clone();
{ let __nm_s = t_35.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_40: u8;
let mut r_41: Tstd_Option_156801cc;
t_40 = k_strata_types_SegmentId_eq_70eafeff_u(t_36.f_0.clone(), t_16.f_0.clone());
if (t_40) != 0 {
r_41 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_36)) };
} else {
r_41 = __nm_c0b418dca518a5a36();
}
r_43 = r_41;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
r_43 = t_35;
}
_ => {
__nm_trap();
}
}
}
t_35 = r_43;
t_37 = (t_37).wrapping_add(1u64);
}
x_44 = t_35;
{ let __nm_s = x_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_45: Tstd_Tuple2_fada4cb3;
t_45 = Tstd_Tuple2_fada4cb3 { f_0: v_20.f_0, f_1: x_32 };
r_391 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_45)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_46: Tstrata_kernel_segments_Segment;
v_46 = __f0;
r_391 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o3(v_20, v_46, cp_10, x_21, t_16, x_32, x_8, a0, cp_4);
}
_ => {
__nm_trap();
}
}
}
r_392 = r_391;
return r_392;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o3(mut v_20: Tstd_Tuple2_fada4cb3, mut v_46: Tstrata_kernel_segments_Segment, mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut t_16: Tstrata_kernel_segments_Target, mut x_32: Tstd_Set_f609819e, mut x_8: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Occasion, mut cp_4: Tstrata_types_State) -> Tstrata_types_Result_44c501b1 {
let mut t_47: Tstrata_kernel_segments_SegmentWrite;
let mut t_48: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_49: u8;
let mut r_52: Tstd_Map_b7f1bec7;
let mut t_53: Tstrata_kernel_segments_SegmentWrite;
let mut t_54: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
let mut t_55: Arc<Vec<Tstrata_types_Check>>;
let mut x_56: Tstrata_kernel_segments_Decided;
let mut t_57: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_58: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_59: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_60: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_61: u8;
let mut r_390: Tstrata_types_Result_44c501b1;
let mut r_391: Tstrata_types_Result_44c501b1;
t_47 = v_20.f_0.f_0.clone();
t_48 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_49 = k_std_map_has_44c3bb35_u(t_48, t_47.f_0.clone(), v_46.f_0.clone());
if (t_49) != 0 {
r_52 = t_47.f_0;
} else {
let mut t_50: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_51: Tstd_Option_dc91a3d8;
t_50 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_51 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_46.f_4.clone())) };
r_52 = k_std_map_insert_7ddb8aa8_u(t_50, t_47.f_0, v_46.f_0.clone(), t_51);
}
t_53 = Tstrata_kernel_segments_SegmentWrite { f_0: r_52, f_1: t_47.f_1, f_2: t_47.f_2, f_3: t_47.f_3, f_4: t_47.f_4, f_5: t_47.f_5, f_6: t_47.f_6, f_7: t_47.f_7, f_8: t_47.f_8, f_9: t_47.f_9, f_10: t_47.f_10, f_11: t_47.f_11 };
t_54 = v_20.f_0.f_1.clone();
t_55 = v_20.f_0.f_2;
x_56 = Tstrata_kernel_segments_Decided { f_0: t_53, f_1: t_54, f_2: t_55 };
t_57 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_58 = k_std_Tuple2_cmp_4dab94eb(t_57);
t_59 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_60 = (&*(t_58))(t_59);
t_61 = k_std_set_has_51e6e3b1_u(t_60, cp_10.f_0.clone(), x_21.clone());
if (t_61) != 0 {
r_390 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o4(x_56, cp_10, x_21, v_46, t_16, x_32, x_8, a0, cp_4);
} else {
let mut t_382: Tstrata_types_ErrorKind;
let mut t_383: Arc<String>;
let mut t_384: Arc<String>;
let mut t_385: Arc<String>;
let mut t_386: Tstrata_types_Uuid;
let mut t_387: Arc<String>;
let mut t_388: Arc<String>;
let mut t_389: Tstrata_types_DomainError;
t_382 = __nm_c565af3e4c61071da();
t_383 = t_16.f_1.f_0;
t_384 = __nm_cat(__nm_te956c325725574be(), &*{t_383});
t_385 = __nm_cat(t_384, &*{" in segment "});
t_386 = v_46.f_0.f_0;
t_387 = __nm_cat(t_385, &*{t_386.f_0});
t_388 = __nm_cat(t_387, &*{" was not loaded"});
t_389 = k_strata_kernel_intent_DomainError_new_996df661_u(t_382, t_388);
r_390 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(t_389)) };
}
r_391 = r_390;
return r_391;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o4(mut x_56: Tstrata_kernel_segments_Decided, mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target, mut x_32: Tstd_Set_f609819e, mut x_8: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Occasion, mut cp_4: Tstrata_types_State) -> Tstrata_types_Result_44c501b1 {
let mut t_62: Tstd_Map_b7f1bec7;
let mut t_63: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_64: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_65: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_66: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_67: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_68: Tstd_Option_083e88ae;
let mut t_69: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_70: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_71: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_73: Tstd_Option_b2614e51;
let mut t_74: Tstrata_kernel_segments_Seen;
let mut t_75: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_76: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_77: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_78: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_79: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_80: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_81: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_82: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_83: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_84: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_85: Tstd_Option_52fe3950;
let mut t_86: Tstrata_kernel_segments_SegmentWrite;
let mut x_87: Tstrata_kernel_segments_Decided;
let mut t_88: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_89: u8;
let mut r_381: Tstrata_types_Result_44c501b1;
let mut r_390: Tstrata_types_Result_44c501b1;
t_62 = x_56.f_0.f_0.clone();
t_63 = x_56.f_0.f_1.clone();
t_64 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_65 = k_std_Tuple2_cmp_4dab94eb(t_64);
t_66 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_67 = (&*(t_65))(t_66);
t_68 = k_std_map_get_3c6714a7_u(t_67, cp_10.f_1.clone(), x_21.clone());
t_69 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_70 = k_std_Tuple2_cmp_4dab94eb(t_69);
t_71 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_72 = (&*(t_70))(t_71);
t_73 = k_std_map_get_ddb72bdb_u(t_72, cp_10.f_2.clone(), x_21.clone());
t_74 = Tstrata_kernel_segments_Seen { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: t_68, f_3: t_73 };
t_75 = { let mut __t = t_63; let __v = t_74; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_76 = x_56.f_0.f_2.clone();
t_77 = x_56.f_0.f_3.clone();
t_78 = x_56.f_0.f_4.clone();
t_79 = x_56.f_0.f_5.clone();
t_80 = x_56.f_0.f_6.clone();
t_81 = x_56.f_0.f_7.clone();
t_82 = x_56.f_0.f_8.clone();
t_83 = x_56.f_0.f_9.clone();
t_84 = x_56.f_0.f_10.clone();
t_85 = x_56.f_0.f_11;
t_86 = Tstrata_kernel_segments_SegmentWrite { f_0: t_62, f_1: t_75, f_2: t_76, f_3: t_77, f_4: t_78, f_5: t_79, f_6: t_80, f_7: t_81, f_8: t_82, f_9: t_83, f_10: t_84, f_11: t_85 };
x_87 = Tstrata_kernel_segments_Decided { f_0: t_86, f_1: x_56.f_1, f_2: x_56.f_2 };
t_88 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_89 = k_std_set_has_f7dc0dff_u(t_88, cp_10.f_3.clone(), t_16.f_1.clone());
if (t_89) != 0 {
let mut t_90: Tstd_Tuple2_fada4cb3;
t_90 = Tstd_Tuple2_fada4cb3 { f_0: x_87, f_1: x_32 };
r_381 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_90)) };
} else {
r_381 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o5(v_46, x_8, t_16, cp_10, x_21, x_87, a0, x_32, cp_4);
}
r_390 = r_381;
return r_390;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o5(mut v_46: Tstrata_kernel_segments_Segment, mut x_8: Tstrata_kernel_rules_Lookup, mut t_16: Tstrata_kernel_segments_Target, mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_87: Tstrata_kernel_segments_Decided, mut a0: Tstrata_kernel_segments_Occasion, mut x_32: Tstd_Set_f609819e, mut cp_4: Tstrata_types_State) -> Tstrata_types_Result_44c501b1 {
let mut x_91: Tstrata_types_Result_0fb4ac60;
let mut r_380: Tstrata_types_Result_44c501b1;
let mut r_381: Tstrata_types_Result_44c501b1;
x_91 = k_strata_kernel_segments_locate_b6f1ef24_u(v_46.clone(), x_8, t_16.clone());
{ let __nm_s = x_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_92: Tstd_Option_f8e46209;
v_92 = __f0;
r_380 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o6(v_92, cp_10, x_21, x_87, v_46, t_16, a0, x_32, cp_4);
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_379: Tstrata_types_DomainError;
v_379 = __f0;
r_380 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C1(v_379)) };
}
_ => {
__nm_trap();
}
}
}
r_381 = r_380;
return r_381;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o6(mut v_92: Tstd_Option_f8e46209, mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_87: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion, mut x_32: Tstd_Set_f609819e, mut cp_4: Tstrata_types_State) -> Tstrata_types_Result_44c501b1 {
let mut r_378: Tstrata_types_Result_44c501b1;
let mut r_380: Tstrata_types_Result_44c501b1;
{ let __nm_s = v_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_378 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o7(cp_10, x_21, x_87, v_46, t_16, a0, x_32);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_224: Tstrata_types_Record;
v_224 = __f0;
r_378 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o12(v_46, cp_4, v_224, t_16, a0, cp_10, x_21, x_87, x_32);
}
_ => {
__nm_trap();
}
}
}
r_380 = r_378;
return r_380;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o7(mut cp_10: Tstrata_kernel_segments_Rows, mut x_21: Tstd_Tuple2_8b48a8ec, mut x_87: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion, mut x_32: Tstd_Set_f609819e) -> Tstrata_types_Result_44c501b1 {
let mut x_93: Tstrata_kernel_segments_Evaluation;
let mut x_94: u8;
let mut x_95: Tstd_Option_b2614e51;
let mut t_96: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_97: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>>;
let mut t_98: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_99: Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Arc<dyn Fn(Tstd_Tuple2_8b48a8ec) -> Tstd_Ordering>>;
let mut t_100: Tstd_Option_083e88ae;
let mut r_168: Tstrata_kernel_segments_Decided;
let mut x_169: Tstrata_kernel_segments_Decided;
let mut t_170: u8;
let mut r_171: Tstd_Option_b2614e51;
let mut r_221: Tstrata_kernel_segments_Decided;
let mut x_222: Tstrata_kernel_segments_Decided;
let mut t_223: Tstd_Tuple2_fada4cb3;
let mut r_378: Tstrata_types_Result_44c501b1;
x_93 = k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e();
x_94 = x_93.f_0;
x_95 = x_93.f_1;
t_96 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_97 = k_std_Tuple2_cmp_4dab94eb(t_96);
t_98 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_99 = (&*(t_97))(t_98);
t_100 = k_std_map_get_3c6714a7_u(t_99, cp_10.f_1.clone(), x_21.clone());
{ let __nm_s = t_100;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_083e88ae::C0 => {
r_168 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o8(x_94, x_87, v_46.clone(), t_16.clone(), a0);
}
__nm_Tstd_Option_083e88ae::C1(__f0) => {
let mut v_124: Tstrata_kernel_segments_Membership;
v_124 = __f0;
r_168 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o9(x_94, v_124, v_46.clone(), x_87, t_16.clone(), a0);
}
_ => {
__nm_trap();
}
}
}
x_169 = r_168;
t_170 = ((v_46.f_5.clone()) & (v_46.f_6.clone()));
if (t_170) != 0 {
r_171 = x_95;
} else {
r_171 = __nm_c1fc3093bbf8bbf02();
}
{ let __nm_s = r_171;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b2614e51::C0 => {
r_221 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o10(cp_10, x_21, x_169, v_46, t_16);
}
__nm_Tstd_Option_b2614e51::C1(__f0) => {
let mut v_194: Tstrata_types_Timestamp;
v_194 = __f0;
r_221 = k_strata_kernel_segments_decide_targets_b0650388_l_3_o11(cp_10, x_21, v_194, x_169, v_46, t_16);
}
_ => {
__nm_trap();
}
}
}
x_222 = r_221;
t_223 = Tstd_Tuple2_fada4cb3 { f_0: x_222, f_1: x_32 };
r_378 = Tstrata_types_Result_44c501b1 { v: Arc::new(__nm_Tstrata_types_Result_44c501b1::C0(t_223)) };
return r_378;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o8(mut x_94: u8, mut x_87: Tstrata_kernel_segments_Decided, mut v_46: Tstrata_kernel_segments_Segment, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_kernel_segments_Decided {
let mut r_123: Tstrata_kernel_segments_Decided;
let mut r_168: Tstrata_kernel_segments_Decided;
if (x_94) != 0 {
let mut t_101: Tstd_Map_b7f1bec7;
let mut t_102: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_103: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_104: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_105: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_106: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_107: Tstd_Option_083e88ae;
let mut t_108: Tstrata_kernel_segments_Membership;
let mut t_109: Tstd_Option_083e88ae;
let mut t_110: Tstrata_kernel_segments_MembershipChange;
let mut t_111: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_112: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_113: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_114: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_115: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_116: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_117: Tstd_Option_52fe3950;
let mut t_118: Tstrata_kernel_segments_SegmentWrite;
let mut t_119: Tstrata_types_SegmentDirection;
let mut t_120: u64;
let mut t_121: Tstrata_types_SegmentMembershipEvent;
let mut t_122: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
t_101 = x_87.f_0.f_0.clone();
t_102 = x_87.f_0.f_1.clone();
t_103 = x_87.f_0.f_2.clone();
t_104 = x_87.f_0.f_3.clone();
t_105 = x_87.f_0.f_4.clone();
t_106 = x_87.f_0.f_5.clone();
t_107 = __nm_c3da3b07290ff0df4();
t_108 = Tstrata_kernel_segments_Membership { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: v_46.f_4.clone(), f_3: a0.f_3 };
t_109 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_108)) };
t_110 = Tstrata_kernel_segments_MembershipChange { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: t_107, f_3: t_109 };
t_111 = { let mut __t = t_106; let __v = t_110; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_112 = x_87.f_0.f_6.clone();
t_113 = x_87.f_0.f_7.clone();
t_114 = x_87.f_0.f_8.clone();
t_115 = x_87.f_0.f_9.clone();
t_116 = x_87.f_0.f_10.clone();
t_117 = x_87.f_0.f_11;
t_118 = Tstrata_kernel_segments_SegmentWrite { f_0: t_101, f_1: t_102, f_2: t_103, f_3: t_104, f_4: t_105, f_5: t_111, f_6: t_112, f_7: t_113, f_8: t_114, f_9: t_115, f_10: t_116, f_11: t_117 };
t_119 = __nm_cc7bcbcda3c2642e2();
t_120 = (a0.f_1).wrapping_add(1u64);
t_121 = Tstrata_types_SegmentMembershipEvent { f_0: v_46.f_0, f_1: t_16.f_1, f_2: t_119, f_3: a0.f_0, f_4: v_46.f_4, f_5: a0.f_2, f_6: t_120 };
t_122 = { let mut __t = x_87.f_1; let __v = t_121; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_123 = Tstrata_kernel_segments_Decided { f_0: t_118, f_1: t_122, f_2: x_87.f_2 };
} else {
r_123 = x_87;
}
r_168 = r_123;
return r_168;
}

pub fn k_strata_kernel_segments_decide_targets_b0650388_l_3_o9(mut x_94: u8, mut v_124: Tstrata_kernel_segments_Membership, mut v_46: Tstrata_kernel_segments_Segment, mut x_87: Tstrata_kernel_segments_Decided, mut t_16: Tstrata_kernel_segments_Target, mut a0: Tstrata_kernel_segments_Occasion) -> Tstrata_kernel_segments_Decided {
let mut r_167: Tstrata_kernel_segments_Decided;
let mut r_168: Tstrata_kernel_segments_Decided;
if (x_94) != 0 {
let mut t_125: u8;
let mut t_126: u8;
let mut r_145: Tstrata_kernel_segments_Decided;
t_125 = (((v_124.f_2.clone()) == (v_46.f_4.clone())) as u8);
t_126 = ((t_125) ^ (1u8));
if (t_126) != 0 {
let mut t_127: Tstd_Map_b7f1bec7;
let mut t_128: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_129: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_130: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_131: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_132: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_133: Tstd_Option_083e88ae;
let mut t_134: Tstrata_kernel_segments_Membership;
let mut t_135: Tstd_Option_083e88ae;
let mut t_136: Tstrata_kernel_segments_MembershipChange;
let mut t_137: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_138: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_139: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_140: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_141: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_142: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_143: Tstd_Option_52fe3950;
let mut t_144: Tstrata_kernel_segments_SegmentWrite;
t_127 = x_87.f_0.f_0.clone();
t_128 = x_87.f_0.f_1.clone();
t_129 = x_87.f_0.f_2.clone();
t_130 = x_87.f_0.f_3.clone();
t_131 = x_87.f_0.f_4.clone();
t_132 = x_87.f_0.f_5.clone();
t_133 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_124.clone())) };
t_134 = Tstrata_kernel_segments_Membership { f_0: v_124.f_0, f_1: v_124.f_1, f_2: v_46.f_4, f_3: v_124.f_3 };
t_135 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(t_134)) };
t_136 = Tstrata_kernel_segments_MembershipChange { f_0: v_46.f_0, f_1: t_16.f_1, f_2: t_133, f_3: t_135 };
t_137 = { let mut __t = t_132; let __v = t_136; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_138 = x_87.f_0.f_6.clone();
t_139 = x_87.f_0.f_7.clone();
t_140 = x_87.f_0.f_8.clone();
t_141 = x_87.f_0.f_9.clone();
t_142 = x_87.f_0.f_10.clone();
t_143 = x_87.f_0.f_11;
t_144 = Tstrata_kernel_segments_SegmentWrite { f_0: t_127, f_1: t_128, f_2: t_129, f_3: t_130, f_4: t_131, f_5: t_137, f_6: t_138, f_7: t_139, f_8: t_140, f_9: t_141, f_10: t_142, f_11: t_143 };
r_145 = Tstrata_kernel_segments_Decided { f_0: t_144, f_1: x_87.f_1, f_2: x_87.f_2 };
} else {
r_145 = x_87;
}
r_167 = r_145;
} else {
let mut t_146: Tstd_Map_b7f1bec7;
let mut t_147: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_148: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_149: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_150: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_151: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_152: Tstd_Option_083e88ae;
let mut t_153: Tstd_Option_083e88ae;
let mut t_154: Tstrata_kernel_segments_MembershipChange;
let mut t_155: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_156: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_157: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_158: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_159: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_160: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_161: Tstd_Option_52fe3950;
let mut t_162: Tstrata_kernel_segments_SegmentWrite;
let mut t_163: Tstrata_types_SegmentDirection;
let mut t_164: u64;
let mut t_165: Tstrata_types_SegmentMembershipEvent;
let mut t_166: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
t_146 = x_87.f_0.f_0.clone();
t_147 = x_87.f_0.f_1.clone();
t_148 = x_87.f_0.f_2.clone();
t_149 = x_87.f_0.f_3.clone();
t_150 = x_87.f_0.f_4.clone();
t_151 = x_87.f_0.f_5.clone();
t_152 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(v_124)) };
t_153 = __nm_c3da3b07290ff0df4();
t_154 = Tstrata_kernel_segments_MembershipChange { f_0: v_46.f_0.clone(), f_1: t_16.f_1.clone(), f_2: t_152, f_3: t_153 };
t_155 = { let mut __t = t_151; let __v = t_154; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
t_156 = x_87.f_0.f_6.clone();
t_157 = x_87.f_0.f_7.clone();
t_158 = x_87.f_0.f_8.clone();
t_159 = x_87.f_0.f_9.clone();
t_160 = x_87.f_0.f_10.clone();
t_161 = x_87.f_0.f_11;
t_162 = Tstrata_kernel_segments_SegmentWrite { f_0: t_146, f_1: t_147, f_2: t_148, f_3: t_149, f_4: t_150, f_5: t_155, f_6: t_156, f_7: t_157, f_8: t_158, f_9: t_159, f_10: t_160, f_11: t_161 };
t_163 = __nm_c5840282fcc5a4c2a();
t_164 = (a0.f_1).wrapping_add(1u64);
t_165 = Tstrata_types_SegmentMembershipEvent { f_0: v_46.f_0, f_1: t_16.f_1, f_2: t_163, f_3: a0.f_0, f_4: v_46.f_4, f_5: a0.f_2, f_6: t_164 };
t_166 = { let mut __t = x_87.f_1; let __v = t_165; __nm_push("strata.kernel.segments.decide_targets", &mut __t, __v); __t };
r_167 = Tstrata_kernel_segments_Decided { f_0: t_162, f_1: t_166, f_2: x_87.f_2 };
}
r_168 = r_167;
return r_168;
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_0(mut cp_37: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>> {
return { let __c0 = cp_37; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> { k_strata_kernel_segments_decide_write_7e44a47d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_1(mut cp_35: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_36: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>> {
return { let __c0 = cp_35; let __c1 = cp_36; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Rows| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> { k_strata_kernel_segments_decide_write_7e44a47d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_2(mut cp_32: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_33: Tstrata_types_State, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Target>>, mut a0: Tstrata_kernel_segments_Rows) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = cp_34; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> { k_strata_kernel_segments_decide_write_7e44a47d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_3(mut cp_28: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_29: Tstrata_types_State, mut cp_30: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_31: Tstrata_kernel_segments_Rows, mut a0: Tstrata_kernel_segments_Occasion) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73> {
return { let __c0 = cp_28; let __c1 = cp_29; let __c2 = cp_30; let __c3 = cp_31; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3861bb73 { k_strata_kernel_segments_decide_write_7e44a47d_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3861bb73>) };
}

pub fn k_strata_kernel_segments_decide_write_7e44a47d_l_4(mut cp_5: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_6: Tstrata_types_State, mut cp_7: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_8: Tstrata_kernel_segments_Rows, mut cp_9: Tstrata_kernel_segments_Occasion, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3861bb73 {
let mut t_10: Tstrata_types_Result_3861bb73;
let mut r_27: Tstrata_types_Result_3861bb73;
t_10 = k_strata_kernel_segments_decide_targets_b0650388_u(cp_5, cp_6, cp_7, cp_8, cp_9);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_3861bb73::C0(__f0) => {
let mut v_11: Tstrata_kernel_segments_Decided;
let mut t_12: Tstd_Map_b7f1bec7;
let mut t_13: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_14: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_16: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_17: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_18: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_19: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_20: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_21: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_22: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_23: Tstd_Option_52fe3950;
let mut t_24: Tstrata_kernel_segments_SegmentWrite;
let mut t_25: Tstrata_kernel_segments_Decided;
v_11 = __f0;
t_12 = v_11.f_0.f_0.clone();
t_13 = v_11.f_0.f_1.clone();
t_14 = k_strata_kernel_segments_stamp_cc652fbc_u(v_11.f_1.clone(), a0);
t_15 = v_11.f_0.f_3.clone();
t_16 = v_11.f_0.f_4.clone();
t_17 = v_11.f_0.f_5.clone();
t_18 = v_11.f_0.f_6.clone();
t_19 = v_11.f_0.f_7.clone();
t_20 = v_11.f_0.f_8.clone();
t_21 = v_11.f_0.f_9.clone();
t_22 = v_11.f_0.f_10.clone();
t_23 = v_11.f_0.f_11;
t_24 = Tstrata_kernel_segments_SegmentWrite { f_0: t_12, f_1: t_13, f_2: t_14, f_3: t_15, f_4: t_16, f_5: t_17, f_6: t_18, f_7: t_19, f_8: t_20, f_9: t_21, f_10: t_22, f_11: t_23 };
t_25 = Tstrata_kernel_segments_Decided { f_0: t_24, f_1: v_11.f_1, f_2: v_11.f_2 };
r_27 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C0(t_25)) };
}
__nm_Tstrata_types_Result_3861bb73::C1(__f0) => {
let mut v_26: Tstrata_types_DomainError;
v_26 = __f0;
r_27 = Tstrata_types_Result_3861bb73 { v: Arc::new(__nm_Tstrata_types_Result_3861bb73::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
return r_27;
}

pub fn k_strata_kernel_segments_define_33ed1fd6(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> { k_strata_kernel_segments_define_33ed1fd6_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>>) };
}

fn k_strata_kernel_segments_define_33ed1fd6_k00164bb4__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k00164bb4() -> Arc<Vec<Tstrata_types_SegmentId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k00164bb4, k_strata_kernel_segments_define_33ed1fd6_k00164bb4__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_k300ce344__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k300ce344() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k300ce344, k_strata_kernel_segments_define_33ed1fd6_k300ce344__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_k3467e6c8__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k3467e6c8() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k3467e6c8, k_strata_kernel_segments_define_33ed1fd6_k3467e6c8__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_k470a6f27__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k470a6f27() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k470a6f27, k_strata_kernel_segments_define_33ed1fd6_k470a6f27__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_k549c388a__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k549c388a() -> Arc<Vec<Tstrata_types_PrincipalId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k549c388a, k_strata_kernel_segments_define_33ed1fd6_k549c388a__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_k58b24510__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k58b24510() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k58b24510, k_strata_kernel_segments_define_33ed1fd6_k58b24510__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_k955d1e8a__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_k955d1e8a() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_k955d1e8a, k_strata_kernel_segments_define_33ed1fd6_k955d1e8a__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_kd35117e6__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kd35117e6() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_kd35117e6, k_strata_kernel_segments_define_33ed1fd6_kd35117e6__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_ke88b65cb__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_ke88b65cb() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_ke88b65cb, k_strata_kernel_segments_define_33ed1fd6_ke88b65cb__nm_init)) }

fn k_strata_kernel_segments_define_33ed1fd6_kf6b7092b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_define_33ed1fd6_kf6b7092b() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_define_33ed1fd6_kf6b7092b, k_strata_kernel_segments_define_33ed1fd6_kf6b7092b__nm_init)) }

pub fn k_strata_kernel_segments_define_33ed1fd6_l_0(mut cp_315: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>> {
return { let __c0 = cp_315; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Definition| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> { k_strata_kernel_segments_define_33ed1fd6_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_1(mut cp_313: Tstrata_types_TenantState, mut cp_314: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_kernel_segments_Definition) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026> {
return { let __c0 = cp_313; let __c1 = a0; let __c2 = cp_314; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_af620026 { k_strata_kernel_segments_define_33ed1fd6_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_af620026>) };
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_150(mut cp_151: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_152: u8;
t_152 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_151);
return ((t_152) ^ (1u8));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_184(mut cp_186: Tstrata_types_TenantSchema, mut cp_189: Tstrata_types_ObjectTypeId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_185: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_187: Tstrata_kernel_segments_Reads;
let mut t_188: Tstd_Set_ea0251ef;
t_185 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_187 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_186, a0.clone());
t_188 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(t_187, a0.f_2);
return k_std_set_has_8a7a6b7d_u(t_185, t_188, cp_189);
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_kernel_segments_Definition, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut t_5: u8;
let mut t_6: u8;
let mut r_312: Tstrata_types_Result_af620026;
t_5 = k_strata_types_TenantId_eq_dc38ce95_u(cp_3.f_0.clone(), a0.f_0.clone());
t_6 = ((t_5) ^ (1u8));
if (t_6) != 0 {
let mut t_7: Tstrata_types_ErrorKind;
let mut t_8: Tstrata_types_DomainError;
t_7 = __nm_c1a0de76569eee8d8();
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, __nm_t3d7c5c8d36da0981());
r_312 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(t_8)) };
} else {
r_312 = k_strata_kernel_segments_define_33ed1fd6_l_2_o0(cp_3, a0, cp_4, cp_34);
}
return r_312;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_218(mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_219: u8;
t_219 = ((a0.f_6) ^ (1u8));
return ((a0.f_5) & (t_219));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_27(mut cp_28: Tstrata_types_SegmentId, mut cp_31: Arc<String>, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_29: u8;
let mut t_30: u8;
let mut t_32: u8;
t_29 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_28);
t_30 = ((t_29) ^ (1u8));
t_32 = k_std_eq_str_3d2bf7a2_u(a0.f_1, cp_31);
return ((t_30) & (t_32));
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o0(mut cp_3: Tstrata_types_TenantState, mut a0: Tstrata_types_Context, mut cp_4: Tstrata_kernel_segments_Definition, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Tstrata_types_Result_af620026 {
let mut x_9: Arc<Vec<Tstrata_types_Check>>;
let mut t_10: Arc<String>;
let mut x_11: Tstd_Tuple2_4e3a805f;
let mut r_311: Tstrata_types_Result_af620026;
let mut r_312: Tstrata_types_Result_af620026;
x_9 = k_strata_kernel_segments_define_33ed1fd6_kf6b7092b();
t_10 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
x_11 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3.clone(), a0.f_1.clone(), t_10, x_9);
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
r_311 = k_strata_kernel_segments_define_33ed1fd6_l_2_o1(cp_4, x_11, cp_34, cp_3, a0);
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_310: Tstrata_types_DomainError;
v_310 = __f0.clone();
r_311 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_310)) };
}
_ => {
__nm_trap();
}
}
}
r_312 = r_311;
return r_312;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o1(mut cp_4: Tstrata_kernel_segments_Definition, mut x_11: Tstd_Tuple2_4e3a805f, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_3: Tstrata_types_TenantState, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut x_13: Arc<String>;
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut t_20: u8;
let mut r_26: Tstd_Tuple2_62acca40;
let mut r_309: Tstrata_types_Result_af620026;
let mut r_311: Tstrata_types_Result_af620026;
x_13 = k_std_str_trim_f3b21b62(cp_4.f_1.clone());
t_14 = __nm_bofu(((__nm_sblen(&*{x_13.clone()})) as u128));
t_15 = Big::S(0i64);
t_16 = __nm_beq(t_14, t_15);
t_17 = k_strata_kernel_segments_MAX_NAME_CHARS_5514e03b(0u8);
t_18 = k_std_str_char_len_96e96389(x_13.clone());
t_19 = __nm_blt(t_17, t_18);
t_20 = ((t_16) | (t_19));
if (t_20) != 0 {
let mut t_21: Tstrata_types_Check;
let mut x_22: Arc<Vec<Tstrata_types_Check>>;
let mut t_23: Tstrata_types_DomainError;
let mut t_24: Tstd_Option_6699705b;
t_21 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_t01f5e55f7720c9a0(), __nm_t67beea24ab527842());
x_22 = { let mut __t = x_11.f_1; let __v = t_21; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_23 = k_strata_kernel_segments_invalid_67836d3b_u(__nm_t062963d75ad2eef2(), x_22.clone());
t_24 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_23)) };
r_26 = Tstd_Tuple2_62acca40 { f_0: t_24, f_1: x_22 };
} else {
let mut t_25: Tstd_Option_6699705b;
t_25 = __nm_cf1311f71696000e6();
r_26 = Tstd_Tuple2_62acca40 { f_0: t_25, f_1: x_11.f_1 };
}
{ let __nm_s = r_26.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_309 = k_strata_kernel_segments_define_33ed1fd6_l_2_o2(cp_4, x_13, cp_34, r_26, cp_3, a0);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_308: Tstrata_types_DomainError;
v_308 = __f0.clone();
r_309 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_308)) };
}
_ => {
__nm_trap();
}
}
}
r_311 = r_309;
return r_311;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o10(mut cp_4: Tstrata_kernel_segments_Definition, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut r_149: Tstd_Tuple2_62acca40, mut v_97: Tstrata_kernel_segments_Analysis, mut cp_3: Tstrata_types_TenantState, mut x_98: u8, mut x_54: Tstd_Option_156801cc, mut a0: Tstrata_types_Context, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut t_153: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>;
let mut x_154: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_155: Big;
let mut t_156: Big;
let mut t_157: Big;
let mut t_158: Big;
let mut t_159: u8;
let mut r_174: Tstd_Tuple2_62acca40;
let mut r_297: Tstrata_types_Result_af620026;
let mut r_299: Tstrata_types_Result_af620026;
t_153 = { let __c0 = cp_4.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_150(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_154 = k_std_array_filter_2844d08f_u(t_153, cp_34);
t_155 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_156 = __nm_bofu((((x_154.len() as u64)) as u128));
t_157 = Big::S(1i64);
t_158 = __nm_badd(t_156, t_157);
t_159 = __nm_blt(t_155, t_158);
if (t_159) != 0 {
r_174 = k_strata_kernel_segments_define_33ed1fd6_l_2_o11(r_149);
} else {
let mut t_173: Tstd_Option_6699705b;
t_173 = __nm_cf1311f71696000e6();
r_174 = Tstd_Tuple2_62acca40 { f_0: t_173, f_1: r_149.f_1 };
}
{ let __nm_s = r_174.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_297 = k_strata_kernel_segments_define_33ed1fd6_l_2_o12(v_97, cp_4, r_174, cp_3, x_154, x_98, x_54, a0, x_13);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_296: Tstrata_types_DomainError;
v_296 = __f0.clone();
r_297 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_296)) };
}
_ => {
__nm_trap();
}
}
}
r_299 = r_297;
return r_299;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o11(mut r_149: Tstd_Tuple2_62acca40) -> Tstd_Tuple2_62acca40 {
let mut t_160: Big;
let mut t_161: Arc<String>;
let mut t_162: Arc<String>;
let mut t_163: Tstrata_types_Check;
let mut x_164: Arc<Vec<Tstrata_types_Check>>;
let mut t_165: Tstrata_types_ErrorKind;
let mut t_166: Big;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Tstrata_types_DomainError;
let mut t_171: Tstrata_types_DomainError;
let mut t_172: Tstd_Option_6699705b;
let mut r_174: Tstd_Tuple2_62acca40;
t_160 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_161 = __nm_bdec(t_160);
t_162 = __nm_cat(t_161, &*{" already"});
t_163 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_tfc34a0bdcc02a83b(), t_162);
x_164 = { let mut __t = r_149.f_1; let __v = t_163; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_165 = __nm_cfa2c4bd5bbabe6f5();
t_166 = k_strata_kernel_segments_MAX_SEGMENTS_fe2819bb(0u8);
t_167 = __nm_bdec(t_166);
t_168 = __nm_cat(__nm_tc6bbfd415a680969(), &*{t_167});
t_169 = __nm_cat(t_168, &*{" segments (SEG-029)"});
t_170 = k_strata_kernel_intent_DomainError_new_996df661_u(t_165, t_169);
t_171 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_170, x_164.clone());
t_172 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_171)) };
r_174 = Tstd_Tuple2_62acca40 { f_0: t_172, f_1: x_164 };
return r_174;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o12(mut v_97: Tstrata_kernel_segments_Analysis, mut cp_4: Tstrata_kernel_segments_Definition, mut r_174: Tstd_Tuple2_62acca40, mut cp_3: Tstrata_types_TenantState, mut x_154: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut x_98: u8, mut x_54: Tstd_Option_156801cc, mut a0: Tstrata_types_Context, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut t_175: Tstd_Set_ea0251ef;
let mut t_176: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_177: Tstd_Option_6699705b;
let mut t_178: Tstd_Tuple2_62acca40;
let mut t_179: Tstd_Tuple2_62acca40;
let mut t_181: u64;
let mut t_182: u64;
let mut r_295: Tstrata_types_Result_af620026;
let mut r_297: Tstrata_types_Result_af620026;
t_175 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(v_97.f_0.clone(), cp_4.f_2.clone());
t_176 = k_std_set_elements_f0e6db89(t_175);
t_177 = __nm_cf1311f71696000e6();
t_178 = Tstd_Tuple2_62acca40 { f_0: t_177, f_1: r_174.f_1 };
t_179 = t_178;
t_181 = 0u64;
t_182 = (t_176.len() as u64);
'l_L_183: loop {
__nm_tick("strata.kernel.segments.define");
let mut t_180: Tstrata_types_ObjectTypeId;
let mut r_215: Tstd_Tuple2_62acca40;
if ((((t_181) >= (t_182)) as u8)) != 0 {
break 'l_L_183;
} else {
}
t_180 = t_176[__nm_ix(t_181)].clone();
{ let __nm_s = t_179.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_215 = k_strata_kernel_segments_define_33ed1fd6_l_2_o13(cp_3.clone(), t_180, x_154.clone(), t_179);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
r_215 = t_179;
}
_ => {
__nm_trap();
}
}
}
t_179 = r_215;
t_181 = (t_181).wrapping_add(1u64);
}
{ let __nm_s = t_179.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_295 = k_strata_kernel_segments_define_33ed1fd6_l_2_o14(v_97, x_98, x_154, t_179, x_54, cp_4, a0, cp_3, x_13);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_294: Tstrata_types_DomainError;
v_294 = __f0.clone();
r_295 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_294)) };
}
_ => {
__nm_trap();
}
}
}
r_297 = r_295;
return r_297;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o13(mut cp_3: Tstrata_types_TenantState, mut t_180: Tstrata_types_ObjectTypeId, mut x_154: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut t_179: Tstd_Tuple2_62acca40) -> Tstd_Tuple2_62acca40 {
let mut t_190: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>;
let mut t_191: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut x_192: Big;
let mut t_193: Big;
let mut t_194: Big;
let mut t_195: Big;
let mut t_196: u8;
let mut r_213: Tstd_Tuple2_62acca40;
let mut r_215: Tstd_Tuple2_62acca40;
t_190 = { let __c0 = cp_3.f_5; let __c1 = t_180.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_184(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_191 = k_std_array_filter_2844d08f_u(t_190, x_154);
x_192 = __nm_bofu(((({t_191}.len() as u64)) as u128));
t_193 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_194 = Big::S(1i64);
t_195 = __nm_badd(x_192.clone(), t_194);
t_196 = __nm_blt(t_193, t_195);
if (t_196) != 0 {
let mut t_197: Arc<String>;
let mut t_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Tstrata_types_Check;
let mut x_201: Arc<Vec<Tstrata_types_Check>>;
let mut t_202: Tstrata_types_ErrorKind;
let mut t_203: Big;
let mut t_204: Arc<String>;
let mut t_205: Arc<String>;
let mut t_206: Arc<String>;
let mut t_207: Arc<String>;
let mut t_208: Arc<String>;
let mut t_209: Tstrata_types_DomainError;
let mut t_210: Tstrata_types_DomainError;
let mut t_211: Tstd_Option_6699705b;
t_197 = __nm_bdec(x_192);
t_198 = __nm_cat(t_197, &*{" segments read "});
t_199 = __nm_cat(t_198, &*{t_180.f_0.clone()});
t_200 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_t85b1b17709a40fd4(), t_199);
x_201 = { let mut __t = t_179.f_1; let __v = t_200; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_202 = __nm_cfa2c4bd5bbabe6f5();
t_203 = k_strata_kernel_segments_MAX_SEGMENTS_PER__c7770f69(0u8);
t_204 = __nm_bdec(t_203);
t_205 = __nm_cat(__nm_te8eecef5fe33f48d(), &*{t_204});
t_206 = __nm_cat(t_205, &*{" segments read "});
t_207 = __nm_cat(t_206, &*{t_180.f_0});
t_208 = __nm_cat(t_207, &*{" (SEG-029)"});
t_209 = k_strata_kernel_intent_DomainError_new_996df661_u(t_202, t_208);
t_210 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_209, x_201.clone());
t_211 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_210)) };
r_213 = Tstd_Tuple2_62acca40 { f_0: t_211, f_1: x_201 };
} else {
let mut t_212: Tstd_Option_6699705b;
t_212 = __nm_cf1311f71696000e6();
r_213 = Tstd_Tuple2_62acca40 { f_0: t_212, f_1: t_179.f_1 };
}
r_215 = r_213;
return r_215;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o14(mut v_97: Tstrata_kernel_segments_Analysis, mut x_98: u8, mut x_154: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut t_179: Tstd_Tuple2_62acca40, mut x_54: Tstd_Option_156801cc, mut cp_4: Tstrata_kernel_segments_Definition, mut a0: Tstrata_types_Context, mut cp_3: Tstrata_types_TenantState, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut t_216: u8;
let mut t_217: u8;
let mut r_242: Tstd_Tuple2_62acca40;
let mut r_293: Tstrata_types_Result_af620026;
let mut r_295: Tstrata_types_Result_af620026;
t_216 = ((v_97.f_1.clone()) ^ (1u8));
t_217 = ((x_98) & (t_216));
if (t_217) != 0 {
let mut t_220: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>;
let mut t_221: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut x_222: Big;
let mut t_223: Big;
let mut t_224: Big;
let mut t_225: Big;
let mut t_226: u8;
let mut r_240: Tstd_Tuple2_62acca40;
t_220 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_218(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
t_221 = k_std_array_filter_2844d08f_u(t_220, x_154);
x_222 = __nm_bofu(((({t_221}.len() as u64)) as u128));
t_223 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_224 = Big::S(1i64);
t_225 = __nm_badd(x_222.clone(), t_224);
t_226 = __nm_blt(t_223, t_225);
if (t_226) != 0 {
let mut t_227: Arc<String>;
let mut t_228: Arc<String>;
let mut t_229: Tstrata_types_Check;
let mut x_230: Arc<Vec<Tstrata_types_Check>>;
let mut t_231: Tstrata_types_ErrorKind;
let mut t_232: Big;
let mut t_233: Arc<String>;
let mut t_234: Arc<String>;
let mut t_235: Arc<String>;
let mut t_236: Tstrata_types_DomainError;
let mut t_237: Tstrata_types_DomainError;
let mut t_238: Tstd_Option_6699705b;
t_227 = __nm_bdec(x_222);
t_228 = __nm_cat(t_227, &*{" segments refresh in full"});
t_229 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_tc806c515b1fbbe8c(), t_228);
x_230 = { let mut __t = t_179.f_1; let __v = t_229; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_231 = __nm_cfa2c4bd5bbabe6f5();
t_232 = k_strata_kernel_segments_MAX_FULL_REFRESH__1233fa2e(0u8);
t_233 = __nm_bdec(t_232);
t_234 = __nm_cat(__nm_tc6bbfd415a680969(), &*{t_233});
t_235 = __nm_cat(t_234, &*{" time-dependent segments that are not indexable (SEG-1547)"});
t_236 = k_strata_kernel_intent_DomainError_new_996df661_u(t_231, t_235);
t_237 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_236, x_230.clone());
t_238 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_237)) };
r_240 = Tstd_Tuple2_62acca40 { f_0: t_238, f_1: x_230 };
} else {
let mut t_239: Tstd_Option_6699705b;
t_239 = __nm_cf1311f71696000e6();
r_240 = Tstd_Tuple2_62acca40 { f_0: t_239, f_1: t_179.f_1 };
}
r_242 = r_240;
} else {
let mut t_241: Tstd_Option_6699705b;
t_241 = __nm_cf1311f71696000e6();
r_242 = Tstd_Tuple2_62acca40 { f_0: t_241, f_1: t_179.f_1 };
}
{ let __nm_s = r_242.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6699705b::C0 => {
let mut t_243: Tstrata_types_Check;
let mut x_244: Arc<Vec<Tstrata_types_Check>>;
let mut r_247: u8;
let mut x_248: u8;
let mut r_251: u64;
let mut x_252: u64;
let mut r_258: Tstd_Option_1e1b3699;
let mut x_259: Tstd_Option_1e1b3699;
let mut t_260: Tstrata_types_SchemaVersion;
let mut r_262: u64;
let mut r_264: Tstd_Option_b2614e51;
let mut x_265: Tstrata_kernel_segments_Segment;
let mut t_266: Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>;
let mut t_267: Tstd_Map_b7f1bec7;
let mut r_269: Tstd_Option_dc91a3d8;
let mut t_270: Tstd_Map_b7f1bec7;
let mut t_271: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_272: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_273: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_274: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_275: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_276: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_277: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut r_279: Arc<Vec<Tstrata_types_SegmentId>>;
let mut r_286: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_287: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_288: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_289: Tstd_Option_52fe3950;
let mut x_290: Tstrata_kernel_segments_SegmentWrite;
let mut t_291: Tstrata_kernel_segments_Defined;
t_243 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_te56148e6b832cf08(), __nm_taac509641a5f53cd());
x_244 = { let mut __t = r_242.f_1; let __v = t_243; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_247 = 1u8;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_245: Tstrata_kernel_segments_Segment;
let mut t_246: u8;
v_245 = __f0.clone();
t_246 = k_strata_types_Expr_eq_d8adcf0d_u(v_245.f_3, cp_4.f_3.clone());
r_247 = ((t_246) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
x_248 = r_247;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_251 = 1u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_249: Tstrata_kernel_segments_Segment;
let mut r_250: u64;
v_249 = __f0.clone();
if (x_248) != 0 {
r_250 = (v_249.f_4).wrapping_add(1u64);
} else {
r_250 = v_249.f_4;
}
r_251 = r_250;
}
_ => {
__nm_trap();
}
}
}
x_252 = r_251;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_257: Tstrata_types_PrincipalId;
v_257 = __f0;
r_258 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(v_257)) };
}
_ => {
let mut r_254: Tstd_Option_1e1b3699;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_254 = __nm_c641457c101064e06();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_253: Tstrata_kernel_segments_Segment;
v_253 = __f0.clone();
r_254 = v_253.f_8;
}
_ => {
__nm_trap();
}
}
}
r_258 = r_254;
}
}
}
x_259 = r_258;
t_260 = cp_3.f_5.f_0;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_262 = 0u64;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_261: Tstrata_kernel_segments_Segment;
v_261 = __f0.clone();
r_262 = v_261.f_12;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
r_264 = __nm_c1fc3093bbf8bbf02();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_263: Tstrata_kernel_segments_Segment;
v_263 = __f0.clone();
r_264 = v_263.f_13;
}
_ => {
__nm_trap();
}
}
}
x_265 = Tstrata_kernel_segments_Segment { f_0: cp_4.f_0.clone(), f_1: x_13, f_2: cp_4.f_2, f_3: cp_4.f_3, f_4: x_252, f_5: x_98, f_6: v_97.f_1, f_7: cp_4.f_4, f_8: x_259, f_9: cp_4.f_5, f_10: cp_4.f_6, f_11: t_260, f_12: r_262, f_13: r_264 };
t_266 = { (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering> { k_strata_types_SegmentId_cmp_c8179957(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Tstd_Ordering>>) };
t_267 = k_std_map_empty_07528fba();
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_269 = __nm_c80391f55008301ea();
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_268: Tstrata_kernel_segments_Segment;
v_268 = __f0;
r_269 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_268.f_4)) };
}
_ => {
__nm_trap();
}
}
}
t_270 = k_std_map_insert_7ddb8aa8_u(t_266, t_267, cp_4.f_0.clone(), r_269);
t_271 = k_strata_kernel_segments_define_33ed1fd6_k3467e6c8();
t_272 = k_strata_kernel_segments_define_33ed1fd6_k300ce344();
t_273 = k_strata_kernel_segments_define_33ed1fd6_k58b24510();
t_274 = { let mut __t = t_273; let __v = x_265.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_275 = k_strata_kernel_segments_define_33ed1fd6_k00164bb4();
t_276 = k_strata_kernel_segments_define_33ed1fd6_k955d1e8a();
t_277 = k_strata_kernel_segments_define_33ed1fd6_k470a6f27();
if (x_248) != 0 {
let mut t_278: Arc<Vec<Tstrata_types_SegmentId>>;
t_278 = k_strata_kernel_segments_define_33ed1fd6_k00164bb4();
r_279 = { let mut __t = t_278; let __v = cp_4.f_0.clone(); __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_279 = k_strata_kernel_segments_define_33ed1fd6_k00164bb4();
}
if (x_248) != 0 {
let mut t_280: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_281: Tstrata_kernel_segments_BatchScope;
let mut t_282: Tstd_Option_9c2dd50d;
let mut t_283: Tstrata_types_SegmentReason;
let mut t_284: Tstrata_kernel_segments_Batch;
let mut t_285: Tstrata_kernel_segments_BatchChange;
t_280 = k_strata_kernel_segments_define_33ed1fd6_ke88b65cb();
t_281 = __nm_caef44d0f6b8c03c3();
t_282 = __nm_c0dea5eb309ec0d97();
t_283 = __nm_cbde3cbe25a328e16();
t_284 = Tstrata_kernel_segments_Batch { f_0: cp_4.f_0, f_1: t_281, f_2: x_252, f_3: t_282, f_4: t_283, f_5: 0u64, f_6: a0.f_3 };
t_285 = Tstrata_kernel_segments_BatchChange { v: Arc::new(__nm_Tstrata_kernel_segments_BatchChange::C0(t_284)) };
r_286 = { let mut __t = t_280; let __v = t_285; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
} else {
r_286 = k_strata_kernel_segments_define_33ed1fd6_ke88b65cb();
}
t_287 = k_strata_kernel_segments_define_33ed1fd6_k549c388a();
t_288 = k_strata_kernel_segments_define_33ed1fd6_kd35117e6();
t_289 = __nm_c32259c4b779414b1();
x_290 = Tstrata_kernel_segments_SegmentWrite { f_0: t_270, f_1: t_271, f_2: t_272, f_3: t_274, f_4: t_275, f_5: t_276, f_6: t_277, f_7: r_279, f_8: r_286, f_9: t_287, f_10: t_288, f_11: t_289 };
t_291 = Tstrata_kernel_segments_Defined { f_0: x_265, f_1: x_290, f_2: x_248, f_3: x_244 };
r_293 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C0(t_291)) };
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_292: Tstrata_types_DomainError;
v_292 = __f0;
r_293 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_292)) };
}
_ => {
__nm_trap();
}
}
}
r_295 = r_293;
return r_295;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o2(mut cp_4: Tstrata_kernel_segments_Definition, mut x_13: Arc<String>, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut r_26: Tstd_Tuple2_62acca40, mut cp_3: Tstrata_types_TenantState, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_af620026 {
let mut t_33: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>;
let mut x_35: u8;
let mut r_43: Tstd_Tuple2_62acca40;
let mut r_307: Tstrata_types_Result_af620026;
let mut r_309: Tstrata_types_Result_af620026;
t_33 = { let __c0 = cp_4.f_0.clone(); let __c1 = x_13.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_define_33ed1fd6_l_27(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_35 = k_std_array_any_831478f2_u(t_33, cp_34.clone());
if (x_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_Check;
let mut x_38: Arc<Vec<Tstrata_types_Check>>;
let mut t_39: Arc<String>;
let mut t_40: Tstrata_types_DomainError;
let mut t_41: Tstd_Option_6699705b;
t_36 = __nm_cat(x_13.clone(), &*{" is taken"});
t_37 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_t01f5e55f7720c9a0(), t_36);
x_38 = { let mut __t = r_26.f_1; let __v = t_37; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_39 = __nm_cat(__nm_te3b5c86578d7126f(), &*{x_13.clone()});
t_40 = k_strata_kernel_segments_invalid_67836d3b_u(t_39, x_38.clone());
t_41 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_40)) };
r_43 = Tstd_Tuple2_62acca40 { f_0: t_41, f_1: x_38 };
} else {
let mut t_42: Tstd_Option_6699705b;
t_42 = __nm_cf1311f71696000e6();
r_43 = Tstd_Tuple2_62acca40 { f_0: t_42, f_1: r_26.f_1 };
}
{ let __nm_s = r_43.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_307 = k_strata_kernel_segments_define_33ed1fd6_l_2_o3(cp_34, cp_4, r_43, cp_3, a0, x_13);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_306: Tstrata_types_DomainError;
v_306 = __f0.clone();
r_307 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_306)) };
}
_ => {
__nm_trap();
}
}
}
r_309 = r_307;
return r_309;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o3(mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_4: Tstrata_kernel_segments_Definition, mut r_43: Tstd_Tuple2_62acca40, mut cp_3: Tstrata_types_TenantState, mut a0: Tstrata_types_Context, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut t_44: Tstd_Option_156801cc;
let mut t_45: Tstd_Option_156801cc;
let mut t_47: u64;
let mut t_48: u64;
let mut x_54: Tstd_Option_156801cc;
let mut r_68: Tstd_Tuple2_62acca40;
let mut r_305: Tstrata_types_Result_af620026;
let mut r_307: Tstrata_types_Result_af620026;
t_44 = __nm_c0b418dca518a5a36();
t_45 = t_44;
t_47 = 0u64;
t_48 = (cp_34.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.segments.define");
let mut t_46: Tstrata_kernel_segments_Segment;
let mut r_53: Tstd_Option_156801cc;
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = cp_34[__nm_ix(t_47)].clone();
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_50: u8;
let mut r_51: Tstd_Option_156801cc;
t_50 = k_strata_types_SegmentId_eq_70eafeff_u(t_46.f_0.clone(), cp_4.f_0.clone());
if (t_50) != 0 {
r_51 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_46)) };
} else {
r_51 = __nm_c0b418dca518a5a36();
}
r_53 = r_51;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_52: Tstrata_kernel_segments_Segment;
v_52 = __f0;
r_53 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(v_52)) };
}
_ => {
__nm_trap();
}
}
}
t_45 = r_53;
t_47 = (t_47).wrapping_add(1u64);
}
x_54 = t_45;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_55: Tstd_Option_6699705b;
t_55 = __nm_cf1311f71696000e6();
r_68 = Tstd_Tuple2_62acca40 { f_0: t_55, f_1: r_43.f_1 };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_56: Tstrata_kernel_segments_Segment;
v_56 = __f0.clone();
r_68 = k_strata_kernel_segments_define_33ed1fd6_l_2_o4(v_56, cp_4.clone(), r_43);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_68.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_305 = k_strata_kernel_segments_define_33ed1fd6_l_2_o5(cp_3, cp_4, r_68, a0, cp_34, x_54, x_13);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_304: Tstrata_types_DomainError;
v_304 = __f0.clone();
r_305 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_304)) };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_305;
return r_307;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o4(mut v_56: Tstrata_kernel_segments_Segment, mut cp_4: Tstrata_kernel_segments_Definition, mut r_43: Tstd_Tuple2_62acca40) -> Tstd_Tuple2_62acca40 {
let mut t_57: u8;
let mut t_58: u8;
let mut t_59: u8;
let mut t_60: u8;
let mut t_61: u8;
let mut r_67: Tstd_Tuple2_62acca40;
let mut r_68: Tstd_Tuple2_62acca40;
t_57 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_56.f_2, cp_4.f_2);
t_58 = ((t_57) ^ (1u8));
t_59 = k_strata_types_FieldId_eq_929a38f5_u(v_56.f_9, cp_4.f_5);
t_60 = ((t_59) ^ (1u8));
t_61 = ((t_58) | (t_60));
if (t_61) != 0 {
let mut t_62: Tstrata_types_Check;
let mut x_63: Arc<Vec<Tstrata_types_Check>>;
let mut t_64: Tstrata_types_DomainError;
let mut t_65: Tstd_Option_6699705b;
t_62 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_t44f6d0dd5c543c84(), __nm_t67e09e3bc449485a());
x_63 = { let mut __t = r_43.f_1; let __v = t_62; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_64 = k_strata_kernel_segments_invalid_67836d3b_u(__nm_t346e500ba4e01e42(), x_63.clone());
t_65 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_64)) };
r_67 = Tstd_Tuple2_62acca40 { f_0: t_65, f_1: x_63 };
} else {
let mut t_66: Tstd_Option_6699705b;
t_66 = __nm_cf1311f71696000e6();
r_67 = Tstd_Tuple2_62acca40 { f_0: t_66, f_1: r_43.f_1 };
}
r_68 = r_67;
return r_68;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o5(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_kernel_segments_Definition, mut r_68: Tstd_Tuple2_62acca40, mut a0: Tstrata_types_Context, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut x_54: Tstd_Option_156801cc, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut x_69: Arc<Vec<Arc<String>>>;
let mut t_70: Big;
let mut t_71: Big;
let mut t_72: u8;
let mut r_95: Tstd_Tuple2_62acca40;
let mut r_303: Tstrata_types_Result_af620026;
let mut r_305: Tstrata_types_Result_af620026;
x_69 = k_strata_kernel_segments_principal_field_p_ce588556_u(cp_3.f_5.clone(), cp_4.f_2.clone(), cp_4.f_5.clone());
t_70 = Big::S(0i64);
t_71 = __nm_bofu((((x_69.len() as u64)) as u128));
t_72 = __nm_blt(t_70, t_71);
if (t_72) != 0 {
r_95 = k_strata_kernel_segments_define_33ed1fd6_l_2_o6(r_68, x_69);
} else {
let mut t_94: Tstd_Option_6699705b;
t_94 = __nm_cf1311f71696000e6();
r_95 = Tstd_Tuple2_62acca40 { f_0: t_94, f_1: r_68.f_1 };
}
{ let __nm_s = r_95.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_303 = k_strata_kernel_segments_define_33ed1fd6_l_2_o7(cp_3, a0, cp_4, r_95, cp_34, x_54, x_13);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_302: Tstrata_types_DomainError;
v_302 = __f0.clone();
r_303 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_302)) };
}
_ => {
__nm_trap();
}
}
}
r_305 = r_303;
return r_305;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o6(mut r_68: Tstd_Tuple2_62acca40, mut x_69: Arc<Vec<Arc<String>>>) -> Tstd_Tuple2_62acca40 {
let mut t_73: Arc<Vec<Tstrata_types_Check>>;
let mut t_75: u64;
let mut t_76: u64;
let mut x_79: Arc<Vec<Tstrata_types_Check>>;
let mut t_80: Tstd_Option_ac72a09a;
let mut t_81: Tstd_Option_ac72a09a;
let mut t_83: u64;
let mut t_84: u64;
let mut r_91: Arc<String>;
let mut t_92: Tstrata_types_DomainError;
let mut t_93: Tstd_Option_6699705b;
let mut r_95: Tstd_Tuple2_62acca40;
t_73 = r_68.f_1;
t_75 = 0u64;
t_76 = (x_69.len() as u64);
'l_L_77: loop {
__nm_tick("strata.kernel.segments.define");
let mut t_74: Arc<String>;
let mut t_78: Tstrata_types_Check;
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = x_69[__nm_ix(t_75)].clone();
t_78 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_t552098c326301b0a(), t_74);
{ let __v = t_78; __nm_push("strata.kernel.segments.define", &mut t_73, __v); }
t_75 = (t_75).wrapping_add(1u64);
}
x_79 = t_73;
t_80 = __nm_ce976b50b3a22bcf2();
t_81 = t_80;
t_83 = 0u64;
t_84 = (x_69.len() as u64);
'l_L_85: loop {
__nm_tick("strata.kernel.segments.define");
let mut t_82: Arc<String>;
let mut r_89: Tstd_Option_ac72a09a;
if ((((t_83) >= (t_84)) as u8)) != 0 {
break 'l_L_85;
} else {
}
t_82 = x_69[__nm_ix(t_83)].clone();
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_89 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_82)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
v_86 = __f0;
t_87 = __nm_cat(v_86, &*{"; "});
t_88 = __nm_cat(t_87, &*{t_82});
r_89 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_88)) };
}
_ => {
__nm_trap();
}
}
}
t_81 = r_89;
t_83 = (t_83).wrapping_add(1u64);
}
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_91 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_90: Arc<String>;
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
t_92 = k_strata_kernel_segments_invalid_67836d3b_u(r_91, x_79.clone());
t_93 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_92)) };
r_95 = Tstd_Tuple2_62acca40 { f_0: t_93, f_1: x_79 };
return r_95;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o7(mut cp_3: Tstrata_types_TenantState, mut a0: Tstrata_types_Context, mut cp_4: Tstrata_kernel_segments_Definition, mut r_95: Tstd_Tuple2_62acca40, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut x_54: Tstd_Option_156801cc, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut x_96: Tstd_Tuple2_ae1a42f6;
let mut r_301: Tstrata_types_Result_af620026;
let mut r_303: Tstrata_types_Result_af620026;
x_96 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_3.clone(), a0.f_1.clone(), cp_4.f_2.clone(), cp_4.f_5.clone(), cp_4.f_3.clone(), r_95.f_1);
{ let __nm_s = x_96.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
let mut v_97: Tstrata_kernel_segments_Analysis;
v_97 = __f0.clone();
r_301 = k_strata_kernel_segments_define_33ed1fd6_l_2_o8(v_97, cp_4, x_96, cp_34, cp_3, x_54, a0, x_13);
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
let mut v_300: Tstrata_types_DomainError;
v_300 = __f0.clone();
r_301 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_300)) };
}
_ => {
__nm_trap();
}
}
}
r_303 = r_301;
return r_303;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o8(mut v_97: Tstrata_kernel_segments_Analysis, mut cp_4: Tstrata_kernel_segments_Definition, mut x_96: Tstd_Tuple2_ae1a42f6, mut cp_34: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_3: Tstrata_types_TenantState, mut x_54: Tstd_Option_156801cc, mut a0: Tstrata_types_Context, mut x_13: Arc<String>) -> Tstrata_types_Result_af620026 {
let mut x_98: u8;
let mut r_149: Tstd_Tuple2_62acca40;
let mut r_299: Tstrata_types_Result_af620026;
let mut r_301: Tstrata_types_Result_af620026;
x_98 = v_97.f_0.f_3.clone();
if (x_98) != 0 {
r_149 = k_strata_kernel_segments_define_33ed1fd6_l_2_o9(cp_4.clone(), x_96, v_97.clone());
} else {
let mut r_148: Tstd_Tuple2_62acca40;
{ let __nm_s = cp_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_142: Tstd_Option_6699705b;
t_142 = __nm_cf1311f71696000e6();
r_148 = Tstd_Tuple2_62acca40 { f_0: t_142, f_1: x_96.f_1 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut t_144: Tstrata_types_Check;
let mut x_145: Arc<Vec<Tstrata_types_Check>>;
let mut t_146: Tstrata_types_DomainError;
let mut t_147: Tstd_Option_6699705b;
t_144 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_tea8f853c85deede8(), __nm_t13eb08c708c5e6dc());
x_145 = { let mut __t = x_96.f_1; let __v = t_144; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_146 = k_strata_kernel_segments_invalid_67836d3b_u(__nm_tc4cf7be330241886(), x_145.clone());
t_147 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_146)) };
r_148 = Tstd_Tuple2_62acca40 { f_0: t_147, f_1: x_145 };
}
_ => {
__nm_trap();
}
}
}
r_149 = r_148;
}
{ let __nm_s = r_149.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6699705b::C0 => {
r_299 = k_strata_kernel_segments_define_33ed1fd6_l_2_o10(cp_4, cp_34, r_149, v_97, cp_3, x_98, x_54, a0, x_13);
}
__nm_Tstd_Option_6699705b::C1(__f0) => {
let mut v_298: Tstrata_types_DomainError;
v_298 = __f0.clone();
r_299 = Tstrata_types_Result_af620026 { v: Arc::new(__nm_Tstrata_types_Result_af620026::C1(v_298)) };
}
_ => {
__nm_trap();
}
}
}
r_301 = r_299;
return r_301;
}

pub fn k_strata_kernel_segments_define_33ed1fd6_l_2_o9(mut cp_4: Tstrata_kernel_segments_Definition, mut x_96: Tstd_Tuple2_ae1a42f6, mut v_97: Tstrata_kernel_segments_Analysis) -> Tstd_Tuple2_62acca40 {
let mut r_141: Tstd_Tuple2_62acca40;
let mut r_149: Tstd_Tuple2_62acca40;
{ let __nm_s = cp_4.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e029f5cd::C0 => {
let mut t_99: Tstrata_types_Check;
let mut x_100: Arc<Vec<Tstrata_types_Check>>;
let mut t_101: Tstrata_types_DomainError;
let mut t_102: Tstd_Option_6699705b;
t_99 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_tea8f853c85deede8(), __nm_tceb0d163006e63b0());
x_100 = { let mut __t = x_96.f_1; let __v = t_99; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_101 = k_strata_kernel_segments_invalid_67836d3b_u(__nm_t75f6320ee78f4a0d(), x_100.clone());
t_102 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_101)) };
r_141 = Tstd_Tuple2_62acca40 { f_0: t_102, f_1: x_100 };
}
__nm_Tstd_Option_e029f5cd::C1(__f0) => {
let mut v_103: u32;
let mut r_104: u32;
let mut x_105: u32;
let mut t_106: Big;
let mut t_107: Big;
let mut t_108: u8;
let mut t_109: u32;
let mut t_110: Big;
let mut t_111: Big;
let mut t_112: u8;
let mut t_113: u8;
let mut r_140: Tstd_Tuple2_62acca40;
v_103 = __f0;
if (v_97.f_1) != 0 {
r_104 = k_strata_kernel_segments_MIN_REFRESH_SECON_3af568fc(0u8);
} else {
r_104 = k_strata_kernel_segments_MIN_FULL_REFRESH__a43febeb(0u8);
}
x_105 = r_104;
t_106 = __nm_bofu(((v_103) as u128));
t_107 = __nm_bofu(((x_105) as u128));
t_108 = __nm_blt(t_106, t_107);
t_109 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_110 = __nm_bofu(((t_109) as u128));
t_111 = __nm_bofu(((v_103) as u128));
t_112 = __nm_blt(t_110, t_111);
t_113 = ((t_108) | (t_112));
if (t_113) != 0 {
let mut t_114: Big;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Big;
let mut t_118: Arc<String>;
let mut t_119: Arc<String>;
let mut t_120: Arc<String>;
let mut t_121: u32;
let mut t_122: Big;
let mut t_123: Arc<String>;
let mut t_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Tstrata_types_Check;
let mut x_127: Arc<Vec<Tstrata_types_Check>>;
let mut t_128: Big;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: u32;
let mut t_133: Big;
let mut t_134: Arc<String>;
let mut t_135: Arc<String>;
let mut t_136: Arc<String>;
let mut t_137: Tstrata_types_DomainError;
let mut t_138: Tstd_Option_6699705b;
t_114 = __nm_bofu(((v_103) as u128));
t_115 = __nm_bdec(t_114);
t_116 = __nm_cat(t_115, &*{" s is outside "});
t_117 = __nm_bofu(((x_105) as u128));
t_118 = __nm_bdec(t_117);
t_119 = __nm_cat(t_116, &*{t_118});
t_120 = __nm_cat(t_119, &*{" s to "});
t_121 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_122 = __nm_bofu(((t_121) as u128));
t_123 = __nm_bdec(t_122);
t_124 = __nm_cat(t_120, &*{t_123});
t_125 = __nm_cat(t_124, &*{" s"});
t_126 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_tea8f853c85deede8(), t_125);
x_127 = { let mut __t = x_96.f_1; let __v = t_126; __nm_push("strata.kernel.segments.define", &mut __t, __v); __t };
t_128 = __nm_bofu(((x_105) as u128));
t_129 = __nm_bdec(t_128);
t_130 = __nm_cat(__nm_t0a940f946860b811(), &*{t_129});
t_131 = __nm_cat(t_130, &*{" to "});
t_132 = k_strata_kernel_segments_MAX_REFRESH_SECON_24746523(0u8);
t_133 = __nm_bofu(((t_132) as u128));
t_134 = __nm_bdec(t_133);
t_135 = __nm_cat(t_131, &*{t_134});
t_136 = __nm_cat(t_135, &*{" seconds (SEG-017, SEG-1546)"});
t_137 = k_strata_kernel_segments_invalid_67836d3b_u(t_136, x_127.clone());
t_138 = Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C1(t_137)) };
r_140 = Tstd_Tuple2_62acca40 { f_0: t_138, f_1: x_127 };
} else {
let mut t_139: Tstd_Option_6699705b;
t_139 = __nm_cf1311f71696000e6();
r_140 = Tstd_Tuple2_62acca40 { f_0: t_139, f_1: x_96.f_1 };
}
r_141 = r_140;
}
_ => {
__nm_trap();
}
}
}
r_149 = r_141;
return r_149;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>>) };
}

fn k_strata_kernel_segments_definer_problems_777608ef_kc05578d3__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_kc05578d3() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_definer_problems_777608ef_kc05578d3, k_strata_kernel_segments_definer_problems_777608ef_kc05578d3__nm_init)) }

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_0(mut cp_74: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>> {
return { let __c0 = cp_74; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_1(mut cp_72: Tstrata_types_TenantState, mut cp_73: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; let __c1 = cp_72; let __c2 = cp_73; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_definer_problems_777608ef_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_2(mut cp_69: Tstrata_types_ObjectTypeId, mut cp_70: Tstrata_types_TenantState, mut cp_71: Tstrata_types_Principal, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_69; let __c1 = a0; let __c2 = cp_70; let __c3 = cp_71; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_definer_problems_777608ef_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_23(mut cp_24: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_24, f_1: a0 };
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_3(mut cp_8: Tstrata_types_ObjectTypeId, mut cp_14: Tstrata_types_FieldId, mut cp_38: Tstrata_types_TenantState, mut cp_39: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<Vec<Arc<String>>> {
let mut t_4: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_5: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>;
let mut t_10: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_11: u64;
let mut t_12: u64;
let mut t_15: Tstd_Tuple2_8f02d251;
let mut t_16: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_17: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_19: u64;
let mut t_20: u64;
let mut t_30: Tstd_Set_ea0251ef;
let mut t_31: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut t_32: Arc<Vec<Arc<String>>>;
let mut t_33: Arc<Vec<Arc<String>>>;
let mut t_35: u64;
let mut t_36: u64;
let mut t_47: Arc<Vec<Arc<String>>>;
let mut t_49: u64;
let mut t_50: u64;
t_4 = k_std_map_values_3b09f76e(a0.f_2.clone());
t_5 = k_std_set_elements_78e553b6(a0.f_0.clone());
t_9 = { let __c0 = cp_8.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_10 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_11 = 0u64;
t_12 = (t_5.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_5[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
t_15 = Tstd_Tuple2_8f02d251 { f_0: cp_8.clone(), f_1: cp_14 };
t_16 = { let mut __t = t_10; let __v = t_15; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_4.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.definer_problems");
let mut t_18: Tstd_Tuple2_b29f2922;
let mut t_22: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>;
let mut t_26: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_27: u64;
let mut t_28: u64;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_4[__nm_ix(t_19)].clone();
t_22 = k_std_set_elements_78e553b6(t_18.f_1);
t_25 = { let __c0 = t_18.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_definer_problems_777608ef_l_23(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_26 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_27 = 0u64;
t_28 = (t_22.len() as u64);
'l_L_29: loop {
__nm_tick("strata.kernel.segments.definer_problems");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
{ let __v = (&*(t_25.clone()))(t_22[__nm_ix(t_27)].clone()); __nm_push("strata.kernel.segments.definer_problems", &mut t_26, __v); }
t_27 = (t_27).wrapping_add(1u64);
}
t_17 = k_std_array_concat_b1c4d4b8_u(t_17, t_26);
t_19 = (t_19).wrapping_add(1u64);
}
t_30 = k_strata_kernel_segments_Reads_objects_2d4b8dc0_u(a0, cp_8);
t_31 = k_std_set_elements_f0e6db89(t_30);
t_32 = k_strata_kernel_segments_definer_problems_777608ef_kc05578d3();
t_33 = t_32;
t_35 = 0u64;
t_36 = (t_31.len() as u64);
'l_L_37: loop {
__nm_tick("strata.kernel.segments.definer_problems");
let mut t_34: Tstrata_types_ObjectTypeId;
let mut t_40: Tstrata_types_Action;
let mut t_41: Tstrata_types_Resource;
let mut t_42: u8;
let mut t_43: u8;
let mut r_46: Arc<Vec<Arc<String>>>;
if ((((t_35) >= (t_36)) as u8)) != 0 {
break 'l_L_37;
} else {
}
t_34 = t_31[__nm_ix(t_35)].clone();
t_40 = __nm_cd8553772cad69445();
t_41 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_34.clone())) };
t_42 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_38.clone(), cp_39.clone(), t_40, t_41);
t_43 = ((t_42) ^ (1u8));
if (t_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
t_44 = __nm_cat(__nm_tecbb2ffbf6e98783(), &*{t_34.f_0});
t_45 = __nm_cat(t_44, &*{", which the predicate reads (SEG-005)"});
r_46 = { let mut __t = t_33; let __v = t_45; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_46 = t_33;
}
t_33 = r_46;
t_35 = (t_35).wrapping_add(1u64);
}
t_47 = t_33;
t_49 = 0u64;
t_50 = (t_17.len() as u64);
'l_L_51: loop {
__nm_tick("strata.kernel.segments.definer_problems");
let mut t_48: Tstd_Tuple2_8f02d251;
let mut t_52: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_53: Tstd_Map_8000f1a8;
let mut t_54: Tstd_Option_c840c1c2;
let mut r_62: u8;
let mut r_68: Arc<Vec<Arc<String>>>;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_17[__nm_ix(t_49)].clone();
t_52 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_53 = cp_38.f_5.f_1.clone();
t_54 = k_std_map_get_72d7be2b_u(t_52, t_53, t_48.f_0.clone());
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_62 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_55: Tstrata_types_ObjectTypeDef;
let mut t_56: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_0e9265c3;
let mut r_61: u8;
v_55 = __f0;
t_56 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_57f6cd71_u(t_56, v_55.f_2, t_48.f_1.clone());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_61 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_58: Tstrata_types_FieldDef;
let mut r_60: u8;
v_58 = __f0;
{ let __nm_s = v_58.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_60 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_60 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
_ => {
__nm_trap();
}
}
}
if (r_62) != 0 {
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
t_63 = t_48.f_0.f_0;
t_64 = __nm_cat(t_63, &*{"."});
t_65 = t_48.f_1.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{" has a read rule, so who may see it depends on the reader; a segment may not name it (SEG-005)"});
r_68 = { let mut __t = t_47; let __v = t_67; __nm_push("strata.kernel.segments.definer_problems", &mut __t, __v); __t };
} else {
r_68 = t_47;
}
t_47 = r_68;
t_49 = (t_49).wrapping_add(1u64);
}
return t_47;
}

pub fn k_strata_kernel_segments_definer_problems_777608ef_l_6(mut cp_7: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_7, f_1: a0 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
}

fn k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8__nm_init() -> Arc<Vec<Big>> {
return Arc::new(Vec::<Big>::new());
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8, k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8__nm_init)) }

fn k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155__nm_init() -> Arc<Vec<Big>> {
let mut t_0: Arc<Vec<Big>>;
let mut t_1: Big;
t_0 = Arc::new(Vec::<Big>::new());
t_1 = Big::S(0i64);
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155() -> Arc<Vec<Big>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155, k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155__nm_init)) }

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
let mut t_2: Arc<Vec<Big>>;
let mut x_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<Vec<u8>>;
let mut x_9: Arc<Vec<u8>>;
let mut t_10: Big;
let mut t_23: Arc<dyn Fn(Big) -> u8>;
let mut x_24: Arc<Vec<u8>>;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Arc<Vec<Big>>;
let mut t_28: u64;
let mut t_29: u64;
let mut x_50: Arc<Vec<Big>>;
let mut x_51: Arc<String>;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Big;
let mut t_55: u64;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Big;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u64;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Big;
let mut t_66: Big;
let mut t_67: Big;
let mut t_68: u64;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: Big;
let mut t_75: u64;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Big;
let mut t_80: Big;
let mut t_81: Big;
let mut t_82: u64;
let mut t_83: Arc<String>;
let mut x_84: Arc<String>;
let mut t_85: Tstrata_types_Uuid;
t_2 = k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155();
x_3 = k_std_unicode_encode_7dd1ca56(t_2);
t_4 = __nm_cat(__nm_tf04213134e2030ff(), &*{x_3.clone()});
t_5 = __nm_cat(t_4, &*{cp_1.f_0});
t_6 = __nm_cat(t_5, &*{x_3});
t_7 = __nm_cat(t_6, &*{a0.f_0});
t_8 = k_std_str_bytes_33c0a508(t_7);
x_9 = k_std_crypto_sha256_49443120(t_8);
t_10 = Big::S(16i64);
t_23 = { let __c0 = x_9; (Arc::new(move |_a0: Big| -> u8 { k_strata_kernel_segments_derive_segment_id_5a47b808_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Big) -> u8>) };
x_24 = k_std_array_tabulate_bd59c5d5_u(t_10, t_23);
t_25 = k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8();
t_26 = t_25;
t_28 = 0u64;
t_29 = (x_24.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.segments.derive_segment_id");
let mut t_27: u8;
let mut t_31: Big;
let mut t_32: u8;
let mut t_33: u8;
let mut x_34: Big;
let mut t_35: u8;
let mut x_36: Big;
let mut t_37: Big;
let mut t_38: u8;
let mut r_41: Big;
let mut x_42: Big;
let mut t_43: Big;
let mut t_44: u8;
let mut r_47: Big;
let mut x_48: Big;
let mut t_49: Arc<Vec<Big>>;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = x_24[__nm_ix(t_28)].clone();
t_31 = Big::S(4i64);
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_blt(Big::S(255i64), t_31.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"u8 out of range"});
} else {
}
t_32 = ((__nm_btos(t_31)) as u8);
if ((((t_32) >= (8u8)) as u8)) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"shift amount out of range"});
} else {
}
t_33 = (t_27).wrapping_shr((t_32) as u32);
x_34 = __nm_bofu(((t_33) as u128));
t_35 = ((t_27) & (15u8));
x_36 = __nm_bofu(((t_35) as u128));
t_37 = Big::S(10i64);
t_38 = __nm_blt(x_34.clone(), t_37);
if (t_38) != 0 {
let mut t_39: Big;
t_39 = Big::S(48i64);
r_41 = __nm_badd(x_34, t_39);
} else {
let mut t_40: Big;
t_40 = Big::S(87i64);
r_41 = __nm_badd(x_34, t_40);
}
x_42 = r_41;
t_43 = Big::S(10i64);
t_44 = __nm_blt(x_36.clone(), t_43);
if (t_44) != 0 {
let mut t_45: Big;
t_45 = Big::S(48i64);
r_47 = __nm_badd(x_36, t_45);
} else {
let mut t_46: Big;
t_46 = Big::S(87i64);
r_47 = __nm_badd(x_36, t_46);
}
x_48 = r_47;
t_49 = { let mut __t = t_26; let __v = x_42; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_26 = { let mut __t = t_49; let __v = x_48; __nm_push("strata.kernel.segments.derive_segment_id", &mut __t, __v); __t };
t_28 = (t_28).wrapping_add(1u64);
}
x_50 = t_26;
x_51 = k_std_unicode_encode_7dd1ca56(x_50);
t_52 = Big::S(0i64);
t_53 = Big::S(8i64);
t_54 = __nm_bofu(((__nm_sblen(&*{x_51.clone()})) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), t_52.clone())) | (__nm_blt(__nm_bsub(t_54.clone(), t_52.clone()), t_53.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_55 = (((__nm_btos(t_52.clone())) as u64)).wrapping_add(((__nm_btos(t_53.clone())) as u64));
if ((((((__nm_sbound(&*{x_51.clone()}, ((__nm_btos(t_52.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_51.clone()}, t_55)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_56 = __nm_sslice(&*{x_51.clone()}, ((__nm_btos(t_52)) as u64), ((__nm_btos(t_53)) as u64));
t_57 = __nm_cat(t_56, &*{"-"});
t_58 = Big::S(8i64);
t_59 = Big::S(4i64);
t_60 = __nm_bofu(((__nm_sblen(&*{x_51.clone()})) as u128));
if (((__nm_blt(t_58.clone(), Big::S(0i64))) | (((__nm_blt(t_59.clone(), Big::S(0i64))) | (((__nm_blt(t_60.clone(), t_58.clone())) | (__nm_blt(__nm_bsub(t_60.clone(), t_58.clone()), t_59.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_61 = (((__nm_btos(t_58.clone())) as u64)).wrapping_add(((__nm_btos(t_59.clone())) as u64));
if ((((((__nm_sbound(&*{x_51.clone()}, ((__nm_btos(t_58.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_51.clone()}, t_61)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_62 = __nm_sslice(&*{x_51.clone()}, ((__nm_btos(t_58)) as u64), ((__nm_btos(t_59)) as u64));
t_63 = __nm_cat(t_57, &*{t_62});
t_64 = __nm_cat(t_63, &*{"-"});
t_65 = Big::S(12i64);
t_66 = Big::S(4i64);
t_67 = __nm_bofu(((__nm_sblen(&*{x_51.clone()})) as u128));
if (((__nm_blt(t_65.clone(), Big::S(0i64))) | (((__nm_blt(t_66.clone(), Big::S(0i64))) | (((__nm_blt(t_67.clone(), t_65.clone())) | (__nm_blt(__nm_bsub(t_67.clone(), t_65.clone()), t_66.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_68 = (((__nm_btos(t_65.clone())) as u64)).wrapping_add(((__nm_btos(t_66.clone())) as u64));
if ((((((__nm_sbound(&*{x_51.clone()}, ((__nm_btos(t_65.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_51.clone()}, t_68)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_69 = __nm_sslice(&*{x_51.clone()}, ((__nm_btos(t_65)) as u64), ((__nm_btos(t_66)) as u64));
t_70 = __nm_cat(t_64, &*{t_69});
t_71 = __nm_cat(t_70, &*{"-"});
t_72 = Big::S(16i64);
t_73 = Big::S(4i64);
t_74 = __nm_bofu(((__nm_sblen(&*{x_51.clone()})) as u128));
if (((__nm_blt(t_72.clone(), Big::S(0i64))) | (((__nm_blt(t_73.clone(), Big::S(0i64))) | (((__nm_blt(t_74.clone(), t_72.clone())) | (__nm_blt(__nm_bsub(t_74.clone(), t_72.clone()), t_73.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_75 = (((__nm_btos(t_72.clone())) as u64)).wrapping_add(((__nm_btos(t_73.clone())) as u64));
if ((((((__nm_sbound(&*{x_51.clone()}, ((__nm_btos(t_72.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_51.clone()}, t_75)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_76 = __nm_sslice(&*{x_51.clone()}, ((__nm_btos(t_72)) as u64), ((__nm_btos(t_73)) as u64));
t_77 = __nm_cat(t_71, &*{t_76});
t_78 = __nm_cat(t_77, &*{"-"});
t_79 = Big::S(20i64);
t_80 = Big::S(12i64);
t_81 = __nm_bofu(((__nm_sblen(&*{x_51.clone()})) as u128));
if (((__nm_blt(t_79.clone(), Big::S(0i64))) | (((__nm_blt(t_80.clone(), Big::S(0i64))) | (((__nm_blt(t_81.clone(), t_79.clone())) | (__nm_blt(__nm_bsub(t_81.clone(), t_79.clone()), t_80.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: range out of bounds"});
} else {
}
t_82 = (((__nm_btos(t_79.clone())) as u64)).wrapping_add(((__nm_btos(t_80.clone())) as u64));
if ((((((__nm_sbound(&*{x_51.clone()}, ((__nm_btos(t_79.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_51.clone()}, t_82)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"str.slice: not on character boundaries"});
} else {
}
t_83 = __nm_sslice(&*{x_51}, ((__nm_btos(t_79)) as u64), ((__nm_btos(t_80)) as u64));
x_84 = __nm_cat(t_78, &*{t_83});
t_85 = Tstrata_types_Uuid { f_0: x_84 };
return Tstrata_types_SegmentId { f_0: t_85 };
}

pub fn k_strata_kernel_segments_derive_segment_id_5a47b808_l_11(mut cp_12: Arc<Vec<u8>>, mut a0: Big) -> u8 {
let mut t_13: Big;
let mut x_14: u8;
let mut t_15: Big;
let mut t_16: u8;
let mut r_22: u8;
t_13 = __nm_bofu((((cp_12.len() as u64)) as u128));
if (((__nm_blt(a0.clone(), Big::S(0i64))) | (__nm_ble(t_13, a0.clone())))) != 0 {
__nm_fail("strata.kernel.segments.derive_segment_id", &*{"array: out of bounds"});
} else {
}
x_14 = {cp_12}[__nm_ix(((__nm_btos(a0.clone())) as u64))].clone();
t_15 = Big::S(6i64);
t_16 = __nm_beq(a0.clone(), t_15);
if (t_16) != 0 {
let mut t_17: u8;
t_17 = ((x_14) & (15u8));
r_22 = ((t_17) | (128u8));
} else {
let mut t_18: Big;
let mut t_19: u8;
let mut r_21: u8;
t_18 = Big::S(8i64);
t_19 = __nm_beq(a0, t_18);
if (t_19) != 0 {
let mut t_20: u8;
t_20 = ((x_14) & (63u8));
r_21 = ((t_20) | (128u8));
} else {
r_21 = x_14;
}
r_22 = r_21;
}
return r_22;
}

pub fn k_strata_kernel_segments_draft_875a5cd2(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> { k_strata_kernel_segments_draft_875a5cd2_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>>) };
}

fn k_strata_kernel_segments_draft_875a5cd2_k12528586__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_draft_875a5cd2_k12528586() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_draft_875a5cd2_k12528586, k_strata_kernel_segments_draft_875a5cd2_k12528586__nm_init)) }

fn k_strata_kernel_segments_draft_875a5cd2_ke9f16488__nm_init() -> Arc<Vec<u8>> {
let mut t_0: Arc<Vec<u8>>;
let mut t_1: Arc<Vec<u8>>;
let mut t_2: Arc<Vec<u8>>;
let mut t_3: Arc<Vec<u8>>;
let mut t_4: Arc<Vec<u8>>;
let mut t_5: Arc<Vec<u8>>;
let mut t_6: Arc<Vec<u8>>;
let mut t_7: Arc<Vec<u8>>;
let mut t_8: Arc<Vec<u8>>;
let mut t_9: Arc<Vec<u8>>;
let mut t_10: Arc<Vec<u8>>;
let mut t_11: Arc<Vec<u8>>;
let mut t_12: Arc<Vec<u8>>;
let mut t_13: Arc<Vec<u8>>;
let mut t_14: Arc<Vec<u8>>;
let mut t_15: Arc<Vec<u8>>;
t_0 = Arc::new(Vec::<u8>::new());
t_1 = { let mut __t = t_0; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
return { let mut __t = t_15; let __v = 0u8; __nm_push("strata.kernel.segments.draft", &mut __t, __v); __t };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_ke9f16488() -> Arc<Vec<u8>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_draft_875a5cd2_ke9f16488, k_strata_kernel_segments_draft_875a5cd2_ke9f16488__nm_init)) }

pub fn k_strata_kernel_segments_draft_875a5cd2_l_0(mut cp_52: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>> {
return { let __c0 = cp_52; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> { k_strata_kernel_segments_draft_875a5cd2_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_1(mut cp_50: Tstrata_types_TenantState, mut cp_51: Tstrata_types_Principal, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>> {
return { let __c0 = cp_50; let __c1 = cp_51; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> { k_strata_kernel_segments_draft_875a5cd2_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_2(mut cp_47: Tstrata_types_TenantState, mut cp_48: Tstrata_types_Principal, mut cp_49: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3> {
return { let __c0 = cp_47; let __c1 = cp_48; let __c2 = cp_49; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Expr| -> Tstrata_types_Result_ed72a8d3 { k_strata_kernel_segments_draft_875a5cd2_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3>) };
}

pub fn k_strata_kernel_segments_draft_875a5cd2_l_3(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_Principal, mut cp_10: Tstrata_types_ObjectTypeId, mut cp_11: Tstrata_types_FieldId, mut a0: Tstrata_types_Expr) -> Tstrata_types_Result_ed72a8d3 {
let mut t_6: Arc<String>;
let mut t_7: Arc<Vec<Tstrata_types_Check>>;
let mut x_8: Tstd_Tuple2_4e3a805f;
let mut r_46: Tstrata_types_Result_ed72a8d3;
t_6 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_7 = k_strata_kernel_segments_draft_875a5cd2_k12528586();
x_8 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_4.clone(), cp_5.clone(), t_6, t_7);
{ let __nm_s = x_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut x_12: Arc<Vec<Arc<String>>>;
let mut t_13: Big;
let mut t_14: Big;
let mut t_15: u8;
let mut r_44: Tstrata_types_Result_ed72a8d3;
x_12 = k_strata_kernel_segments_principal_field_p_ce588556_u(cp_4.f_5.clone(), cp_10.clone(), cp_11.clone());
t_13 = __nm_bofu((((x_12.len() as u64)) as u128));
t_14 = Big::S(0i64);
t_15 = __nm_beq(t_13, t_14);
if (t_15) != 0 {
let mut x_16: Tstd_Tuple2_ae1a42f6;
let mut r_28: Tstrata_types_Result_ed72a8d3;
x_16 = k_strata_kernel_segments_predicate_check_8e73533e_u(cp_4.clone(), cp_5, cp_10.clone(), cp_11.clone(), a0.clone(), x_8.f_1);
{ let __nm_s = x_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d495bdd6::C0(__f0) => {
let mut v_17: Tstrata_kernel_segments_Analysis;
let mut t_18: Arc<Vec<u8>>;
let mut t_19: Tstrata_types_SegmentId;
let mut t_20: u8;
let mut t_21: Tstd_Option_e029f5cd;
let mut t_22: Tstd_Option_1e1b3699;
let mut t_23: Tstrata_types_SchemaVersion;
let mut t_24: Tstd_Option_b2614e51;
let mut x_25: Tstrata_kernel_segments_Segment;
let mut t_26: Tstd_Tuple2_087c59bd;
v_17 = __f0;
t_18 = k_strata_kernel_segments_draft_875a5cd2_ke9f16488();
t_19 = k_strata_kernel_segments_segment_id_of_6f5db838(t_18);
t_20 = v_17.f_0.f_3.clone();
t_21 = __nm_c7b2276ccfbf317bf();
t_22 = __nm_c641457c101064e06();
t_23 = cp_4.f_5.f_0;
t_24 = __nm_c1fc3093bbf8bbf02();
x_25 = Tstrata_kernel_segments_Segment { f_0: t_19, f_1: __nm_t73e1ba5feb5a9c4d(), f_2: cp_10, f_3: a0, f_4: 0u64, f_5: t_20, f_6: v_17.f_1, f_7: t_21, f_8: t_22, f_9: cp_11, f_10: 0u8, f_11: t_23, f_12: 0u64, f_13: t_24 };
t_26 = Tstd_Tuple2_087c59bd { f_0: x_25, f_1: v_17.f_0 };
r_28 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C0(t_26)) };
}
__nm_Tstrata_types_Result_d495bdd6::C1(__f0) => {
let mut v_27: Tstrata_types_DomainError;
v_27 = __f0;
r_28 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(v_27)) };
}
_ => {
__nm_trap();
}
}
}
r_44 = r_28;
} else {
let mut t_29: Tstd_Option_ac72a09a;
let mut t_30: Tstd_Option_ac72a09a;
let mut t_32: u64;
let mut t_33: u64;
let mut x_39: Tstd_Option_ac72a09a;
let mut r_41: Arc<String>;
let mut x_42: Arc<String>;
let mut t_43: Tstrata_types_DomainError;
t_29 = __nm_ce976b50b3a22bcf2();
t_30 = t_29;
t_32 = 0u64;
t_33 = (x_12.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.draft");
let mut t_31: Arc<String>;
let mut r_38: Tstd_Option_ac72a09a;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = x_12[__nm_ix(t_32)].clone();
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_31)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
v_35 = __f0;
t_36 = __nm_cat(v_35, &*{"; "});
t_37 = __nm_cat(t_36, &*{t_31});
r_38 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
x_39 = t_30;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_40: Arc<String>;
v_40 = __f0;
r_41 = v_40;
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
t_43 = k_strata_kernel_segments_invalid_67836d3b_u(x_42, x_8.f_1);
r_44 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(t_43)) };
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_45: Tstrata_types_DomainError;
v_45 = __f0;
r_46 = Tstrata_types_Result_ed72a8d3 { v: Arc::new(__nm_Tstrata_types_Result_ed72a8d3::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
return r_46;
}

pub fn k_strata_kernel_segments_erase_1b633f24(mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Wake>>| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> { k_strata_kernel_segments_erase_1b633f24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>>) };
}

fn k_strata_kernel_segments_erase_1b633f24_k263f0687__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k263f0687() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_k263f0687, k_strata_kernel_segments_erase_1b633f24_k263f0687__nm_init)) }

fn k_strata_kernel_segments_erase_1b633f24_k480b9931__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k480b9931() -> Arc<Vec<Tstrata_types_SegmentId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_k480b9931, k_strata_kernel_segments_erase_1b633f24_k480b9931__nm_init)) }

fn k_strata_kernel_segments_erase_1b633f24_k982b771a__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k982b771a() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_k982b771a, k_strata_kernel_segments_erase_1b633f24_k982b771a__nm_init)) }

fn k_strata_kernel_segments_erase_1b633f24_k9fc50e2f__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_k9fc50e2f() -> Arc<Vec<Tstrata_types_PrincipalId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_k9fc50e2f, k_strata_kernel_segments_erase_1b633f24_k9fc50e2f__nm_init)) }

fn k_strata_kernel_segments_erase_1b633f24_kb1ecb953__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_kb1ecb953() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_kb1ecb953, k_strata_kernel_segments_erase_1b633f24_kb1ecb953__nm_init)) }

fn k_strata_kernel_segments_erase_1b633f24_keca5d2fb__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_keca5d2fb() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_keca5d2fb, k_strata_kernel_segments_erase_1b633f24_keca5d2fb__nm_init)) }

fn k_strata_kernel_segments_erase_1b633f24_kefa5c144__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_erase_1b633f24_kefa5c144() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_erase_1b633f24_kefa5c144, k_strata_kernel_segments_erase_1b633f24_kefa5c144__nm_init)) }

pub fn k_strata_kernel_segments_erase_1b633f24_l_0(mut cp_65: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Wake>>) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>> {
return { let __c0 = cp_65; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> { k_strata_kernel_segments_erase_1b633f24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_1(mut cp_63: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_64: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>> {
return { let __c0 = a0; let __c1 = cp_63; let __c2 = cp_64; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> { k_strata_kernel_segments_erase_1b633f24_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_10(mut cp_11: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_11);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_15(mut cp_16: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange {
let mut t_17: Tstd_Option_083e88ae;
let mut t_18: Tstd_Option_083e88ae;
t_17 = Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C1(a0.clone())) };
t_18 = __nm_c3da3b07290ff0df4();
return Tstrata_kernel_segments_MembershipChange { f_0: a0.f_0, f_1: cp_16, f_2: t_17, f_3: t_18 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_2(mut cp_60: Tstrata_types_PrincipalId, mut cp_61: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_62: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744> {
return { let __c0 = cp_60; let __c1 = cp_61; let __c2 = cp_62; let __c3 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Occasion| -> Tstd_Tuple2_13c9c744 { k_strata_kernel_segments_erase_1b633f24_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744>) };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_25(mut cp_26: Tstrata_kernel_segments_Occasion, mut cp_27: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent {
let mut t_28: Tstrata_types_SegmentDirection;
let mut t_29: Tstrata_types_SegmentReason;
let mut t_30: Big;
let mut t_31: u64;
let mut t_32: u64;
t_28 = __nm_c5840282fcc5a4c2a();
t_29 = __nm_cefbc2a72cbe42ef0();
t_30 = Big::S(1i64);
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_blt(__nm_blit("18446744073709551615"), t_30.clone())))) != 0 {
__nm_fail("strata.kernel.segments.erase", &*{"u64 out of range"});
} else {
}
t_31 = ((__nm_btos(t_30)) as u64);
t_32 = (cp_26.f_1).wrapping_add(t_31);
return Tstrata_types_SegmentMembershipEvent { f_0: a0.f_0, f_1: cp_27, f_2: t_28, f_3: t_29, f_4: a0.f_2, f_5: cp_26.f_2, f_6: t_32 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_3(mut cp_6: Tstrata_types_PrincipalId, mut cp_8: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Wake>>, mut cp_33: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Occasion) -> Tstd_Tuple2_13c9c744 {
let mut t_7: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>;
let mut x_9: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_12: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>;
let mut x_14: Arc<Vec<Tstrata_kernel_segments_Wake>>;
let mut t_19: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>;
let mut t_20: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_21: u64;
let mut t_22: u64;
let mut x_24: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_34: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>;
let mut t_35: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
let mut t_36: u64;
let mut t_37: u64;
let mut x_39: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>;
let mut t_42: Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>;
let mut t_43: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_44: u64;
let mut t_45: u64;
let mut x_47: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_48: Tstd_Map_b7f1bec7;
let mut t_49: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_50: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_51: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_52: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_53: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_54: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_55: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_56: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_57: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_58: Tstd_Option_52fe3950;
let mut t_59: Tstrata_kernel_segments_SegmentWrite;
t_7 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
x_9 = k_std_array_filter_3cda37ee_u(t_7, cp_8);
t_12 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> u8 { k_strata_kernel_segments_erase_1b633f24_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> u8>) };
x_14 = k_std_array_filter_d2b0d7f3_u(t_12, cp_13);
t_19 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_kernel_segments_MembershipChange { k_strata_kernel_segments_erase_1b633f24_l_15(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_kernel_segments_MembershipChange>) };
t_20 = Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
t_21 = 0u64;
t_22 = (x_9.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
{ let __v = (&*(t_19.clone()))(x_9[__nm_ix(t_21)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_20, __v); }
t_21 = (t_21).wrapping_add(1u64);
}
x_24 = t_20;
t_34 = { let __c0 = a0; let __c1 = cp_33; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> Tstrata_types_SegmentMembershipEvent { k_strata_kernel_segments_erase_1b633f24_l_25(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> Tstrata_types_SegmentMembershipEvent>) };
t_35 = Arc::new(Vec::<Tstrata_types_SegmentMembershipEvent>::new());
t_36 = 0u64;
t_37 = (x_9.len() as u64);
'l_L_38: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
{ let __v = (&*(t_34.clone()))(x_9[__nm_ix(t_36)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_35, __v); }
t_36 = (t_36).wrapping_add(1u64);
}
x_39 = t_35;
t_42 = { let __c0 = cp_6.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Wake| -> Tstrata_kernel_segments_WakeChange { k_strata_kernel_segments_erase_1b633f24_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange>) };
t_43 = Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
t_44 = 0u64;
t_45 = (x_14.len() as u64);
'l_L_46: loop {
__nm_tick("strata.kernel.segments.erase");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
{ let __v = (&*(t_42.clone()))(x_14[__nm_ix(t_44)].clone()); __nm_push("strata.kernel.segments.erase", &mut t_43, __v); }
t_44 = (t_44).wrapping_add(1u64);
}
x_47 = t_43;
t_48 = k_std_map_empty_07528fba();
t_49 = k_strata_kernel_segments_erase_1b633f24_keca5d2fb();
t_50 = k_strata_kernel_segments_erase_1b633f24_kefa5c144();
t_51 = k_strata_kernel_segments_erase_1b633f24_k982b771a();
t_52 = k_strata_kernel_segments_erase_1b633f24_k480b9931();
t_53 = k_strata_kernel_segments_erase_1b633f24_k480b9931();
t_54 = k_strata_kernel_segments_erase_1b633f24_kb1ecb953();
t_55 = k_strata_kernel_segments_erase_1b633f24_k9fc50e2f();
t_56 = { let mut __t = t_55; let __v = cp_6; __nm_push("strata.kernel.segments.erase", &mut __t, __v); __t };
t_57 = k_strata_kernel_segments_erase_1b633f24_k263f0687();
t_58 = __nm_c32259c4b779414b1();
t_59 = Tstrata_kernel_segments_SegmentWrite { f_0: t_48, f_1: t_49, f_2: t_50, f_3: t_51, f_4: t_52, f_5: x_24, f_6: x_47, f_7: t_53, f_8: t_54, f_9: t_56, f_10: t_57, f_11: t_58 };
return Tstd_Tuple2_13c9c744 { f_0: t_59, f_1: x_39 };
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_4(mut cp_5: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_5);
}

pub fn k_strata_kernel_segments_erase_1b633f24_l_40(mut cp_41: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Wake) -> Tstrata_kernel_segments_WakeChange {
return Tstrata_kernel_segments_WakeChange { v: Arc::new(__nm_Tstrata_kernel_segments_WakeChange::C1(a0.f_0, cp_41)) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>> { k_strata_kernel_segments_evaluate_4531040b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>>>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_0(mut cp_18: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>> {
return { let __c0 = a0; let __c1 = cp_18; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>> { k_strata_kernel_segments_evaluate_4531040b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_1(mut cp_16: Tstrata_types_State, mut cp_17: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>> {
return { let __c0 = cp_16; let __c1 = cp_17; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80> { k_strata_kernel_segments_evaluate_4531040b_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_2(mut cp_13: Tstrata_types_State, mut cp_14: Tstrata_kernel_segments_Segment, mut cp_15: Tstrata_types_Record, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80> {
return { let __c0 = cp_13; let __c1 = cp_14; let __c2 = cp_15; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_472c5b80 { k_strata_kernel_segments_evaluate_4531040b_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80>) };
}

pub fn k_strata_kernel_segments_evaluate_4531040b_l_3(mut cp_4: Tstrata_types_State, mut cp_5: Tstrata_kernel_segments_Segment, mut cp_6: Tstrata_types_Record, mut cp_7: Tstrata_types_PrincipalId, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_472c5b80 {
let mut r_12: Tstrata_kernel_segments_Reads;
{ let __nm_s = cp_4.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_8: Tstd_Set_9f8c6afd;
let mut t_9: Tstd_Map_2a33b0c7;
let mut t_10: Big;
t_8 = k_std_set_empty_2e508217();
t_9 = k_std_map_empty_c321d8e6();
t_10 = Big::S(0i64);
r_12 = Tstrata_kernel_segments_Reads { f_0: t_8, f_1: 0u8, f_2: t_9, f_3: 0u8, f_4: 0u8, f_5: t_10 };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_11: Tstrata_types_TenantState;
v_11 = __f0.clone();
r_12 = k_strata_kernel_segments_reads_of_21f88d02_u(v_11.f_5, cp_5.clone());
}
_ => {
__nm_trap();
}
}
}
return k_strata_kernel_segments_evaluate_reading_e6d4b0a0_u(cp_5, cp_4, cp_6, cp_7, a0, r_12);
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>> { k_strata_kernel_segments_evaluate_all_905573ac_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>>>) };
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac_l_0(mut cp_34: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>> {
return { let __c0 = a0; let __c1 = cp_34; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf> { k_strata_kernel_segments_evaluate_all_905573ac_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>>) };
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac_l_1(mut cp_32: Tstrata_types_State, mut cp_33: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf> {
return { let __c0 = cp_32; let __c1 = cp_33; let __c2 = a0; (Arc::new(move |_a0: Tstd_Set_129b97bf| -> Tstd_Set_129b97bf { k_strata_kernel_segments_evaluate_all_905573ac_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_129b97bf) -> Tstd_Set_129b97bf>) };
}

pub fn k_strata_kernel_segments_evaluate_all_905573ac_l_2(mut cp_3: Tstrata_types_State, mut cp_5: Tstrata_kernel_segments_Segment, mut cp_21: Tstrata_types_Timestamp, mut a0: Tstd_Set_129b97bf) -> Tstd_Set_129b97bf {
let mut r_31: Tstd_Set_129b97bf;
{ let __nm_s = cp_3.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_31 = k_std_set_empty_f826041f();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_4: Tstrata_types_TenantState;
let mut x_6: Tstrata_kernel_segments_Reads;
let mut t_7: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_8: Tstd_Option_91f6afcc;
let mut r_30: Tstd_Set_129b97bf;
v_4 = __f0.clone();
x_6 = k_strata_kernel_segments_reads_of_21f88d02_u(v_4.f_5, cp_5.clone());
t_7 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_8 = k_std_map_get_c0f25c9a_u(t_7, v_4.f_7, cp_5.f_2.clone());
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_30 = k_std_set_empty_f826041f();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_9: Tstd_Map_b6bfd7da;
let mut t_10: Arc<Vec<Tstrata_types_Record>>;
let mut t_11: Tstd_Set_129b97bf;
let mut t_12: Tstd_Set_129b97bf;
let mut t_14: u64;
let mut t_15: u64;
v_9 = __f0;
t_10 = k_std_map_values_f3310c06(v_9);
t_11 = k_std_set_empty_f826041f();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.kernel.segments.evaluate_all");
let mut t_13: Tstrata_types_Record;
let mut t_17: Tstd_Option_1e1b3699;
let mut r_29: Tstd_Set_129b97bf;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
t_17 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_13.clone(), cp_5.f_9.clone());
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_29 = t_12;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_18: Tstrata_types_PrincipalId;
let mut t_19: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_20: u8;
let mut r_28: Tstd_Set_129b97bf;
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_20 = k_std_set_has_f7dc0dff_u(t_19, a0.clone(), v_18.clone());
if (t_20) != 0 {
r_28 = t_12;
} else {
let mut t_22: Tstrata_types_Result_472c5b80;
let mut r_27: Tstd_Set_129b97bf;
t_22 = k_strata_kernel_segments_evaluate_reading_e6d4b0a0_u(cp_5.clone(), cp_3.clone(), t_13, v_18.clone(), cp_21.clone(), x_6.clone());
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
let mut v_23: Tstrata_kernel_segments_Evaluation;
let mut r_25: Tstd_Set_129b97bf;
v_23 = __f0;
if (v_23.f_0) != 0 {
let mut t_24: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_24 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
r_25 = k_std_set_insert_76d61f50_u(t_24, t_12, v_18);
} else {
r_25 = t_12;
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
r_27 = t_12;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
r_29 = r_28;
}
_ => {
__nm_trap();
}
}
}
t_12 = r_29;
t_14 = (t_14).wrapping_add(1u64);
}
r_30 = t_12;
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_kernel_segments_from_decl_aa20516d(mut a0: Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> { k_strata_kernel_segments_from_decl_aa20516d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_0(mut cp_27: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>> {
return { let __c0 = cp_27; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentDecl| -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> { k_strata_kernel_segments_from_decl_aa20516d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_1(mut cp_25: Tstrata_types_TenantId, mut cp_26: Tstrata_types_SegmentKey, mut a0: Tstrata_types_SegmentDecl) -> Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>> {
return { let __c0 = a0; let __c1 = cp_25; let __c2 = cp_26; (Arc::new(move |_a0: Tstd_Option_e67dac91| -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> { k_strata_kernel_segments_from_decl_aa20516d_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_2(mut cp_22: Tstrata_types_SegmentDecl, mut cp_23: Tstrata_types_TenantId, mut cp_24: Tstrata_types_SegmentKey, mut a0: Tstd_Option_e67dac91) -> Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2> {
return { let __c0 = cp_22; let __c1 = a0; let __c2 = cp_23; let __c3 = cp_24; (Arc::new(move |_a0: u8| -> Tstrata_types_Result_c4b92de2 { k_strata_kernel_segments_from_decl_aa20516d_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u8) -> Tstrata_types_Result_c4b92de2>) };
}

pub fn k_strata_kernel_segments_from_decl_aa20516d_l_3(mut cp_4: Tstrata_types_SegmentDecl, mut cp_8: Tstd_Option_e67dac91, mut cp_13: Tstrata_types_TenantId, mut cp_14: Tstrata_types_SegmentKey, mut a0: u8) -> Tstrata_types_Result_c4b92de2 {
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
let mut r_21: Tstrata_types_Result_c4b92de2;
t_5 = cp_4.f_2.f_0;
t_6 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(t_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_7: Tstrata_types_Expr;
let mut r_10: Tstrata_types_Result_b389dc1d;
let mut x_11: Tstrata_types_Result_b389dc1d;
let mut r_19: Tstrata_types_Result_c4b92de2;
v_7 = __f0;
{ let __nm_s = cp_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_10 = k_strata_kernel_model_FieldId_new_e8fb91f0(__nm_tc53076276e0c0460());
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_9: Tstrata_types_FieldId;
v_9 = __f0;
r_10 = Tstrata_types_Result_b389dc1d { v: Arc::new(__nm_Tstrata_types_Result_b389dc1d::C0(v_9)) };
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b389dc1d::C0(__f0) => {
let mut v_12: Tstrata_types_FieldId;
let mut t_15: Tstrata_types_SegmentId;
let mut t_16: Tstrata_kernel_segments_Definition;
v_12 = __f0;
t_15 = k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_13, cp_14);
t_16 = Tstrata_kernel_segments_Definition { f_0: t_15, f_1: cp_4.f_0, f_2: cp_4.f_1, f_3: v_7, f_4: cp_4.f_3, f_5: v_12, f_6: a0 };
r_19 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C0(t_16)) };
}
__nm_Tstrata_types_Result_b389dc1d::C1(__f0) => {
let mut v_17: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_18: Arc<String>;
v_17 = __f0;
t_18 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_17);
r_19 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_20: Arc<String>;
v_20 = __f0;
r_21 = Tstrata_types_Result_c4b92de2 { v: Arc::new(__nm_Tstrata_types_Result_c4b92de2::C1(v_20)) };
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<String>) -> u8> { k_strata_kernel_segments_holds_capability_2de2fb15_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_0(mut cp_6: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<String>) -> u8> {
return { let __c0 = cp_6; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_segments_holds_capability_2de2fb15_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
}

pub fn k_strata_kernel_segments_holds_capability_2de2fb15_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Arc<String>) -> u8 {
let mut t_4: Tstrata_types_Grant;
let mut t_5: Tstd_Set_1aa56dfa;
t_4 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(a0)) };
t_5 = k_std_set_singleton_448112f6(t_4);
return k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, cp_3, t_5);
}

pub fn k_strata_kernel_segments_locate_b6f1ef24(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_rules_Lookup| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> { k_strata_kernel_segments_locate_b6f1ef24_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>>) };
}

fn k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2__nm_init() -> Tstrata_types_Result_0fb4ac60 {
let mut t_0: Tstd_Option_f8e46209;
t_0 = __nm_c2ad431bdd3230290();
return Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(t_0)) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2() -> Tstrata_types_Result_0fb4ac60 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2, k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2__nm_init)) }

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_0(mut cp_38: Tstrata_kernel_segments_Segment, mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60> {
return { let __c0 = cp_38; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_Result_0fb4ac60 { k_strata_kernel_segments_locate_b6f1ef24_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60>) };
}

pub fn k_strata_kernel_segments_locate_b6f1ef24_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_4: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_Result_0fb4ac60 {
let mut r_37: Tstrata_types_Result_0fb4ac60;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
let mut v_3: Tstrata_types_RecordId;
let mut t_5: Tstrata_types_Result_0fb4ac60;
let mut r_15: Tstrata_types_Result_0fb4ac60;
v_3 = __f0;
t_5 = k_strata_kernel_rules_Lookup_record_8d5eac75_u(cp_4, cp_2.f_2, v_3);
{ let __nm_s = t_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_6: Tstd_Option_f8e46209;
let mut r_13: Tstd_Option_f8e46209;
v_6 = __f0;
{ let __nm_s = v_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_13 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_7: Tstrata_types_Record;
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>;
let mut t_9: Tstd_Option_1e1b3699;
let mut t_10: Tstd_Option_1e1b3699;
let mut t_11: u8;
let mut r_12: Tstd_Option_f8e46209;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_9 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_7.clone(), cp_2.f_9);
t_10 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a0.f_1)) };
t_11 = k_std_Option_eq_07407058_u(t_8, t_9, t_10);
if (t_11) != 0 {
r_12 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_7)) };
} else {
r_12 = __nm_c2ad431bdd3230290();
}
r_13 = r_12;
}
_ => {
__nm_trap();
}
}
}
r_15 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_13)) };
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_14: Tstrata_types_DomainError;
v_14 = __f0;
r_15 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_15;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_Value;
let mut t_18: Tstrata_types_Result_ead41353;
let mut r_36: Tstrata_types_Result_0fb4ac60;
t_16 = a0.f_1.f_0.clone();
t_17 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_16)) };
t_18 = k_strata_kernel_rules_Lookup_by_field_d16e860c_u(cp_4, cp_2.f_2, cp_2.f_9.clone(), t_17);
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ead41353::C0(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Record>>;
let mut t_20: Tstd_Option_f8e46209;
let mut t_21: Tstd_Option_f8e46209;
let mut t_23: u64;
let mut t_24: u64;
let mut r_34: Tstd_Option_f8e46209;
v_19 = __f0;
t_20 = __nm_c2ad431bdd3230290();
t_21 = t_20;
t_23 = 0u64;
t_24 = (v_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.kernel.segments.locate");
let mut t_22: Tstrata_types_Record;
let mut r_27: Tstd_Option_f8e46209;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = v_19[__nm_ix(t_23)].clone();
{ let __nm_s = t_21.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_27 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_22)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
r_27 = t_21;
}
_ => {
__nm_trap();
}
}
}
t_21 = r_27;
t_23 = (t_23).wrapping_add(1u64);
}
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_34 = __nm_c2ad431bdd3230290();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_28: Tstrata_types_Record;
let mut t_29: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>;
let mut t_30: Tstd_Option_1e1b3699;
let mut t_31: Tstd_Option_1e1b3699;
let mut t_32: u8;
let mut r_33: Tstd_Option_f8e46209;
v_28 = __f0;
t_29 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8> { k_strata_types_PrincipalId_eq_f32e258b(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> u8>>) };
t_30 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_28.clone(), cp_2.f_9);
t_31 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(a0.f_1)) };
t_32 = k_std_Option_eq_07407058_u(t_29, t_30, t_31);
if (t_32) != 0 {
r_33 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(v_28)) };
} else {
r_33 = __nm_c2ad431bdd3230290();
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
r_36 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C0(r_34)) };
}
__nm_Tstrata_types_Result_ead41353::C1(__f0) => {
let mut v_35: Tstrata_types_DomainError;
v_35 = __f0;
r_36 = Tstrata_types_Result_0fb4ac60 { v: Arc::new(__nm_Tstrata_types_Result_0fb4ac60::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_36;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_37 = k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2();
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> { k_strata_kernel_segments_may_read_members_0d65a689_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>>) };
}

fn k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b, k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b__nm_init)) }

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_0(mut cp_49: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb> {
return { let __c0 = cp_49; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_types_Result_c7820ccb { k_strata_kernel_segments_may_read_members_0d65a689_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb>) };
}

pub fn k_strata_kernel_segments_may_read_members_0d65a689_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_types_Result_c7820ccb {
let mut t_4: Arc<String>;
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut x_6: Tstd_Tuple2_4e3a805f;
let mut r_48: Tstrata_types_Result_c7820ccb;
t_4 = k_strata_kernel_segments_SEGMENTS_READ_2dac7d45(0u8);
t_5 = k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b();
x_6 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_2.clone(), cp_3.clone(), t_4, t_5);
{ let __nm_s = x_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_8: u8;
let mut r_46: Tstrata_types_Result_c7820ccb;
t_8 = k_strata_kernel_segments_suspended_c659b527_u(cp_2.clone(), a0.clone());
if (t_8) != 0 {
let mut t_9: Tstrata_types_ErrorKind;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_types_DomainError;
let mut t_13: Tstrata_types_Check;
let mut t_14: Arc<Vec<Tstrata_types_Check>>;
let mut t_15: Tstrata_types_DomainError;
t_9 = __nm_c947d714529e2378c();
t_10 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{a0.f_1});
t_11 = __nm_cat(t_10, &*{" is suspended: its definer may no longer read what it names (D-5028)"});
t_12 = k_strata_kernel_intent_DomainError_new_996df661_u(t_9, t_11);
t_13 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_ta18ea8011c6605d2(), __nm_tfc5f0700e635ef07());
t_14 = { let mut __t = x_6.f_1; let __v = t_13; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_15 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_12, t_14);
r_46 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_15)) };
} else {
let mut x_16: Tstrata_kernel_segments_Reads;
let mut t_17: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_18: Tstd_Option_e247e6e2;
let mut t_19: Tstd_Option_e247e6e2;
let mut t_21: u64;
let mut t_22: u64;
let mut r_45: Tstrata_types_Result_c7820ccb;
x_16 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_2.f_5.clone(), a0.clone());
t_17 = k_std_map_values_3b09f76e(x_16.f_2);
t_18 = __nm_c6a9e8e51cbb18f01();
t_19 = t_18;
t_21 = 0u64;
t_22 = (t_17.len() as u64);
'l_L_23: loop {
__nm_tick("strata.kernel.segments.may_read_members");
let mut t_20: Tstd_Tuple2_b29f2922;
let mut r_30: Tstd_Option_e247e6e2;
if ((((t_21) >= (t_22)) as u8)) != 0 {
break 'l_L_23;
} else {
}
t_20 = t_17[__nm_ix(t_21)].clone();
{ let __nm_s = t_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_24: Tstrata_types_Action;
let mut t_25: Tstrata_types_Resource;
let mut t_26: u8;
let mut t_27: u8;
let mut r_28: Tstd_Option_e247e6e2;
t_24 = __nm_cd8553772cad69445();
t_25 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(t_20.f_0.clone())) };
t_26 = k_strata_kernel_rules_holds_power_ba340abd_u(cp_2.clone(), cp_3.clone(), t_24, t_25);
t_27 = ((t_26) ^ (1u8));
if (t_27) != 0 {
r_28 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(t_20.f_0)) };
} else {
r_28 = __nm_c6a9e8e51cbb18f01();
}
r_30 = r_28;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
r_30 = t_19;
}
_ => {
__nm_trap();
}
}
}
t_19 = r_30;
t_21 = (t_21).wrapping_add(1u64);
}
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
let mut t_31: Tstrata_types_Check;
let mut t_32: Arc<Vec<Tstrata_types_Check>>;
t_31 = k_strata_kernel_intent_Check_pass_7f0fbc71_u(__nm_t4c45aeaa2a7b870d(), __nm_t0f2f470e5d0feca7());
t_32 = { let mut __t = x_6.f_1; let __v = t_31; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
r_45 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C0(t_32)) };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_33: Tstrata_types_ObjectTypeId;
let mut x_34: Arc<String>;
let mut t_35: Tstrata_types_ErrorKind;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Tstrata_types_DomainError;
let mut t_41: Arc<String>;
let mut t_42: Tstrata_types_Check;
let mut t_43: Arc<Vec<Tstrata_types_Check>>;
let mut t_44: Tstrata_types_DomainError;
v_33 = __f0;
x_34 = v_33.f_0;
t_35 = __nm_c947d714529e2378c();
t_36 = __nm_cat(__nm_t108b92c986470008(), &*{a0.f_1});
t_37 = __nm_cat(t_36, &*{" show what its predicate reads of "});
t_38 = __nm_cat(t_37, &*{x_34.clone()});
t_39 = __nm_cat(t_38, &*{", which the reader may not read in full"});
t_40 = k_strata_kernel_intent_DomainError_new_996df661_u(t_35, t_39);
t_41 = __nm_cat(__nm_t0bf40e7f8f914d04(), &*{x_34});
t_42 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_td54699e62030e0da(), t_41);
t_43 = { let mut __t = x_6.f_1; let __v = t_42; __nm_push("strata.kernel.segments.may_read_members", &mut __t, __v); __t };
t_44 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_40, t_43);
r_45 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(t_44)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_45;
}
r_48 = r_46;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_47: Tstrata_types_DomainError;
v_47 = __f0;
r_48 = Tstrata_types_Result_c7820ccb { v: Arc::new(__nm_Tstrata_types_Result_c7820ccb::C1(v_47)) };
}
_ => {
__nm_trap();
}
}
}
return r_48;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae(mut a0: Tstrata_kernel_rules_Lookup) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> { k_strata_kernel_segments_member_visible_1e130fae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>>) };
}

fn k_strata_kernel_segments_member_visible_1e130fae_k00133346__nm_init() -> Tstrata_types_Result_c4a3b3f7 {
return Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(0u8)) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_k00133346() -> Tstrata_types_Result_c4a3b3f7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_member_visible_1e130fae_k00133346, k_strata_kernel_segments_member_visible_1e130fae_k00133346__nm_init)) }

fn k_strata_kernel_segments_member_visible_1e130fae_kf5598abd__nm_init() -> Arc<Vec<Tstrata_types_FieldId>> {
return Arc::new(Vec::<Tstrata_types_FieldId>::new());
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_kf5598abd() -> Arc<Vec<Tstrata_types_FieldId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_member_visible_1e130fae_kf5598abd, k_strata_kernel_segments_member_visible_1e130fae_kf5598abd__nm_init)) }

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_0(mut cp_40: Tstrata_kernel_rules_Lookup, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>> {
return { let __c0 = cp_40; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> { k_strata_kernel_segments_member_visible_1e130fae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_1(mut cp_38: Tstrata_kernel_rules_Lookup, mut cp_39: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>> {
return { let __c0 = cp_38; let __c1 = cp_39; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> { k_strata_kernel_segments_member_visible_1e130fae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_16(mut cp_17: Tstrata_types_TenantSchema, mut cp_19: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_20: Tstd_Option_c840c1c2;
let mut r_28: u8;
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_20 = k_std_map_get_72d7be2b_u(t_18, cp_17.f_1, cp_19);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_28 = 0u8;
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_21: Tstrata_types_ObjectTypeDef;
let mut t_22: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Option_0e9265c3;
let mut r_27: u8;
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_23 = k_std_map_get_57f6cd71_u(t_22, v_21.f_2, a0);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_27 = 0u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_24: Tstrata_types_FieldDef;
let mut r_26: u8;
v_24 = __f0;
{ let __nm_s = v_24.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_26 = 0u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
r_26 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
__nm_trap();
}
}
}
r_28 = r_27;
}
_ => {
__nm_trap();
}
}
}
return r_28;
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_2(mut cp_35: Tstrata_kernel_rules_Lookup, mut cp_36: Tstrata_types_Principal, mut cp_37: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7> {
return { let __c0 = cp_35; let __c1 = cp_36; let __c2 = a0; let __c3 = cp_37; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c4a3b3f7 { k_strata_kernel_segments_member_visible_1e130fae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7>) };
}

pub fn k_strata_kernel_segments_member_visible_1e130fae_l_3(mut cp_4: Tstrata_kernel_rules_Lookup, mut cp_5: Tstrata_types_Principal, mut cp_6: Tstrata_types_Record, mut cp_9: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c4a3b3f7 {
let mut t_7: Tstrata_types_Result_c4a3b3f7;
let mut r_34: Tstrata_types_Result_c4a3b3f7;
t_7 = k_strata_kernel_read_visible_in_a16c2a52_u(cp_4.clone(), cp_5, cp_6, a0);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_8: u8;
let mut r_32: Tstrata_types_Result_c4a3b3f7;
v_8 = __f0;
if (v_8) != 0 {
let mut t_10: Tstrata_types_TenantSchema;
let mut x_11: Tstrata_kernel_segments_Reads;
let mut t_12: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_13: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_14: Arc<Vec<Tstrata_types_FieldId>>;
let mut x_15: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_30: u8;
let mut t_31: u8;
t_10 = cp_4.f_0.f_5.clone();
x_11 = k_strata_kernel_segments_reads_of_21f88d02_u(t_10, cp_9.clone());
t_12 = k_std_set_elements_78e553b6(x_11.f_0);
t_13 = k_strata_kernel_segments_member_visible_1e130fae_kf5598abd();
t_14 = { let mut __t = t_13; let __v = cp_9.f_9; __nm_push("strata.kernel.segments.member_visible", &mut __t, __v); __t };
x_15 = k_std_array_concat_02eb6597_u(t_12, t_14);
t_29 = { let __c0 = cp_4.f_0.f_5; let __c1 = cp_9.f_2; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_member_visible_1e130fae_l_16(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_30 = k_std_array_any_5fb98682_u(t_29, x_15);
t_31 = ((t_30) ^ (1u8));
r_32 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C0(t_31)) };
} else {
r_32 = k_strata_kernel_segments_member_visible_1e130fae_k00133346();
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_33: Tstrata_types_DomainError;
v_33 = __f0;
r_34 = Tstrata_types_Result_c4a3b3f7 { v: Arc::new(__nm_Tstrata_types_Result_c4a3b3f7::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

pub fn k_strata_kernel_segments_members_page_2520b934(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> { k_strata_kernel_segments_members_page_2520b934_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>>) };
}

fn k_strata_kernel_segments_members_page_2520b934_k10d23ef7__nm_init() -> Tstrata_types_Result_26c40adc {
let mut t_0: Arc<Vec<Tstrata_types_SegmentMember>>;
t_0 = Arc::new(Vec::<Tstrata_types_SegmentMember>::new());
return Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_0)) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_k10d23ef7() -> Tstrata_types_Result_26c40adc { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_members_page_2520b934_k10d23ef7, k_strata_kernel_segments_members_page_2520b934_k10d23ef7__nm_init)) }

pub fn k_strata_kernel_segments_members_page_2520b934_l_0(mut cp_71: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>> {
return { let __c0 = cp_71; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> { k_strata_kernel_segments_members_page_2520b934_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_1(mut cp_69: Tstrata_types_State, mut cp_70: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>> {
return { let __c0 = cp_69; let __c1 = a0; let __c2 = cp_70; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> { k_strata_kernel_segments_members_page_2520b934_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_2(mut cp_66: Tstrata_types_State, mut cp_67: Tstrata_kernel_segments_Segment, mut cp_68: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>> {
return { let __c0 = cp_66; let __c1 = cp_67; let __c2 = cp_68; let __c3 = a0; (Arc::new(move |_a0: Big| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> { k_strata_kernel_segments_members_page_2520b934_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_3(mut cp_62: Tstrata_types_State, mut cp_63: Tstrata_kernel_segments_Segment, mut cp_64: Tstrata_types_Principal, mut cp_65: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Big) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206> {
return { let __c0 = cp_62; let __c1 = cp_63; let __c2 = cp_64; let __c3 = a0; let __c4 = cp_65; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_693af206 { k_strata_kernel_segments_members_page_2520b934_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206>) };
}

pub fn k_strata_kernel_segments_members_page_2520b934_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_kernel_segments_Segment, mut cp_10: Tstrata_types_Principal, mut cp_13: Big, mut cp_17: Arc<Vec<Tstrata_kernel_segments_Membership>>, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_693af206 {
let mut r_61: Tstrata_types_Result_693af206;
{ let __nm_s = cp_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_7: Tstrata_types_ErrorKind;
let mut t_8: Tstrata_types_DomainError;
t_7 = __nm_cf0c71234f1891674();
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, __nm_t76cd6a221d564827());
r_61 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_9: Tstrata_types_TenantState;
let mut t_11: Tstrata_types_Result_c7820ccb;
let mut r_60: Tstrata_types_Result_693af206;
v_9 = __f0;
t_11 = k_strata_kernel_segments_may_read_members_0d65a689_u(v_9.clone(), cp_10.clone(), cp_6.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c7820ccb::C0(__f0) => {
let mut t_14: Big;
let mut x_15: Big;
let mut x_16: Tstrata_kernel_rules_Lookup;
let mut t_18: Big;
let mut x_19: Big;
let mut t_20: Big;
let mut t_21: Big;
let mut x_22: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_23: Tstrata_types_Result_26c40adc;
let mut t_24: Tstrata_types_Result_26c40adc;
let mut t_26: u64;
let mut t_27: u64;
let mut x_47: Tstrata_types_Result_26c40adc;
let mut r_58: Tstrata_types_Result_693af206;
t_14 = Big::S(1i64);
x_15 = k_std_int_max_e3d80f03_u(cp_13, t_14);
x_16 = Tstrata_kernel_rules_Lookup { f_0: v_9, f_1: cp_5.f_2 };
t_18 = __nm_bofu((((cp_17.len() as u64)) as u128));
x_19 = k_std_int_min_dc475d91_u(x_15.clone(), t_18);
t_20 = Big::S(0i64);
t_21 = __nm_bofu((((cp_17.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(x_19.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), t_20.clone()), x_19.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*{"array: out of bounds"});
} else {
}
x_22 = __nm_arr_slice("strata.kernel.segments.members_page", cp_17.clone(), ((__nm_btos(t_20)) as u64), ((__nm_btos(x_19)) as u64));
t_23 = k_strata_kernel_segments_members_page_2520b934_k10d23ef7();
t_24 = t_23;
t_26 = 0u64;
t_27 = (x_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.kernel.segments.members_page");
let mut t_25: Tstrata_kernel_segments_Membership;
let mut r_46: Tstrata_types_Result_26c40adc;
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = x_22[__nm_ix(t_26)].clone();
{ let __nm_s = t_24.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
let mut v_29: Arc<Vec<Tstrata_types_SegmentMember>>;
let mut t_30: Tstrata_kernel_segments_Locate;
let mut x_31: Tstrata_kernel_segments_Target;
let mut t_32: Tstrata_types_Result_0fb4ac60;
let mut r_44: Tstrata_types_Result_26c40adc;
v_29 = __f0.clone();
t_30 = __nm_cc98479472dc3784f();
x_31 = Tstrata_kernel_segments_Target { f_0: cp_6.f_0.clone(), f_1: t_25.f_1.clone(), f_2: t_30 };
t_32 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_6.clone(), x_16.clone(), x_31);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_33: Tstd_Option_f8e46209;
let mut r_42: Tstrata_types_Result_26c40adc;
v_33 = __f0;
{ let __nm_s = v_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_42 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_29)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_34: Tstrata_types_Record;
let mut t_35: Tstrata_types_Result_c4a3b3f7;
let mut r_41: Tstrata_types_Result_26c40adc;
v_34 = __f0;
t_35 = k_strata_kernel_segments_member_visible_1e130fae_u(x_16.clone(), cp_10.clone(), cp_6.clone(), v_34, a0.clone());
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_36: u8;
let mut r_39: Tstrata_types_Result_26c40adc;
v_36 = __f0;
if (v_36) != 0 {
let mut t_37: Tstrata_types_SegmentMember;
let mut t_38: Arc<Vec<Tstrata_types_SegmentMember>>;
t_37 = Tstrata_types_SegmentMember { f_0: t_25.f_1, f_1: t_25.f_3, f_2: t_25.f_2 };
t_38 = { let mut __t = v_29; let __v = t_37; __nm_push("strata.kernel.segments.members_page", &mut __t, __v); __t };
r_39 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(t_38)) };
} else {
r_39 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C0(v_29)) };
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_40: Tstrata_types_DomainError;
v_40 = __f0;
r_41 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_40)) };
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
r_44 = r_42;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_43: Tstrata_types_DomainError;
v_43 = __f0;
r_44 = Tstrata_types_Result_26c40adc { v: Arc::new(__nm_Tstrata_types_Result_26c40adc::C1(v_43)) };
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
r_46 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_46;
t_26 = (t_26).wrapping_add(1u64);
}
x_47 = t_24;
{ let __nm_s = x_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_26c40adc::C0(__f0) => {
let mut v_48: Arc<Vec<Tstrata_types_SegmentMember>>;
let mut t_49: Big;
let mut t_50: u8;
let mut r_55: Tstd_Option_1e1b3699;
let mut t_56: Tstd_Tuple2_99b49fcc;
v_48 = __f0;
t_49 = __nm_bofu((((cp_17.len() as u64)) as u128));
t_50 = __nm_blt(x_15.clone(), t_49);
if (t_50) != 0 {
let mut t_51: Big;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: Tstrata_kernel_segments_Membership;
t_51 = Big::S(1i64);
t_52 = __nm_bsub(x_15, t_51);
t_53 = __nm_bofu((((cp_17.len() as u64)) as u128));
if (((__nm_blt(t_52.clone(), Big::S(0i64))) | (__nm_ble(t_53, t_52.clone())))) != 0 {
__nm_fail("strata.kernel.segments.members_page", &*{"array: out of bounds"});
} else {
}
t_54 = {cp_17}[__nm_ix(((__nm_btos(t_52)) as u64))].clone();
r_55 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_54.f_1)) };
} else {
r_55 = __nm_c641457c101064e06();
}
t_56 = Tstd_Tuple2_99b49fcc { f_0: v_48, f_1: r_55 };
r_58 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C0(t_56)) };
}
__nm_Tstrata_types_Result_26c40adc::C1(__f0) => {
let mut v_57: Tstrata_types_DomainError;
v_57 = __f0;
r_58 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_57)) };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_58;
}
__nm_Tstrata_types_Result_c7820ccb::C1(__f0) => {
let mut v_59: Tstrata_types_DomainError;
v_59 = __f0;
r_60 = Tstrata_types_Result_693af206 { v: Arc::new(__nm_Tstrata_types_Result_693af206::C1(v_59)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
return r_61;
}

pub fn k_strata_kernel_segments_my_segments_b2816875(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> { k_strata_kernel_segments_my_segments_b2816875_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>>) };
}

fn k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd__nm_init() -> Arc<Vec<Tstrata_types_SegmentSummary>> {
return Arc::new(Vec::<Tstrata_types_SegmentSummary>::new());
}

pub fn k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd() -> Arc<Vec<Tstrata_types_SegmentSummary>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd, k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd__nm_init)) }

pub fn k_strata_kernel_segments_my_segments_b2816875_l_0(mut cp_37: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1> {
return { let __c0 = a0; let __c1 = cp_37; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Membership>>| -> Tstrata_types_Result_62aa3ec1 { k_strata_kernel_segments_my_segments_b2816875_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1>) };
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_1(mut cp_2: Tstrata_types_Principal, mut cp_26: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Membership>>) -> Tstrata_types_Result_62aa3ec1 {
let mut r_36: Tstrata_types_Result_62aa3ec1;
{ let __nm_s = cp_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_11: Tstrata_types_PrincipalId;
let mut t_14: Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>;
let mut t_15: Arc<Vec<Tstrata_kernel_segments_Membership>>;
let mut t_16: Arc<Vec<Tstrata_types_SegmentSummary>>;
let mut t_17: Arc<Vec<Tstrata_types_SegmentSummary>>;
let mut t_19: u64;
let mut t_20: u64;
v_11 = __f0;
t_14 = { let __c0 = v_11; (Arc::new(move |_a0: Tstrata_kernel_segments_Membership| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_12(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Membership) -> u8>) };
t_15 = k_std_array_filter_3cda37ee_u(t_14, a0);
t_16 = k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd();
t_17 = t_16;
t_19 = 0u64;
t_20 = (t_15.len() as u64);
'l_L_21: loop {
__nm_tick("strata.kernel.segments.my_segments");
let mut t_18: Tstrata_kernel_segments_Membership;
let mut t_25: Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>;
let mut x_27: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: u8;
let mut r_35: Arc<Vec<Tstrata_types_SegmentSummary>>;
if ((((t_19) >= (t_20)) as u8)) != 0 {
break 'l_L_21;
} else {
}
t_18 = t_15[__nm_ix(t_19)].clone();
t_25 = { let __c0 = t_18.f_0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_my_segments_b2816875_l_22(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
x_27 = k_std_array_filter_2844d08f_u(t_25, cp_26.clone());
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((x_27.len() as u64)) as u128));
t_30 = __nm_blt(t_28, t_29);
if (t_30) != 0 {
let mut t_31: Big;
let mut t_32: Big;
let mut x_33: Tstrata_kernel_segments_Segment;
let mut t_34: Tstrata_types_SegmentSummary;
t_31 = Big::S(0i64);
t_32 = __nm_bofu((((x_27.len() as u64)) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (__nm_ble(t_32, t_31.clone())))) != 0 {
__nm_fail("strata.kernel.segments.my_segments", &*{"array: out of bounds"});
} else {
}
x_33 = {x_27}[__nm_ix(((__nm_btos(t_31)) as u64))].clone();
t_34 = Tstrata_types_SegmentSummary { f_0: x_33.f_0, f_1: x_33.f_1, f_2: t_18.f_3 };
r_35 = { let mut __t = t_17; let __v = t_34; __nm_push("strata.kernel.segments.my_segments", &mut __t, __v); __t };
} else {
r_35 = t_17;
}
t_17 = r_35;
t_19 = (t_19).wrapping_add(1u64);
}
r_36 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C0(t_17)) };
}
_ => {
let mut t_3: Tstrata_types_ErrorKind;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_DomainError;
t_3 = __nm_c947d714529e2378c();
t_4 = k_strata_kernel_segments_SEGMENTS_READ_OWN_29b57a85(0u8);
t_5 = __nm_cat(t_4, &*{" is held by signed-in persons"});
t_6 = k_strata_kernel_intent_DomainError_new_996df661_u(t_3, t_5);
r_36 = Tstrata_types_Result_62aa3ec1 { v: Arc::new(__nm_Tstrata_types_Result_62aa3ec1::C1(t_6)) };
}
}
}
return r_36;
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_12(mut cp_13: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Membership) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_13);
}

pub fn k_strata_kernel_segments_my_segments_b2816875_l_22(mut cp_23: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut t_24: u8;
t_24 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_23);
return ((t_24) & (a0.f_10));
}

pub fn k_strata_kernel_segments_needs_for_3c15394f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_needs_for_3c15394f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

fn k_strata_kernel_segments_needs_for_3c15394f_kb16e7134__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_kb16e7134() -> Arc<Vec<Tstrata_types_StateNeed>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_needs_for_3c15394f_kb16e7134, k_strata_kernel_segments_needs_for_3c15394f_kb16e7134__nm_init)) }

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_0(mut cp_95: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; let __c1 = cp_95; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Target>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_needs_for_3c15394f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1(mut cp_2: Tstrata_types_State, mut cp_11: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_94: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = cp_2.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_94 = k_strata_kernel_segments_needs_for_3c15394f_kb16e7134();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_3: Tstrata_types_TenantState;
v_3 = __f0.clone();
r_94 = k_strata_kernel_segments_needs_for_3c15394f_l_1_o0(v_3, cp_2, a0, cp_11);
}
_ => {
__nm_trap();
}
}
}
return r_94;
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1_o0(mut v_3: Tstrata_types_TenantState, mut cp_2: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_kernel_segments_Target>>, mut cp_11: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut x_4: Tstrata_kernel_rules_Lookup;
let mut t_5: Tstd_Set_434a496e;
let mut t_6: Tstd_Set_434a496e;
let mut t_8: u64;
let mut t_9: u64;
let mut r_94: Arc<Vec<Tstrata_types_StateNeed>>;
x_4 = Tstrata_kernel_rules_Lookup { f_0: v_3.clone(), f_1: cp_2.f_2.clone() };
t_5 = k_std_set_empty_e303dcfe();
t_6 = t_5;
t_8 = 0u64;
t_9 = (a0.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.segments.needs_for");
let mut t_7: Tstrata_kernel_segments_Target;
let mut t_12: Tstd_Option_156801cc;
let mut t_13: Tstd_Option_156801cc;
let mut t_15: u64;
let mut t_16: u64;
let mut r_93: Tstd_Set_434a496e;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = a0[__nm_ix(t_8)].clone();
t_12 = __nm_c0b418dca518a5a36();
t_13 = t_12;
t_15 = 0u64;
t_16 = (cp_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.needs_for");
let mut t_14: Tstrata_kernel_segments_Segment;
let mut r_21: Tstd_Option_156801cc;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = cp_11[__nm_ix(t_15)].clone();
{ let __nm_s = t_13.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_18: u8;
let mut r_19: Tstd_Option_156801cc;
t_18 = k_strata_types_SegmentId_eq_70eafeff_u(t_14.f_0.clone(), t_7.f_0.clone());
if (t_18) != 0 {
r_19 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_14)) };
} else {
r_19 = __nm_c0b418dca518a5a36();
}
r_21 = r_19;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
r_21 = t_13;
}
_ => {
__nm_trap();
}
}
}
t_13 = r_21;
t_15 = (t_15).wrapping_add(1u64);
}
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
r_93 = t_6;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_22: Tstrata_kernel_segments_Segment;
v_22 = __f0;
r_93 = k_strata_kernel_segments_needs_for_3c15394f_l_1_o1(t_7, v_22, cp_2.clone(), x_4.clone(), t_6, v_3.clone());
}
_ => {
__nm_trap();
}
}
}
t_6 = r_93;
t_8 = (t_8).wrapping_add(1u64);
}
r_94 = k_std_set_elements_51b64cf8(t_6);
return r_94;
}

pub fn k_strata_kernel_segments_needs_for_3c15394f_l_1_o1(mut t_7: Tstrata_kernel_segments_Target, mut v_22: Tstrata_kernel_segments_Segment, mut cp_2: Tstrata_types_State, mut x_4: Tstrata_kernel_rules_Lookup, mut t_6: Tstd_Set_434a496e, mut v_3: Tstrata_types_TenantState) -> Tstd_Set_434a496e {
let mut r_92: Tstd_Set_434a496e;
let mut r_93: Tstd_Set_434a496e;
{ let __nm_s = t_7.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_kernel_segments_Locate::C0(__f0) => {
let mut v_23: Tstrata_types_RecordId;
let mut x_24: Tstrata_types_StateNeed;
let mut t_25: u8;
let mut r_56: Tstd_Set_434a496e;
v_23 = __f0.clone();
x_24 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_22.f_2.clone(), v_23)) };
t_25 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), x_24.clone());
if (t_25) != 0 {
let mut t_26: Tstrata_types_Result_0fb4ac60;
let mut r_54: Tstd_Set_434a496e;
t_26 = k_strata_kernel_segments_locate_b6f1ef24_u(v_22.clone(), x_4, t_7);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_27: Tstd_Option_f8e46209;
let mut r_52: Tstd_Set_434a496e;
v_27 = __f0;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_52 = t_6;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_28: Tstrata_types_Record;
let mut x_29: Tstrata_kernel_segments_Reads;
let mut t_30: Arc<Vec<Tstd_Tuple2_0a51185a>>;
let mut t_31: Tstd_Set_434a496e;
let mut t_33: u64;
let mut t_34: u64;
v_28 = __f0;
x_29 = k_strata_kernel_segments_reads_of_21f88d02_u(v_3.f_5, v_22);
t_30 = k_std_map_entries_72674ccf(x_29.f_2);
t_31 = t_6;
t_33 = 0u64;
t_34 = (t_30.len() as u64);
'l_L_35: loop {
__nm_tick("strata.kernel.segments.needs_for");
let mut t_32: Tstd_Tuple2_0a51185a;
let mut x_36: Tstrata_types_Value;
let mut r_51: Tstd_Set_434a496e;
if ((((t_33) >= (t_34)) as u8)) != 0 {
break 'l_L_35;
} else {
}
t_32 = t_30[__nm_ix(t_33)].clone();
x_36 = k_strata_kernel_state_Record_get_4ef205d7_u(v_28.clone(), t_32.f_0);
{ let __nm_s = x_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_41: Tstrata_types_RecordId;
let mut t_42: Tstrata_types_ObjectTypeId;
let mut t_43: Tstrata_types_StateNeed;
let mut t_44: u8;
let mut t_45: u8;
let mut r_49: Tstd_Set_434a496e;
v_41 = __f0;
t_42 = t_32.f_1.f_0.clone();
t_43 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_42, v_41.clone())) };
t_44 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), t_43);
t_45 = ((t_44) ^ (1u8));
if (t_45) != 0 {
let mut t_46: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_47: Tstrata_types_ObjectTypeId;
let mut t_48: Tstrata_types_StateNeed;
t_46 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_47 = t_32.f_1.f_0;
t_48 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_47, v_41)) };
r_49 = k_std_set_insert_cc1161f9_u(t_46, t_31, t_48);
} else {
r_49 = t_31;
}
r_51 = r_49;
}
_ => {
r_51 = t_31;
}
}
}
t_31 = r_51;
t_33 = (t_33).wrapping_add(1u64);
}
r_52 = t_31;
}
_ => {
__nm_trap();
}
}
}
r_54 = r_52;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
r_54 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_56 = r_54;
} else {
let mut t_55: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
t_55 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_56 = k_std_set_insert_cc1161f9_u(t_55, t_6, x_24);
}
r_92 = r_56;
}
__nm_Tstrata_kernel_segments_Locate::C1 => {
let mut t_57: Arc<String>;
let mut t_58: Tstrata_types_Value;
let mut x_59: Tstrata_types_StateNeed;
let mut t_60: u8;
let mut r_91: Tstd_Set_434a496e;
t_57 = t_7.f_1.f_0.clone();
t_58 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C3(t_57)) };
x_59 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(v_22.f_2.clone(), v_22.f_9.clone(), t_58)) };
t_60 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), x_59.clone());
if (t_60) != 0 {
let mut t_61: Tstrata_types_Result_0fb4ac60;
let mut r_89: Tstd_Set_434a496e;
t_61 = k_strata_kernel_segments_locate_b6f1ef24_u(v_22.clone(), x_4, t_7);
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_62: Tstd_Option_f8e46209;
let mut r_87: Tstd_Set_434a496e;
v_62 = __f0;
{ let __nm_s = v_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_87 = t_6;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_63: Tstrata_types_Record;
let mut x_64: Tstrata_kernel_segments_Reads;
let mut t_65: Arc<Vec<Tstd_Tuple2_0a51185a>>;
let mut t_66: Tstd_Set_434a496e;
let mut t_68: u64;
let mut t_69: u64;
v_63 = __f0;
x_64 = k_strata_kernel_segments_reads_of_21f88d02_u(v_3.f_5, v_22);
t_65 = k_std_map_entries_72674ccf(x_64.f_2);
t_66 = t_6;
t_68 = 0u64;
t_69 = (t_65.len() as u64);
'l_L_70: loop {
__nm_tick("strata.kernel.segments.needs_for");
let mut t_67: Tstd_Tuple2_0a51185a;
let mut x_71: Tstrata_types_Value;
let mut r_86: Tstd_Set_434a496e;
if ((((t_68) >= (t_69)) as u8)) != 0 {
break 'l_L_70;
} else {
}
t_67 = t_65[__nm_ix(t_68)].clone();
x_71 = k_strata_kernel_state_Record_get_4ef205d7_u(v_63.clone(), t_67.f_0);
{ let __nm_s = x_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C5(__f0) => {
let mut v_76: Tstrata_types_RecordId;
let mut t_77: Tstrata_types_ObjectTypeId;
let mut t_78: Tstrata_types_StateNeed;
let mut t_79: u8;
let mut t_80: u8;
let mut r_84: Tstd_Set_434a496e;
v_76 = __f0;
t_77 = t_67.f_1.f_0.clone();
t_78 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_77, v_76.clone())) };
t_79 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2.clone(), t_78);
t_80 = ((t_79) ^ (1u8));
if (t_80) != 0 {
let mut t_81: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_82: Tstrata_types_ObjectTypeId;
let mut t_83: Tstrata_types_StateNeed;
t_81 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_82 = t_67.f_1.f_0;
t_83 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(t_82, v_76)) };
r_84 = k_std_set_insert_cc1161f9_u(t_81, t_66, t_83);
} else {
r_84 = t_66;
}
r_86 = r_84;
}
_ => {
r_86 = t_66;
}
}
}
t_66 = r_86;
t_68 = (t_68).wrapping_add(1u64);
}
r_87 = t_66;
}
_ => {
__nm_trap();
}
}
}
r_89 = r_87;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
r_89 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_91 = r_89;
} else {
let mut t_90: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
t_90 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
r_91 = k_std_set_insert_cc1161f9_u(t_90, t_6, x_59);
}
r_92 = r_91;
}
__nm_Tstrata_kernel_segments_Locate::C2 => {
r_92 = t_6;
}
_ => {
__nm_trap();
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_kernel_segments_next_wake_42d6cef9(mut a0: Tstrata_types_Expr) -> Arc<dyn Fn(Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_expr_Env| -> Tstd_Option_b2614e51 { k_strata_kernel_segments_next_wake_42d6cef9_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51>) };
}

fn k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd__nm_init() -> Arc<Vec<i64>> {
return Arc::new(Vec::<i64>::new());
}

pub fn k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd() -> Arc<Vec<i64>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd, k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd__nm_init)) }

pub fn k_strata_kernel_segments_next_wake_42d6cef9_l_0(mut cp_3: Tstrata_types_Expr, mut a0: Tstrata_kernel_expr_Env) -> Tstd_Option_b2614e51 {
let mut t_1: Tstrata_types_Timestamp;
let mut x_2: Tstrata_kernel_expr_Env;
let mut t_4: Arc<Vec<i64>>;
let mut x_5: Arc<Vec<i64>>;
let mut t_6: Tstd_Option_960e8fd3;
let mut t_7: Tstd_Option_960e8fd3;
let mut t_9: u64;
let mut t_10: u64;
let mut r_22: Tstd_Option_b2614e51;
t_1 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
x_2 = Tstrata_kernel_expr_Env { f_0: a0.f_0.clone(), f_1: a0.f_1.clone(), f_2: a0.f_2.clone(), f_3: a0.f_3.clone(), f_4: t_1, f_5: a0.f_5.clone(), f_6: a0.f_6.clone(), f_7: a0.f_7.clone() };
t_4 = k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd();
x_5 = k_strata_kernel_segments_thresholds_c8a32382_u(cp_3, a0.clone(), x_2, t_4);
t_6 = __nm_c1b702981a87e507f();
t_7 = t_6;
t_9 = 0u64;
t_10 = (x_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.next_wake");
let mut t_8: i64;
let mut t_12: i64;
let mut t_13: Tstd_Ordering;
let mut r_14: u8;
let mut r_19: Tstd_Option_960e8fd3;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = x_5[__nm_ix(t_9)].clone();
t_12 = a0.f_4.f_0.clone();
t_13 = k_std_cmp_i64_bee64939_u(t_8, t_12);
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C2 => {
r_14 = 1u8;
}
_ => {
r_14 = 0u8;
}
}
}
if (r_14) != 0 {
let mut r_18: Tstd_Option_960e8fd3;
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_18 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_8)) };
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_15: i64;
let mut t_16: Tstd_Ordering;
let mut r_17: Tstd_Option_960e8fd3;
v_15 = __f0;
t_16 = k_std_cmp_i64_bee64939_u(t_8, v_15);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
r_17 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(t_8)) };
}
_ => {
r_17 = Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C1(v_15)) };
}
}
}
r_18 = r_17;
}
_ => {
__nm_trap();
}
}
}
r_19 = r_18;
} else {
r_19 = t_7;
}
t_7 = r_19;
t_9 = (t_9).wrapping_add(1u64);
}
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_960e8fd3::C0 => {
r_22 = __nm_c1fc3093bbf8bbf02();
}
__nm_Tstd_Option_960e8fd3::C1(__f0) => {
let mut v_20: i64;
let mut t_21: Tstrata_types_Timestamp;
v_20 = __f0;
t_21 = Tstrata_types_Timestamp { f_0: v_20 };
r_22 = Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_kernel_segments_overlay_e74f38f0(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>| -> Tstrata_types_State { k_strata_kernel_segments_overlay_e74f38f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State>) };
}

pub fn k_strata_kernel_segments_overlay_e74f38f0_l_0(mut cp_1: Tstrata_types_State, mut a0: Arc<Vec<Tstd_Tuple2_6da49e2a>>) -> Tstrata_types_State {
let mut r_51: Tstrata_types_State;
{ let __nm_s = cp_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_51 = cp_1;
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_2: Tstrata_types_TenantState;
let mut r_4: Tstd_Set_434a496e;
let mut x_5: Tstd_Set_434a496e;
let mut t_6: Tstd_Tuple2_dcc56c7f;
let mut t_7: Tstd_Tuple2_dcc56c7f;
let mut t_9: u64;
let mut t_10: u64;
let mut t_48: Tstd_Option_6085bea9;
let mut r_50: Tstrata_types_Coverage;
v_2 = __f0.clone();
{ let __nm_s = cp_1.f_2.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Coverage::C0 => {
r_4 = k_std_set_empty_e303dcfe();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
let mut v_3: Tstd_Set_434a496e;
v_3 = __f0.clone();
r_4 = v_3;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
t_6 = Tstd_Tuple2_dcc56c7f { f_0: v_2, f_1: x_5 };
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.overlay");
let mut t_8: Tstd_Tuple2_6da49e2a;
let mut r_47: Tstd_Tuple2_dcc56c7f;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
{ let __nm_s = t_8.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut r_28: Tstd_Tuple2_dcc56c7f;
{ let __nm_s = t_8.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_28 = Tstd_Tuple2_dcc56c7f { f_0: t_7.f_0, f_1: t_7.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_12: Tstrata_types_Record;
let mut x_13: Tstrata_types_ObjectTypeId;
let mut x_14: Tstrata_types_RecordId;
let mut t_15: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_16: Tstrata_types_StateNeed;
let mut x_17: Tstd_Set_434a496e;
let mut t_18: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_19: Tstd_Map_4bb70482;
let mut t_20: Tstd_Option_91f6afcc;
let mut r_26: Tstd_Map_4bb70482;
let mut x_27: Tstrata_types_TenantState;
v_12 = __f0;
x_13 = v_12.f_1;
x_14 = v_12.f_0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_16 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_13.clone(), x_14.clone())) };
x_17 = k_std_set_insert_cc1161f9_u(t_15, t_7.f_1, t_16);
t_18 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_19 = t_7.f_0.f_7.clone();
t_20 = k_std_map_get_c0f25c9a_u(t_18, t_19, x_13.clone());
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_26 = t_7.f_0.f_7.clone();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_21: Tstd_Map_b6bfd7da;
let mut t_22: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Map_4bb70482;
let mut t_24: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_25: Tstd_Map_b6bfd7da;
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_23 = t_7.f_0.f_7.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_25 = k_std_map_remove_de2b604d_u(t_24, v_21, x_14);
r_26 = k_std_map_insert_f262bfb6_u(t_22, t_23, x_13, t_25);
}
_ => {
__nm_trap();
}
}
}
x_27 = Tstrata_types_TenantState { f_7: r_26, ..t_7.f_0 };
r_28 = Tstd_Tuple2_dcc56c7f { f_0: x_27, f_1: x_17 };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_28;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_29: Tstrata_types_Record;
let mut x_30: Tstrata_types_ObjectTypeId;
let mut x_31: Tstrata_types_RecordId;
let mut t_32: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_33: Tstrata_types_StateNeed;
let mut x_34: Tstd_Set_434a496e;
let mut t_35: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_36: Tstd_Map_4bb70482;
let mut t_37: Tstd_Option_91f6afcc;
let mut r_39: Tstd_Map_b6bfd7da;
let mut x_40: Tstd_Map_b6bfd7da;
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_42: Tstd_Map_4bb70482;
let mut t_43: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_44: Tstd_Map_b6bfd7da;
let mut t_45: Tstd_Map_4bb70482;
let mut x_46: Tstrata_types_TenantState;
v_29 = __f0;
x_30 = v_29.f_1.clone();
x_31 = v_29.f_0.clone();
t_32 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_33 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(x_30.clone(), x_31.clone())) };
x_34 = k_std_set_insert_cc1161f9_u(t_32, t_7.f_1, t_33);
t_35 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_36 = t_7.f_0.f_7.clone();
t_37 = k_std_map_get_c0f25c9a_u(t_35, t_36, x_30.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91f6afcc::C0 => {
r_39 = k_std_map_empty_cca1c725();
}
__nm_Tstd_Option_91f6afcc::C1(__f0) => {
let mut v_38: Tstd_Map_b6bfd7da;
v_38 = __f0;
r_39 = v_38;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = t_7.f_0.f_7.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_44 = k_std_map_insert_7a9d6b06_u(t_43, x_40, x_31, v_29);
t_45 = k_std_map_insert_f262bfb6_u(t_41, t_42, x_30, t_44);
x_46 = Tstrata_types_TenantState { f_7: t_45, ..t_7.f_0 };
r_47 = Tstd_Tuple2_dcc56c7f { f_0: x_46, f_1: x_34 };
}
_ => {
__nm_trap();
}
}
}
t_7 = r_47;
t_9 = (t_9).wrapping_add(1u64);
}
t_48 = Tstd_Option_6085bea9 { v: Arc::new(__nm_Tstd_Option_6085bea9::C1(t_7.f_0)) };
{ let __nm_s = cp_1.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Coverage::C0 => {
r_50 = __nm_cbd20a4116759aed0();
}
__nm_Tstrata_types_Coverage::C1(__f0) => {
r_50 = Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C1(t_7.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_51 = Tstrata_types_State { f_0: cp_1.f_0, f_1: t_48, f_2: r_50 };
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Option_1e1b3699> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Option_1e1b3699 { k_strata_kernel_segments_person_of_a0ed6d69_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Option_1e1b3699>) };
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_l_0(mut cp_1: Tstrata_types_Record, mut a0: Tstrata_types_FieldId) -> Tstd_Option_1e1b3699 {
let mut t_2: Tstrata_types_Value;
let mut r_38: Tstd_Option_1e1b3699;
t_2 = k_strata_kernel_state_Record_get_4ef205d7_u(cp_1, a0);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Value::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: u8;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u8;
let mut t_29: Arc<dyn Fn(u32) -> u8>;
let mut t_30: u8;
let mut t_31: u8;
let mut t_32: u8;
let mut r_34: Tstd_Option_1e1b3699;
v_5 = __f0;
t_6 = Big::S(0i64);
t_7 = k_std_str_char_len_96e96389(v_5.clone());
t_8 = __nm_blt(t_6, t_7);
t_9 = k_std_str_char_len_96e96389(v_5.clone());
t_10 = Big::S(96i64);
t_11 = __nm_ble(t_9, t_10);
t_29 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_kernel_segments_person_of_a0ed6d69_l_12(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
t_30 = k_std_str_all_chars_2cab6ee1_u(v_5.clone(), t_29);
t_31 = ((t_11) & (t_30));
t_32 = ((t_8) & (t_31));
if (t_32) != 0 {
let mut t_33: Tstrata_types_PrincipalId;
t_33 = Tstrata_types_PrincipalId { f_0: v_5 };
r_34 = Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C1(t_33)) };
} else {
r_34 = __nm_c641457c101064e06();
}
r_38 = r_34;
}
_ => {
r_38 = __nm_c641457c101064e06();
}
}
}
return r_38;
}

pub fn k_strata_kernel_segments_person_of_a0ed6d69_l_12(mut a0: u32) -> u8 {
let mut t_13: u8;
let mut r_28: u8;
t_13 = k_std_char_is_ascii_alnum_1395ebdd(a0);
if (t_13) != 0 {
r_28 = 1u8;
} else {
let mut t_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_27: u8;
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(95i64);
t_16 = __nm_beq(t_14, t_15);
if (t_16) != 0 {
r_27 = 1u8;
} else {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u8;
let mut r_26: u8;
t_17 = k_std_char_code_b1b749bb(a0);
t_18 = Big::S(58i64);
t_19 = __nm_beq(t_17, t_18);
if (t_19) != 0 {
r_26 = 1u8;
} else {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u8;
let mut r_25: u8;
t_20 = k_std_char_code_b1b749bb(a0);
t_21 = Big::S(46i64);
t_22 = __nm_beq(t_20, t_21);
if (t_22) != 0 {
r_25 = 1u8;
} else {
let mut t_23: Big;
let mut t_24: Big;
t_23 = k_std_char_code_b1b749bb(a0);
t_24 = Big::S(45i64);
r_25 = __nm_beq(t_23, t_24);
}
r_26 = r_25;
}
r_27 = r_26;
}
r_28 = r_27;
}
return r_28;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> { k_strata_kernel_segments_plan_change_7c6bc03f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>>) };
}

fn k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb__nm_init() -> Tstd_Tuple2_8a3fb8e3 {
let mut t_0: Tstd_Set_1e124318;
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
t_0 = k_std_set_empty_1d526e9c();
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Tuple2_8a3fb8e3 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb() -> Tstd_Tuple2_8a3fb8e3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb, k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb__nm_init)) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d__nm_init() -> Tstd_Tuple2_a9e8399a {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Referencing>::new());
return Tstd_Tuple2_a9e8399a { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d() -> Tstd_Tuple2_a9e8399a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d, k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d__nm_init)) }

fn k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10() -> Arc<Vec<Tstrata_types_PrincipalId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10, k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10__nm_init)) }

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_0(mut cp_218: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan> {
return { let __c0 = cp_218; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_DomainEvent>>| -> Tstrata_kernel_segments_ChangePlan { k_strata_kernel_segments_plan_change_7c6bc03f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan>) };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1(mut cp_3: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_10: Tstrata_types_TenantSchema, mut a0: Arc<Vec<Tstrata_types_DomainEvent>>) -> Tstrata_kernel_segments_ChangePlan {
let mut x_2: Arc<Vec<Tstd_Tuple2_6da49e2a>>;
let mut t_4: Tstd_Tuple2_a9e8399a;
let mut t_5: Tstd_Tuple2_a9e8399a;
let mut t_7: u64;
let mut t_8: u64;
let mut t_215: Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>;
let mut t_216: Tstd_Set_20622254;
let mut t_217: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
x_2 = k_strata_kernel_segments_changes_14599c0f(a0.clone());
t_4 = k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d();
t_5 = t_4;
t_7 = 0u64;
t_8 = (cp_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.segments.plan_change");
let mut t_6: Tstrata_kernel_segments_Segment;
let mut x_11: Tstrata_kernel_segments_Reads;
let mut t_12: Tstd_Tuple2_8a3fb8e3;
let mut t_13: Tstd_Tuple2_8a3fb8e3;
let mut t_15: u64;
let mut t_16: u64;
let mut x_162: Tstd_Tuple2_8a3fb8e3;
let mut r_210: Tstd_Set_1e124318;
let mut x_211: Tstd_Set_1e124318;
let mut x_212: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_213: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_214: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = cp_3[__nm_ix(t_7)].clone();
x_11 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_10.clone(), t_6.clone());
t_12 = k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb();
t_13 = t_12;
t_15 = 0u64;
t_16 = (x_2.len() as u64);
'l_L_17: loop {
__nm_tick("strata.kernel.segments.plan_change");
let mut t_14: Tstd_Tuple2_6da49e2a;
let mut r_21: Tstd_Option_e247e6e2;
let mut x_22: Tstd_Option_e247e6e2;
let mut r_161: Tstd_Tuple2_8a3fb8e3;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = x_2[__nm_ix(t_15)].clone();
{ let __nm_s = t_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
let mut r_19: Tstd_Option_e247e6e2;
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_19 = __nm_c6a9e8e51cbb18f01();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_18: Tstrata_types_Record;
v_18 = __f0.clone();
r_19 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_18.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_21 = r_19;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_20: Tstrata_types_Record;
v_20 = __f0.clone();
r_21 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_20.f_1)) };
}
_ => {
__nm_trap();
}
}
}
x_22 = r_21;
{ let __nm_s = x_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_161 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_23: Tstrata_types_ObjectTypeId;
v_23 = __f0;
r_161 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o0(v_23, t_6.clone(), t_14, x_11.clone(), t_13);
}
_ => {
__nm_trap();
}
}
}
t_13 = r_161;
t_15 = (t_15).wrapping_add(1u64);
}
x_162 = t_13;
if (x_11.f_4) != 0 {
r_210 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o6(a0.clone(), x_162.clone(), t_6);
} else {
r_210 = x_162.f_0;
}
x_211 = r_210;
x_212 = k_std_set_elements_c3cea6e8(x_211);
t_213 = k_std_array_concat_85ba4464_u(t_5.f_0, x_212);
t_214 = k_std_array_concat_5dae7524_u(t_5.f_1, x_162.f_1);
t_5 = Tstd_Tuple2_a9e8399a { f_0: t_213, f_1: t_214 };
t_7 = (t_7).wrapping_add(1u64);
}
t_215 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Referencing| -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering> { k_strata_kernel_segments_Referencing_cmp_d4c5d6d4(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Arc<dyn Fn(Tstrata_kernel_segments_Referencing) -> Tstd_Ordering>>) };
t_216 = k_std_set_of_array_dfdbf636_u(t_215, t_5.f_1);
t_217 = k_std_set_elements_605ceef8(t_216);
return Tstrata_kernel_segments_ChangePlan { f_0: t_5.f_0, f_1: t_217 };
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_126(mut cp_128: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_127: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_127 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_127, cp_128, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_149(mut cp_151: Tstd_Set_9f8c6afd, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_150: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_150 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
return k_std_set_has_f402d93c_u(t_150, cp_151, a0);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o0(mut v_23: Tstrata_types_ObjectTypeId, mut t_6: Tstrata_kernel_segments_Segment, mut t_14: Tstd_Tuple2_6da49e2a, mut x_11: Tstrata_kernel_segments_Reads, mut t_13: Tstd_Tuple2_8a3fb8e3) -> Tstd_Tuple2_8a3fb8e3 {
let mut t_24: u8;
let mut r_160: Tstd_Tuple2_8a3fb8e3;
let mut r_161: Tstd_Tuple2_8a3fb8e3;
t_24 = k_strata_types_ObjectTypeId_eq_ee014195_u(v_23.clone(), t_6.f_2.clone());
if (t_24) != 0 {
r_160 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o1(t_14, t_6, x_11, t_13, v_23);
} else {
r_160 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o5(t_14, t_13, x_11, v_23, t_6);
}
r_161 = r_160;
return r_161;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o1(mut t_14: Tstd_Tuple2_6da49e2a, mut t_6: Tstrata_kernel_segments_Segment, mut x_11: Tstrata_kernel_segments_Reads, mut t_13: Tstd_Tuple2_8a3fb8e3, mut v_23: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_8a3fb8e3 {
let mut r_42: u8;
let mut r_137: Tstd_Tuple2_8a3fb8e3;
let mut r_160: Tstd_Tuple2_8a3fb8e3;
{ let __nm_s = t_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_42 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_25: Tstrata_types_Record;
let mut r_41: u8;
v_25 = __f0.clone();
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_26: Tstrata_types_Record;
let mut x_27: Tstd_Set_9f8c6afd;
let mut t_38: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_39: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_40: u8;
v_26 = __f0.clone();
x_27 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_25, v_26);
t_38 = { let __c0 = t_6.f_9.clone(); let __c1 = x_11.f_0.clone(); let __c2 = x_11.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_28(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_39 = k_std_set_elements_78e553b6(x_27);
t_40 = k_std_array_any_5fb98682_u(t_38, t_39);
r_41 = ((x_11.f_1.clone()) | (t_40));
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
if (r_42) != 0 {
r_137 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o2(t_14, t_13, t_6, x_11, v_23);
} else {
r_137 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
r_160 = r_137;
return r_160;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o2(mut t_14: Tstd_Tuple2_6da49e2a, mut t_13: Tstd_Tuple2_8a3fb8e3, mut t_6: Tstrata_kernel_segments_Segment, mut x_11: Tstrata_kernel_segments_Reads, mut v_23: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_8a3fb8e3 {
let mut r_136: Tstd_Tuple2_8a3fb8e3;
let mut r_137: Tstd_Tuple2_8a3fb8e3;
{ let __nm_s = t_14.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_136 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o3(t_14, t_13, t_6);
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_67: Tstrata_types_Record;
v_67 = __f0.clone();
r_136 = k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o4(t_14, t_13, t_6, v_67, x_11, v_23);
}
_ => {
__nm_trap();
}
}
}
r_137 = r_136;
return r_137;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o3(mut t_14: Tstd_Tuple2_6da49e2a, mut t_13: Tstd_Tuple2_8a3fb8e3, mut t_6: Tstrata_kernel_segments_Segment) -> Tstd_Tuple2_8a3fb8e3 {
let mut r_50: Tstd_Set_1e124318;
let mut x_51: Tstd_Set_1e124318;
let mut r_66: Tstd_Set_1e124318;
let mut r_136: Tstd_Tuple2_8a3fb8e3;
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_50 = t_13.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_43: Tstrata_types_Record;
let mut t_44: Tstd_Option_1e1b3699;
let mut r_49: Tstd_Set_1e124318;
v_43 = __f0.clone();
t_44 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_43.clone(), t_6.f_9.clone());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_49 = t_13.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_45: Tstrata_types_PrincipalId;
let mut t_46: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_47: Tstrata_kernel_segments_Locate;
let mut t_48: Tstrata_kernel_segments_Target;
v_45 = __f0;
t_46 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_47 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_43.f_0)) };
t_48 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_45, f_2: t_47 };
r_49 = k_std_set_insert_4f68949e_u(t_46, t_13.f_0, t_48);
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
x_51 = r_50;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_66 = x_51;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_52: Tstrata_types_Record;
let mut t_53: Tstd_Option_1e1b3699;
let mut r_65: Tstd_Set_1e124318;
v_52 = __f0;
t_53 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_52, t_6.f_9.clone());
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_65 = x_51;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_54: Tstrata_types_PrincipalId;
let mut r_59: u8;
let mut x_60: u8;
let mut r_64: Tstd_Set_1e124318;
v_54 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_55: Tstrata_types_Record;
let mut t_56: Tstd_Option_1e1b3699;
let mut r_58: u8;
v_55 = __f0;
t_56 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_55, t_6.f_9);
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_58 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_57: Tstrata_types_PrincipalId;
v_57 = __f0;
r_58 = k_strata_types_PrincipalId_eq_f32e258b_u(v_57, v_54.clone());
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
if (x_60) != 0 {
r_64 = x_51;
} else {
let mut t_61: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_62: Tstrata_kernel_segments_Locate;
let mut t_63: Tstrata_kernel_segments_Target;
t_61 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_62 = __nm_c0d953897f424f640();
t_63 = Tstrata_kernel_segments_Target { f_0: t_6.f_0, f_1: v_54, f_2: t_62 };
r_64 = k_std_set_insert_4f68949e_u(t_61, x_51, t_63);
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
r_66 = r_65;
}
_ => {
__nm_trap();
}
}
}
r_136 = Tstd_Tuple2_8a3fb8e3 { f_0: r_66, f_1: t_13.f_1 };
return r_136;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o4(mut t_14: Tstd_Tuple2_6da49e2a, mut t_13: Tstd_Tuple2_8a3fb8e3, mut t_6: Tstrata_kernel_segments_Segment, mut v_67: Tstrata_types_Record, mut x_11: Tstrata_kernel_segments_Reads, mut v_23: Tstrata_types_ObjectTypeId) -> Tstd_Tuple2_8a3fb8e3 {
let mut r_135: Tstd_Tuple2_8a3fb8e3;
let mut r_136: Tstd_Tuple2_8a3fb8e3;
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
let mut r_75: Tstd_Set_1e124318;
let mut x_76: Tstd_Set_1e124318;
let mut r_91: Tstd_Set_1e124318;
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_75 = t_13.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_68: Tstrata_types_Record;
let mut t_69: Tstd_Option_1e1b3699;
let mut r_74: Tstd_Set_1e124318;
v_68 = __f0.clone();
t_69 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_68.clone(), t_6.f_9.clone());
{ let __nm_s = t_69;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_74 = t_13.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_70: Tstrata_types_PrincipalId;
let mut t_71: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_72: Tstrata_kernel_segments_Locate;
let mut t_73: Tstrata_kernel_segments_Target;
v_70 = __f0;
t_71 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_72 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_68.f_0)) };
t_73 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_70, f_2: t_72 };
r_74 = k_std_set_insert_4f68949e_u(t_71, t_13.f_0, t_73);
}
_ => {
__nm_trap();
}
}
}
r_75 = r_74;
}
_ => {
__nm_trap();
}
}
}
x_76 = r_75;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_91 = x_76;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_77: Tstrata_types_Record;
let mut t_78: Tstd_Option_1e1b3699;
let mut r_90: Tstd_Set_1e124318;
v_77 = __f0;
t_78 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_77, t_6.f_9.clone());
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_90 = x_76;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_79: Tstrata_types_PrincipalId;
let mut r_84: u8;
let mut x_85: u8;
let mut r_89: Tstd_Set_1e124318;
v_79 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_84 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_80: Tstrata_types_Record;
let mut t_81: Tstd_Option_1e1b3699;
let mut r_83: u8;
v_80 = __f0;
t_81 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_80, t_6.f_9);
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_82: Tstrata_types_PrincipalId;
v_82 = __f0;
r_83 = k_strata_types_PrincipalId_eq_f32e258b_u(v_82, v_79.clone());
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
x_85 = r_84;
if (x_85) != 0 {
r_89 = x_76;
} else {
let mut t_86: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_87: Tstrata_kernel_segments_Locate;
let mut t_88: Tstrata_kernel_segments_Target;
t_86 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_87 = __nm_c0d953897f424f640();
t_88 = Tstrata_kernel_segments_Target { f_0: t_6.f_0, f_1: v_79, f_2: t_87 };
r_89 = k_std_set_insert_4f68949e_u(t_86, x_76, t_88);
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
r_135 = Tstd_Tuple2_8a3fb8e3 { f_0: r_91, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_92: Tstrata_types_Record;
let mut x_93: Tstd_Set_9f8c6afd;
let mut r_101: Tstd_Set_1e124318;
let mut x_102: Tstd_Set_1e124318;
let mut r_117: Tstd_Set_1e124318;
let mut t_118: Arc<Vec<Tstd_Tuple2_0a51185a>>;
let mut t_119: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
let mut t_121: u64;
let mut t_122: u64;
v_92 = __f0.clone();
x_93 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_67, v_92.clone());
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f8e46209::C0 => {
r_101 = t_13.f_0;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_94: Tstrata_types_Record;
let mut t_95: Tstd_Option_1e1b3699;
let mut r_100: Tstd_Set_1e124318;
v_94 = __f0.clone();
t_95 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_94.clone(), t_6.f_9.clone());
{ let __nm_s = t_95;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_100 = t_13.f_0;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_96: Tstrata_types_PrincipalId;
let mut t_97: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_98: Tstrata_kernel_segments_Locate;
let mut t_99: Tstrata_kernel_segments_Target;
v_96 = __f0;
t_97 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_98 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(v_94.f_0)) };
t_99 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_96, f_2: t_98 };
r_100 = k_std_set_insert_4f68949e_u(t_97, t_13.f_0, t_99);
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
}
_ => {
__nm_trap();
}
}
}
x_102 = r_101;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_117 = x_102;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_103: Tstrata_types_Record;
let mut t_104: Tstd_Option_1e1b3699;
let mut r_116: Tstd_Set_1e124318;
v_103 = __f0;
t_104 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_103, t_6.f_9.clone());
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_116 = x_102;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_105: Tstrata_types_PrincipalId;
let mut r_110: u8;
let mut x_111: u8;
let mut r_115: Tstd_Set_1e124318;
v_105 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_110 = 0u8;
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_106: Tstrata_types_Record;
let mut t_107: Tstd_Option_1e1b3699;
let mut r_109: u8;
v_106 = __f0;
t_107 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_106, t_6.f_9);
{ let __nm_s = t_107;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_109 = 0u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_108: Tstrata_types_PrincipalId;
v_108 = __f0;
r_109 = k_strata_types_PrincipalId_eq_f32e258b_u(v_108, v_105.clone());
}
_ => {
__nm_trap();
}
}
}
r_110 = r_109;
}
_ => {
__nm_trap();
}
}
}
x_111 = r_110;
if (x_111) != 0 {
r_115 = x_102;
} else {
let mut t_112: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_113: Tstrata_kernel_segments_Locate;
let mut t_114: Tstrata_kernel_segments_Target;
t_112 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_113 = __nm_c0d953897f424f640();
t_114 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: v_105, f_2: t_113 };
r_115 = k_std_set_insert_4f68949e_u(t_112, x_102, t_114);
}
r_116 = r_115;
}
_ => {
__nm_trap();
}
}
}
r_117 = r_116;
}
_ => {
__nm_trap();
}
}
}
t_118 = k_std_map_entries_72674ccf(x_11.f_2);
t_119 = t_13.f_1;
t_121 = 0u64;
t_122 = (t_118.len() as u64);
'l_L_123: loop {
__nm_tick("strata.kernel.segments.plan_change");
let mut t_120: Tstd_Tuple2_0a51185a;
let mut t_124: Tstrata_types_ObjectTypeId;
let mut t_125: u8;
let mut r_134: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_118[__nm_ix(t_121)].clone();
t_124 = t_120.f_1.f_0.clone();
t_125 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_124, v_23.clone());
if (t_125) != 0 {
let mut t_129: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_130: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_131: u8;
let mut r_133: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
t_129 = { let __c0 = t_120.f_1.f_1; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_126(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_130 = k_std_set_elements_78e553b6(x_93.clone());
t_131 = k_std_array_any_5fb98682_u(t_129, t_130);
if (t_131) != 0 {
let mut t_132: Tstrata_kernel_segments_Referencing;
t_132 = Tstrata_kernel_segments_Referencing { f_0: t_6.f_0.clone(), f_1: t_6.f_2.clone(), f_2: t_120.f_0, f_3: v_92.f_0.clone() };
r_133 = { let mut __t = t_119; let __v = t_132; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_133 = t_119;
}
r_134 = r_133;
} else {
r_134 = t_119;
}
t_119 = r_134;
t_121 = (t_121).wrapping_add(1u64);
}
r_135 = Tstd_Tuple2_8a3fb8e3 { f_0: r_117, f_1: t_119 };
}
_ => {
__nm_trap();
}
}
}
r_136 = r_135;
return r_136;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o5(mut t_14: Tstd_Tuple2_6da49e2a, mut t_13: Tstd_Tuple2_8a3fb8e3, mut x_11: Tstrata_kernel_segments_Reads, mut v_23: Tstrata_types_ObjectTypeId, mut t_6: Tstrata_kernel_segments_Segment) -> Tstd_Tuple2_8a3fb8e3 {
let mut r_159: Tstd_Tuple2_8a3fb8e3;
let mut r_160: Tstd_Tuple2_8a3fb8e3;
{ let __nm_s = t_14.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_159 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_138: Tstrata_types_Record;
let mut r_158: Tstd_Tuple2_8a3fb8e3;
v_138 = __f0;
{ let __nm_s = t_14.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_158 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_13.f_1 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_139: Tstrata_types_Record;
let mut x_140: Tstd_Set_9f8c6afd;
let mut t_141: Arc<Vec<Tstd_Tuple2_0a51185a>>;
let mut t_142: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
let mut t_144: u64;
let mut t_145: u64;
v_139 = __f0;
x_140 = k_strata_kernel_segments_changed_fields_2feeca72_u(v_138, v_139.clone());
t_141 = k_std_map_entries_72674ccf(x_11.f_2);
t_142 = t_13.f_1;
t_144 = 0u64;
t_145 = (t_141.len() as u64);
'l_L_146: loop {
__nm_tick("strata.kernel.segments.plan_change");
let mut t_143: Tstd_Tuple2_0a51185a;
let mut t_147: Tstrata_types_ObjectTypeId;
let mut t_148: u8;
let mut r_157: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
if ((((t_144) >= (t_145)) as u8)) != 0 {
break 'l_L_146;
} else {
}
t_143 = t_141[__nm_ix(t_144)].clone();
t_147 = t_143.f_1.f_0.clone();
t_148 = k_strata_types_ObjectTypeId_eq_ee014195_u(t_147, v_23.clone());
if (t_148) != 0 {
let mut t_152: Arc<dyn Fn(Tstrata_types_FieldId) -> u8>;
let mut t_153: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_154: u8;
let mut r_156: Arc<Vec<Tstrata_kernel_segments_Referencing>>;
t_152 = { let __c0 = t_143.f_1.f_1; (Arc::new(move |_a0: Tstrata_types_FieldId| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_149(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> u8>) };
t_153 = k_std_set_elements_78e553b6(x_140.clone());
t_154 = k_std_array_any_5fb98682_u(t_152, t_153);
if (t_154) != 0 {
let mut t_155: Tstrata_kernel_segments_Referencing;
t_155 = Tstrata_kernel_segments_Referencing { f_0: t_6.f_0.clone(), f_1: t_6.f_2.clone(), f_2: t_143.f_0, f_3: v_139.f_0.clone() };
r_156 = { let mut __t = t_142; let __v = t_155; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
} else {
r_156 = t_142;
}
r_157 = r_156;
} else {
r_157 = t_142;
}
t_142 = r_157;
t_144 = (t_144).wrapping_add(1u64);
}
r_158 = Tstd_Tuple2_8a3fb8e3 { f_0: t_13.f_0, f_1: t_142 };
}
_ => {
__nm_trap();
}
}
}
r_159 = r_158;
}
_ => {
__nm_trap();
}
}
}
r_160 = r_159;
return r_160;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_1_o6(mut a0: Arc<Vec<Tstrata_types_DomainEvent>>, mut x_162: Tstd_Tuple2_8a3fb8e3, mut t_6: Tstrata_kernel_segments_Segment) -> Tstd_Set_1e124318 {
let mut t_163: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_164: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_166: u64;
let mut t_167: u64;
let mut t_196: Tstd_Set_1e124318;
let mut t_198: u64;
let mut t_199: u64;
let mut r_210: Tstd_Set_1e124318;
t_163 = k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10();
t_164 = t_163;
t_166 = 0u64;
t_167 = (a0.len() as u64);
'l_L_168: loop {
__nm_tick("strata.kernel.segments.plan_change");
let mut t_165: Tstrata_types_DomainEvent;
let mut r_195: Arc<Vec<Tstrata_types_PrincipalId>>;
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = a0[__nm_ix(t_166)].clone();
{ let __nm_s = t_165.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EventBody::C2(__f0, __f1) => {
let mut v_173: Tstrata_types_PrincipalId;
v_173 = __f0;
r_195 = { let mut __t = t_164; let __v = v_173; __nm_push("strata.kernel.segments.plan_change", &mut __t, __v); __t };
}
_ => {
r_195 = t_164;
}
}
}
t_164 = r_195;
t_166 = (t_166).wrapping_add(1u64);
}
t_196 = x_162.f_0;
t_198 = 0u64;
t_199 = (t_164.len() as u64);
'l_L_200: loop {
__nm_tick("strata.kernel.segments.plan_change");
let mut t_197: Tstrata_types_PrincipalId;
let mut t_203: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>;
let mut t_204: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_205: u8;
let mut r_209: Tstd_Set_1e124318;
if ((((t_198) >= (t_199)) as u8)) != 0 {
break 'l_L_200;
} else {
}
t_197 = t_164[__nm_ix(t_198)].clone();
t_203 = { let __c0 = t_197.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_plan_change_7c6bc03f_l_201(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
t_204 = k_std_set_elements_c3cea6e8(t_196.clone());
t_205 = k_std_array_any_4deb9a73_u(t_203, t_204);
if (t_205) != 0 {
r_209 = t_196;
} else {
let mut t_206: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>;
let mut t_207: Tstrata_kernel_segments_Locate;
let mut t_208: Tstrata_kernel_segments_Target;
t_206 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering> { k_strata_kernel_segments_Target_cmp_0be6f87e(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstd_Ordering>>) };
t_207 = __nm_cc98479472dc3784f();
t_208 = Tstrata_kernel_segments_Target { f_0: t_6.f_0.clone(), f_1: t_197, f_2: t_207 };
r_209 = k_std_set_insert_4f68949e_u(t_206, t_196, t_208);
}
t_196 = r_209;
t_198 = (t_198).wrapping_add(1u64);
}
r_210 = t_196;
return r_210;
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_201(mut cp_202: Tstrata_types_PrincipalId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
return k_strata_types_PrincipalId_eq_f32e258b_u(a0.f_1, cp_202);
}

pub fn k_strata_kernel_segments_plan_change_7c6bc03f_l_28(mut cp_29: Tstrata_types_FieldId, mut cp_32: Tstd_Set_9f8c6afd, mut cp_35: Tstd_Map_2a33b0c7, mut a0: Tstrata_types_FieldId) -> u8 {
let mut t_30: u8;
let mut t_31: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_33: u8;
let mut t_34: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_36: u8;
let mut t_37: u8;
t_30 = k_strata_types_FieldId_eq_929a38f5_u(a0.clone(), cp_29);
t_31 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_33 = k_std_set_has_f402d93c_u(t_31, cp_32, a0.clone());
t_34 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_36 = k_std_map_has_8cbd1594_u(t_34, cp_35, a0);
t_37 = ((t_33) | (t_36));
return ((t_30) | (t_37));
}

pub fn k_strata_kernel_segments_preview_d431df6f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> { k_strata_kernel_segments_preview_d431df6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>>) };
}

fn k_strata_kernel_segments_preview_d431df6f_k95a190eb__nm_init() -> Tstrata_types_Result_957c1b66 {
let mut t_0: Tstd_Tuple2_135984bc;
t_0 = Tstd_Tuple2_135984bc { f_0: 0u32, f_1: 0u32 };
return Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_0)) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_k95a190eb() -> Tstrata_types_Result_957c1b66 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_preview_d431df6f_k95a190eb, k_strata_kernel_segments_preview_d431df6f_k95a190eb__nm_init)) }

pub fn k_strata_kernel_segments_preview_d431df6f_l_0(mut cp_81: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>> {
return { let __c0 = cp_81; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> { k_strata_kernel_segments_preview_d431df6f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_1(mut cp_79: Tstrata_types_State, mut cp_80: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>> {
return { let __c0 = a0; let __c1 = cp_79; let __c2 = cp_80; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> { k_strata_kernel_segments_preview_d431df6f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_2(mut cp_76: Tstrata_kernel_segments_Segment, mut cp_77: Tstrata_types_State, mut cp_78: Tstrata_types_Principal, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>> {
return { let __c0 = cp_76; let __c1 = cp_77; let __c2 = a0; let __c3 = cp_78; (Arc::new(move |_a0: u32| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> { k_strata_kernel_segments_preview_d431df6f_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_3(mut cp_72: Tstrata_kernel_segments_Segment, mut cp_73: Tstrata_types_State, mut cp_74: Arc<Vec<Tstrata_types_Record>>, mut cp_75: Tstrata_types_Principal, mut a0: u32) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d> {
return { let __c0 = cp_72; let __c1 = cp_73; let __c2 = a0; let __c3 = cp_74; let __c4 = cp_75; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_81a8c75d { k_strata_kernel_segments_preview_d431df6f_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d>) };
}

pub fn k_strata_kernel_segments_preview_d431df6f_l_4(mut cp_5: Tstrata_kernel_segments_Segment, mut cp_6: Tstrata_types_State, mut cp_11: u32, mut cp_19: Arc<Vec<Tstrata_types_Record>>, mut cp_34: Tstrata_types_Principal, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_81a8c75d {
let mut r_71: Tstrata_types_Result_81a8c75d;
{ let __nm_s = cp_6.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_7: Tstrata_types_ErrorKind;
let mut t_8: Tstrata_types_DomainError;
t_7 = __nm_cf0c71234f1891674();
t_8 = k_strata_kernel_intent_DomainError_new_996df661_u(t_7, __nm_t76cd6a221d564827());
r_71 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(t_8)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_9: Tstrata_types_TenantState;
let mut x_10: Tstrata_kernel_rules_Lookup;
let mut t_12: u8;
let mut r_16: u32;
let mut x_17: u32;
let mut x_18: Big;
let mut x_20: Big;
let mut t_21: u8;
let mut r_22: Big;
let mut x_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut x_26: Arc<Vec<Tstrata_types_Record>>;
let mut t_27: Tstrata_types_Result_957c1b66;
let mut t_28: Tstrata_types_Result_957c1b66;
let mut t_30: u64;
let mut t_31: u64;
let mut r_70: Tstrata_types_Result_81a8c75d;
v_9 = __f0.clone();
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_9, f_1: cp_6.f_2.clone() };
t_12 = (((cp_11) < (1u32)) as u8);
if (t_12) != 0 {
r_16 = 1u32;
} else {
let mut t_13: u32;
let mut t_14: u8;
let mut r_15: u32;
t_13 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
t_14 = (((t_13) < (cp_11)) as u8);
if (t_14) != 0 {
r_15 = k_strata_kernel_segments_MAX_PREVIEW_43c65c28(0u8);
} else {
r_15 = cp_11;
}
r_16 = r_15;
}
x_17 = r_16;
x_18 = __nm_bofu(((x_17) as u128));
x_20 = __nm_bofu((((cp_19.len() as u64)) as u128));
t_21 = __nm_blt(x_18.clone(), x_20.clone());
if (t_21) != 0 {
r_22 = x_18.clone();
} else {
r_22 = x_20.clone();
}
x_23 = r_22;
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(x_23.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), t_24.clone()), x_23.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*{"array: out of bounds"});
} else {
}
x_26 = __nm_arr_slice("strata.kernel.segments.preview", cp_19.clone(), ((__nm_btos(t_24)) as u64), ((__nm_btos(x_23)) as u64));
t_27 = k_strata_kernel_segments_preview_d431df6f_k95a190eb();
t_28 = t_27;
t_30 = 0u64;
t_31 = (x_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.kernel.segments.preview");
let mut t_29: Tstrata_types_Record;
let mut r_59: Tstrata_types_Result_957c1b66;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
let mut v_33: Tstd_Tuple2_135984bc;
let mut t_35: Tstrata_types_Result_c4a3b3f7;
let mut r_57: Tstrata_types_Result_957c1b66;
v_33 = __f0.clone();
t_35 = k_strata_kernel_read_visible_in_a16c2a52_u(x_10.clone(), cp_34.clone(), t_29.clone(), a0.clone());
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_36: u8;
let mut r_55: Tstrata_types_Result_957c1b66;
v_36 = __f0;
if (v_36) != 0 {
let mut t_37: Tstd_Option_1e1b3699;
let mut r_53: Tstrata_types_Result_957c1b66;
t_37 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_29.clone(), cp_5.f_9.clone());
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
let mut t_38: Tstd_Tuple2_135984bc;
t_38 = Tstd_Tuple2_135984bc { f_0: v_33.f_0, f_1: v_33.f_1 };
r_53 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_38)) };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_39: Tstrata_types_PrincipalId;
let mut x_40: u32;
let mut t_41: Tstrata_types_Result_472c5b80;
let mut r_52: Tstrata_types_Result_957c1b66;
v_39 = __f0;
x_40 = (v_33.f_1).wrapping_add(1u32);
t_41 = k_strata_kernel_segments_evaluate_4531040b_u(cp_5.clone(), cp_6.clone(), t_29, v_39, a0.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
let mut v_42: Tstrata_kernel_segments_Evaluation;
let mut r_46: Tstrata_types_Result_957c1b66;
v_42 = __f0;
if (v_42.f_0) != 0 {
let mut t_43: u32;
let mut t_44: Tstd_Tuple2_135984bc;
t_43 = (v_33.f_0).wrapping_add(1u32);
t_44 = Tstd_Tuple2_135984bc { f_0: t_43, f_1: x_40 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_44)) };
} else {
let mut t_45: Tstd_Tuple2_135984bc;
t_45 = Tstd_Tuple2_135984bc { f_0: v_33.f_0, f_1: x_40 };
r_46 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_45)) };
}
r_52 = r_46;
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
let mut v_47: Tstrata_types_DomainError;
let mut t_48: Tstrata_types_ErrorKind;
let mut t_49: u8;
let mut r_51: Tstrata_types_Result_957c1b66;
v_47 = __f0;
t_48 = __nm_ce70b61e8b007f039();
t_49 = k_strata_types_ErrorKind_eq_2f326402_u(v_47.f_0.clone(), t_48);
if (t_49) != 0 {
let mut t_50: Tstd_Tuple2_135984bc;
t_50 = Tstd_Tuple2_135984bc { f_0: v_33.f_0, f_1: x_40 };
r_51 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_50)) };
} else {
r_51 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_47)) };
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
r_53 = r_52;
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
} else {
let mut t_54: Tstd_Tuple2_135984bc;
t_54 = Tstd_Tuple2_135984bc { f_0: v_33.f_0, f_1: v_33.f_1 };
r_55 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C0(t_54)) };
}
r_57 = r_55;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
let mut v_56: Tstrata_types_DomainError;
v_56 = __f0;
r_57 = Tstrata_types_Result_957c1b66 { v: Arc::new(__nm_Tstrata_types_Result_957c1b66::C1(v_56)) };
}
_ => {
__nm_trap();
}
}
}
r_59 = r_57;
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
r_59 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_59;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_957c1b66::C0(__f0) => {
let mut v_60: Tstd_Tuple2_135984bc;
let mut t_61: Tstrata_types_SegmentPreview;
let mut t_62: u8;
let mut r_67: Tstd_Option_9c2dd50d;
let mut t_68: Tstd_Tuple2_2e484fb6;
v_60 = __f0;
t_61 = Tstrata_types_SegmentPreview { f_0: v_60.f_0, f_1: v_60.f_1 };
t_62 = __nm_blt(x_18.clone(), x_20);
if (t_62) != 0 {
let mut t_63: Big;
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: Tstrata_types_Record;
t_63 = Big::S(1i64);
t_64 = __nm_bsub(x_18, t_63);
t_65 = __nm_bofu((((cp_19.len() as u64)) as u128));
if (((__nm_blt(t_64.clone(), Big::S(0i64))) | (__nm_ble(t_65, t_64.clone())))) != 0 {
__nm_fail("strata.kernel.segments.preview", &*{"array: out of bounds"});
} else {
}
t_66 = {cp_19}[__nm_ix(((__nm_btos(t_64)) as u64))].clone();
r_67 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_66.f_0)) };
} else {
r_67 = __nm_c0dea5eb309ec0d97();
}
t_68 = Tstd_Tuple2_2e484fb6 { f_0: t_61, f_1: r_67 };
r_70 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C0(t_68)) };
}
__nm_Tstrata_types_Result_957c1b66::C1(__f0) => {
let mut v_69: Tstrata_types_DomainError;
v_69 = __f0;
r_70 = Tstrata_types_Result_81a8c75d { v: Arc::new(__nm_Tstrata_types_Result_81a8c75d::C1(v_69)) };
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
return r_71;
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>>) };
}

fn k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91, k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91__nm_init)) }

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_0(mut cp_27: Tstrata_types_TenantSchema, mut a0: Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; let __c1 = cp_27; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_principal_field_p_ce588556_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_principal_field_p_ce588556_l_1(mut cp_2: Tstrata_types_ObjectTypeId, mut cp_3: Tstrata_types_TenantSchema, mut a0: Tstrata_types_FieldId) -> Arc<Vec<Arc<String>>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_5: Tstd_Option_c840c1c2;
let mut r_26: Arc<Vec<Arc<String>>>;
t_4 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_5 = k_std_map_get_72d7be2b_u(t_4, cp_3.f_1, cp_2.clone());
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<String>;
t_6 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
t_7 = __nm_cat(__nm_tfb432ed515d34abe(), &*{cp_2.f_0});
r_26 = { let mut __t = t_6; let __v = t_7; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_8: Tstrata_types_ObjectTypeDef;
let mut t_9: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut x_10: Tstd_Option_0e9265c3;
let mut r_25: Arc<Vec<Arc<String>>>;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
x_10 = k_std_map_get_57f6cd71_u(t_9, v_8.f_2, a0.clone());
{ let __nm_s = x_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
t_11 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
t_12 = __nm_cat(__nm_t65e27d27df0983a1(), &*{cp_2.f_0});
t_13 = __nm_cat(t_12, &*{"."});
t_14 = __nm_cat(t_13, &*{a0.f_0});
r_25 = { let mut __t = t_11; let __v = t_14; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_15: Tstrata_types_FieldDef;
let mut t_16: Tstrata_types_FieldType;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: u8;
let mut r_24: Arc<Vec<Arc<String>>>;
v_15 = __f0;
t_16 = __nm_c96f629b3518b08f7();
t_17 = k_strata_types_FieldType_eq_ed28b960_u(v_15.f_2, t_16);
t_18 = ((v_15.f_3) & (v_15.f_4));
t_19 = ((t_17) & (t_18));
if (t_19) != 0 {
r_24 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
} else {
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
t_20 = k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91();
t_21 = __nm_cat(cp_2.f_0, &*{"."});
t_22 = __nm_cat(t_21, &*{a0.f_0});
t_23 = __nm_cat(t_22, &*{" holds the principal of the person, so it must be a required unique string field (SEG-1548)"});
r_24 = { let mut __t = t_20; let __v = t_23; __nm_push("strata.kernel.segments.principal_field_problems", &mut __t, __v); __t };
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

pub fn k_strata_kernel_segments_reads_of_21f88d02(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Tstrata_kernel_segments_Reads { k_strata_kernel_segments_reads_of_21f88d02_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads>) };
}

pub fn k_strata_kernel_segments_reads_of_21f88d02_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_kernel_segments_Segment) -> Tstrata_kernel_segments_Reads {
let mut t_2: Tstrata_types_Result_971ee488;
let mut r_8: Tstrata_kernel_segments_Reads;
t_2 = k_strata_kernel_segments_analyze_3fa0f092_u(cp_1, a0.f_2, a0.f_3);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
let mut v_3: Tstrata_kernel_segments_Analysis;
v_3 = __f0;
r_8 = v_3.f_0;
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
let mut t_5: Tstd_Set_9f8c6afd;
let mut t_6: Tstd_Map_2a33b0c7;
let mut t_7: Big;
t_5 = k_std_set_empty_2e508217();
t_6 = k_std_map_empty_c321d8e6();
t_7 = Big::S(0i64);
r_8 = Tstrata_kernel_segments_Reads { f_0: t_5, f_1: 0u8, f_2: t_6, f_3: 0u8, f_4: 0u8, f_5: t_7 };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_State| -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> { k_strata_kernel_segments_record_needs_61eed0a7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>>) };
}

fn k_strata_kernel_segments_record_needs_61eed0a7_kd184039e__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Target>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_kd184039e() -> Arc<Vec<Tstrata_kernel_segments_Target>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_record_needs_61eed0a7_kd184039e, k_strata_kernel_segments_record_needs_61eed0a7_kd184039e__nm_init)) }

fn k_strata_kernel_segments_record_needs_61eed0a7_keec233f5__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_keec233f5() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_record_needs_61eed0a7_keec233f5, k_strata_kernel_segments_record_needs_61eed0a7_keec233f5__nm_init)) }

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_0(mut cp_19: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_State) -> Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_types_Record>>| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_segments_record_needs_61eed0a7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

pub fn k_strata_kernel_segments_record_needs_61eed0a7_l_1(mut cp_3: Tstrata_kernel_segments_Segment, mut cp_5: Tstrata_types_State, mut a0: Arc<Vec<Tstrata_types_Record>>) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut t_2: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_4: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_6: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_7: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_9: u64;
let mut t_10: u64;
t_2 = k_strata_kernel_segments_record_needs_61eed0a7_keec233f5();
t_4 = { let mut __t = t_2; let __v = cp_3.clone(); __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
t_6 = k_strata_kernel_segments_record_needs_61eed0a7_kd184039e();
t_7 = t_6;
t_9 = 0u64;
t_10 = (a0.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.segments.record_needs");
let mut t_8: Tstrata_types_Record;
let mut t_12: Tstd_Option_1e1b3699;
let mut r_18: Arc<Vec<Tstrata_kernel_segments_Target>>;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = a0[__nm_ix(t_9)].clone();
t_12 = k_strata_kernel_segments_person_of_a0ed6d69_u(t_8.clone(), cp_3.f_9.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_18 = t_7;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_13: Tstrata_types_PrincipalId;
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_15: Tstrata_kernel_segments_Locate;
let mut t_16: Tstrata_kernel_segments_Target;
let mut t_17: Arc<Vec<Tstrata_kernel_segments_Target>>;
v_13 = __f0;
t_14 = k_strata_kernel_segments_record_needs_61eed0a7_kd184039e();
t_15 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_8.f_0)) };
t_16 = Tstrata_kernel_segments_Target { f_0: cp_3.f_0.clone(), f_1: v_13, f_2: t_15 };
t_17 = { let mut __t = t_14; let __v = t_16; __nm_push("strata.kernel.segments.record_needs", &mut __t, __v); __t };
r_18 = k_std_array_concat_85ba4464_u(t_7, t_17);
}
_ => {
__nm_trap();
}
}
}
t_7 = r_18;
t_9 = (t_9).wrapping_add(1u64);
}
return k_strata_kernel_segments_needs_for_3c15394f_u(t_4, cp_5, t_7);
}

pub fn k_strata_kernel_segments_remove_68458c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> { k_strata_kernel_segments_remove_68458c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>>) };
}

fn k_strata_kernel_segments_remove_68458c0f_k08d892ad__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k08d892ad() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k08d892ad, k_strata_kernel_segments_remove_68458c0f_k08d892ad__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_k1188b926__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k1188b926() -> Arc<Vec<Tstrata_types_SegmentId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k1188b926, k_strata_kernel_segments_remove_68458c0f_k1188b926__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_k16161451__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k16161451() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k16161451, k_strata_kernel_segments_remove_68458c0f_k16161451__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_k526fc211__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k526fc211() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k526fc211, k_strata_kernel_segments_remove_68458c0f_k526fc211__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_k609ad3f1__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k609ad3f1() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k609ad3f1, k_strata_kernel_segments_remove_68458c0f_k609ad3f1__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_k64291a68__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k64291a68() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k64291a68, k_strata_kernel_segments_remove_68458c0f_k64291a68__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_k755713aa__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_k755713aa() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_k755713aa, k_strata_kernel_segments_remove_68458c0f_k755713aa__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_ka9807dc5__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_ka9807dc5() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_ka9807dc5, k_strata_kernel_segments_remove_68458c0f_ka9807dc5__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_kf5f4638a__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_kf5f4638a() -> Arc<Vec<Tstrata_types_PrincipalId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_kf5f4638a, k_strata_kernel_segments_remove_68458c0f_kf5f4638a__nm_init)) }

fn k_strata_kernel_segments_remove_68458c0f_kfd906361__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_remove_68458c0f_kfd906361() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_remove_68458c0f_kfd906361, k_strata_kernel_segments_remove_68458c0f_kfd906361__nm_init)) }

pub fn k_strata_kernel_segments_remove_68458c0f_l_0(mut cp_45: Tstrata_types_TenantState, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>> {
return { let __c0 = cp_45; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentId| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> { k_strata_kernel_segments_remove_68458c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_1(mut cp_43: Tstrata_types_TenantState, mut cp_44: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_SegmentId) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef> {
return { let __c0 = cp_43; let __c1 = cp_44; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_f114a8ef { k_strata_kernel_segments_remove_68458c0f_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef>) };
}

pub fn k_strata_kernel_segments_remove_68458c0f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_8: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_15: Tstrata_types_SegmentId, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_f114a8ef {
let mut t_4: Arc<String>;
let mut t_5: Arc<Vec<Tstrata_types_Check>>;
let mut t_6: Tstd_Tuple2_4e3a805f;
let mut r_42: Tstrata_types_Result_f114a8ef;
t_4 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_5 = k_strata_kernel_segments_remove_68458c0f_ka9807dc5();
t_6 = k_strata_kernel_segments_require_capabilit_8ed3c02f_u(cp_3, a0.f_1, t_4, t_5);
{ let __nm_s = t_6.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf6b37d9::C0(__f0) => {
let mut t_9: Tstd_Option_156801cc;
let mut t_10: Tstd_Option_156801cc;
let mut t_12: u64;
let mut t_13: u64;
let mut r_40: Tstrata_types_Result_f114a8ef;
t_9 = __nm_c0b418dca518a5a36();
t_10 = t_9;
t_12 = 0u64;
t_13 = (cp_8.len() as u64);
'l_L_14: loop {
__nm_tick("strata.kernel.segments.remove");
let mut t_11: Tstrata_kernel_segments_Segment;
let mut r_19: Tstd_Option_156801cc;
if ((((t_12) >= (t_13)) as u8)) != 0 {
break 'l_L_14;
} else {
}
t_11 = cp_8[__nm_ix(t_12)].clone();
{ let __nm_s = t_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_16: u8;
let mut r_17: Tstd_Option_156801cc;
t_16 = k_strata_types_SegmentId_eq_70eafeff_u(t_11.f_0.clone(), cp_15.clone());
if (t_16) != 0 {
r_17 = Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C1(t_11)) };
} else {
r_17 = __nm_c0b418dca518a5a36();
}
r_19 = r_17;
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
r_19 = t_10;
}
_ => {
__nm_trap();
}
}
}
t_10 = r_19;
t_12 = (t_12).wrapping_add(1u64);
}
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_156801cc::C0 => {
let mut t_20: Tstrata_types_ErrorKind;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_DomainError;
t_20 = __nm_c97035f51633705e8();
t_21 = cp_15.f_0.f_0;
t_22 = __nm_cat(__nm_te7b257e2d2649f3e(), &*{t_21});
t_23 = k_strata_kernel_intent_DomainError_new_996df661_u(t_20, t_22);
r_40 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(t_23)) };
}
__nm_Tstd_Option_156801cc::C1(__f0) => {
let mut v_24: Tstrata_kernel_segments_Segment;
let mut t_25: Tstd_Option_dc91a3d8;
let mut t_26: Tstd_Map_b7f1bec7;
let mut t_27: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_28: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_29: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_30: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_31: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_32: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_33: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_34: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_35: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_36: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_37: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_38: Tstd_Option_52fe3950;
let mut t_39: Tstrata_kernel_segments_SegmentWrite;
v_24 = __f0;
t_25 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_24.f_4)) };
t_26 = k_std_map_singleton_ba3275ef_u(cp_15.clone(), t_25);
t_27 = k_strata_kernel_segments_remove_68458c0f_k64291a68();
t_28 = k_strata_kernel_segments_remove_68458c0f_k526fc211();
t_29 = k_strata_kernel_segments_remove_68458c0f_k609ad3f1();
t_30 = k_strata_kernel_segments_remove_68458c0f_k1188b926();
t_31 = { let mut __t = t_30; let __v = cp_15; __nm_push("strata.kernel.segments.remove", &mut __t, __v); __t };
t_32 = k_strata_kernel_segments_remove_68458c0f_kfd906361();
t_33 = k_strata_kernel_segments_remove_68458c0f_k16161451();
t_34 = k_strata_kernel_segments_remove_68458c0f_k1188b926();
t_35 = k_strata_kernel_segments_remove_68458c0f_k08d892ad();
t_36 = k_strata_kernel_segments_remove_68458c0f_kf5f4638a();
t_37 = k_strata_kernel_segments_remove_68458c0f_k755713aa();
t_38 = __nm_c32259c4b779414b1();
t_39 = Tstrata_kernel_segments_SegmentWrite { f_0: t_26, f_1: t_27, f_2: t_28, f_3: t_29, f_4: t_31, f_5: t_32, f_6: t_33, f_7: t_34, f_8: t_35, f_9: t_36, f_10: t_37, f_11: t_38 };
r_40 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C0(t_39)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_40;
}
__nm_Tstrata_types_Result_bf6b37d9::C1(__f0) => {
let mut v_41: Tstrata_types_DomainError;
v_41 = __f0;
r_42 = Tstrata_types_Result_f114a8ef { v: Arc::new(__nm_Tstrata_types_Result_f114a8ef::C1(v_41)) };
}
_ => {
__nm_trap();
}
}
}
return r_42;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64(mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>>) };
}

fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597, k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597__nm_init)) }

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_0(mut cp_94: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_94; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<Vec<Arc<String>>> { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1(mut cp_2: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_9: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Arc<String>>> {
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_6: u64;
let mut t_7: u64;
t_3 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
t_4 = t_3;
t_6 = 0u64;
t_7 = (cp_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
let mut t_5: Tstrata_kernel_segments_Segment;
let mut t_10: Tstrata_kernel_segments_Reads;
let mut t_11: Arc<Vec<Tstd_Tuple2_b29f2922>>;
let mut t_12: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>;
let mut t_16: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_17: u64;
let mut t_18: u64;
let mut t_20: Tstd_Tuple2_8f02d251;
let mut t_21: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_22: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_24: u64;
let mut t_25: u64;
let mut t_35: Arc<Vec<Arc<String>>>;
let mut t_36: Arc<Vec<Arc<String>>>;
let mut t_38: u64;
let mut t_39: u64;
let mut x_74: Arc<Vec<Arc<String>>>;
let mut t_75: Big;
let mut t_76: Big;
let mut t_77: u8;
let mut r_93: Arc<Vec<Arc<String>>>;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = cp_2[__nm_ix(t_6)].clone();
t_10 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_9.clone(), t_5.clone());
t_11 = k_std_map_values_3b09f76e(t_10.f_2);
t_12 = k_std_set_elements_78e553b6(t_10.f_0);
t_15 = { let __c0 = t_5.f_2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_16 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_17 = 0u64;
t_18 = (t_12.len() as u64);
'l_L_19: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_17) >= (t_18)) as u8)) != 0 {
break 'l_L_19;
} else {
}
{ let __v = (&*(t_15.clone()))(t_12[__nm_ix(t_17)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_16, __v); }
t_17 = (t_17).wrapping_add(1u64);
}
t_20 = Tstd_Tuple2_8f02d251 { f_0: t_5.f_2.clone(), f_1: t_5.f_9.clone() };
t_21 = { let mut __t = t_16; let __v = t_20; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_11.len() as u64);
'l_L_26: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
let mut t_23: Tstd_Tuple2_b29f2922;
let mut t_27: Arc<Vec<Tstrata_types_FieldId>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>;
let mut t_31: Arc<Vec<Tstd_Tuple2_8f02d251>>;
let mut t_32: u64;
let mut t_33: u64;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_11[__nm_ix(t_24)].clone();
t_27 = k_std_set_elements_78e553b6(t_23.f_1);
t_30 = { let __c0 = t_23.f_0; (Arc::new(move |_a0: Tstrata_types_FieldId| -> Tstd_Tuple2_8f02d251 { k_strata_kernel_segments_schema_change_pro_41fe6d64_l_28(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251>) };
t_31 = Arc::new(Vec::<Tstd_Tuple2_8f02d251>::new());
t_32 = 0u64;
t_33 = (t_27.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
{ let __v = (&*(t_30.clone()))(t_27[__nm_ix(t_32)].clone()); __nm_push("strata.kernel.segments.schema_change_problems", &mut t_31, __v); }
t_32 = (t_32).wrapping_add(1u64);
}
t_22 = k_std_array_concat_b1c4d4b8_u(t_22, t_31);
t_24 = (t_24).wrapping_add(1u64);
}
t_35 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
t_36 = t_35;
t_38 = 0u64;
t_39 = (t_22.len() as u64);
'l_L_40: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
let mut t_37: Tstd_Tuple2_8f02d251;
let mut t_41: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_42: Tstd_Option_c840c1c2;
let mut r_45: Tstd_Option_0e9265c3;
let mut r_73: Arc<Vec<Arc<String>>>;
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = t_22[__nm_ix(t_38)].clone();
t_41 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_42 = k_std_map_get_72d7be2b_u(t_41, cp_9.f_1.clone(), t_37.f_0.clone());
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_45 = __nm_c40fe626116957586();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_43: Tstrata_types_ObjectTypeDef;
let mut t_44: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_45 = k_std_map_get_57f6cd71_u(t_44, v_43.f_2, t_37.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_73 = t_36;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_46: Tstrata_types_FieldDef;
v_46 = __f0;
r_73 = k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1_o0(a0.clone(), t_37, t_5.clone(), t_36, v_46);
}
_ => {
__nm_trap();
}
}
}
t_36 = r_73;
t_38 = (t_38).wrapping_add(1u64);
}
x_74 = t_36;
t_75 = __nm_bofu((((x_74.len() as u64)) as u128));
t_76 = Big::S(0i64);
t_77 = __nm_beq(t_75, t_76);
if (t_77) != 0 {
r_93 = k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1_o1(a0.clone(), t_5);
} else {
r_93 = x_74;
}
t_4 = k_std_array_concat_2da9cacc_u(t_4, r_93);
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_13(mut cp_14: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_14, f_1: a0 };
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1_o0(mut a0: Tstrata_types_TenantSchema, mut t_37: Tstd_Tuple2_8f02d251, mut t_5: Tstrata_kernel_segments_Segment, mut t_36: Arc<Vec<Arc<String>>>, mut v_46: Tstrata_types_FieldDef) -> Arc<Vec<Arc<String>>> {
let mut t_47: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_48: Tstd_Option_c840c1c2;
let mut r_51: Tstd_Option_0e9265c3;
let mut r_72: Arc<Vec<Arc<String>>>;
let mut r_73: Arc<Vec<Arc<String>>>;
t_47 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_48 = k_std_map_get_72d7be2b_u(t_47, a0.f_1, t_37.f_0.clone());
{ let __nm_s = t_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_51 = __nm_c40fe626116957586();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_49: Tstrata_types_ObjectTypeDef;
let mut t_50: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_49 = __f0;
t_50 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_51 = k_std_map_get_57f6cd71_u(t_50, v_49.f_2, t_37.f_1.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
t_52 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{t_5.f_1});
t_53 = __nm_cat(t_52, &*{" names "});
t_54 = t_37.f_0.f_0;
t_55 = __nm_cat(t_53, &*{t_54});
t_56 = __nm_cat(t_55, &*{"."});
t_57 = t_37.f_1.f_0;
t_58 = __nm_cat(t_56, &*{t_57});
t_59 = __nm_cat(t_58, &*{", which the change removes (SEG-006)"});
r_72 = { let mut __t = t_36; let __v = t_59; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_60: Tstrata_types_FieldDef;
let mut t_61: u8;
let mut t_62: u8;
let mut r_71: Arc<Vec<Arc<String>>>;
v_60 = __f0;
t_61 = k_strata_types_FieldType_eq_ed28b960_u(v_46.f_2, v_60.f_2);
t_62 = ((t_61) ^ (1u8));
if (t_62) != 0 {
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
t_63 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{t_5.f_1});
t_64 = __nm_cat(t_63, &*{" names "});
t_65 = t_37.f_0.f_0;
t_66 = __nm_cat(t_64, &*{t_65});
t_67 = __nm_cat(t_66, &*{"."});
t_68 = t_37.f_1.f_0;
t_69 = __nm_cat(t_67, &*{t_68});
t_70 = __nm_cat(t_69, &*{", which the change retypes (SEG-006)"});
r_71 = { let mut __t = t_36; let __v = t_70; __nm_push("strata.kernel.segments.schema_change_problems", &mut __t, __v); __t };
} else {
r_71 = t_36;
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
return r_73;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_1_o1(mut a0: Tstrata_types_TenantSchema, mut t_5: Tstrata_kernel_segments_Segment) -> Arc<Vec<Arc<String>>> {
let mut t_78: Tstrata_types_Result_971ee488;
let mut r_91: Arc<Vec<Arc<String>>>;
let mut t_92: Arc<Vec<Arc<String>>>;
let mut r_93: Arc<Vec<Arc<String>>>;
t_78 = k_strata_kernel_segments_analyze_3fa0f092_u(a0.clone(), t_5.f_2.clone(), t_5.f_3);
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_971ee488::C0(__f0) => {
r_91 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
}
__nm_Tstrata_types_Result_971ee488::C1(__f0) => {
let mut v_80: Arc<Vec<Arc<String>>>;
let mut t_81: Arc<Vec<Arc<String>>>;
let mut t_82: Arc<Vec<Arc<String>>>;
let mut t_84: u64;
let mut t_85: u64;
v_80 = __f0;
t_81 = k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597();
t_82 = t_81;
t_84 = 0u64;
t_85 = (v_80.len() as u64);
'l_L_86: loop {
__nm_tick("strata.kernel.segments.schema_change_problems");
let mut t_83: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
if ((((t_84) >= (t_85)) as u8)) != 0 {
break 'l_L_86;
} else {
}
t_83 = v_80[__nm_ix(t_84)].clone();
t_87 = __nm_cat(__nm_t1c3c8f40de219f9f(), &*{t_5.f_1.clone()});
t_88 = __nm_cat(t_87, &*{": "});
t_89 = __nm_cat(t_88, &*{t_83});
t_90 = __nm_cat(t_89, &*{" (SEG-006)"});
{ let __v = t_90; __nm_push("strata.kernel.segments.schema_change_problems", &mut t_82, __v); }
t_84 = (t_84).wrapping_add(1u64);
}
r_91 = t_82;
}
_ => {
__nm_trap();
}
}
}
t_92 = k_strata_kernel_segments_principal_field_p_ce588556_u(a0, t_5.f_2, t_5.f_9);
r_93 = k_std_array_concat_2da9cacc_u(r_91, t_92);
return r_93;
}

pub fn k_strata_kernel_segments_schema_change_pro_41fe6d64_l_28(mut cp_29: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_FieldId) -> Tstd_Tuple2_8f02d251 {
return Tstd_Tuple2_8f02d251 { f_0: cp_29, f_1: a0 };
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_kernel_segments_SegmentWrite { k_strata_kernel_segments_skip_refresh_01351cbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite>) };
}

fn k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8__nm_init() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_BatchChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8() -> Arc<Vec<Tstrata_kernel_segments_BatchChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8, k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac__nm_init() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
return Arc::new(Vec::<Tstrata_kernel_segments_SegmentEvent>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac() -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac, k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Segment>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Segment>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1() -> Arc<Vec<Tstrata_kernel_segments_Segment>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1, k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2__nm_init() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_WakeChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2() -> Arc<Vec<Tstrata_kernel_segments_WakeChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2, k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k83287101__nm_init() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> {
return Arc::new(Vec::<Tstrata_kernel_segments_MembershipChange>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k83287101() -> Arc<Vec<Tstrata_kernel_segments_MembershipChange>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k83287101, k_strata_kernel_segments_skip_refresh_01351cbc_k83287101__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2__nm_init() -> Arc<Vec<Tstrata_types_PrincipalId>> {
return Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2() -> Arc<Vec<Tstrata_types_PrincipalId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2, k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1__nm_init() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> {
return Arc::new(Vec::<Tstd_Tuple2_34d9bee5>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1() -> Arc<Vec<Tstd_Tuple2_34d9bee5>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1, k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02__nm_init() -> Arc<Vec<Tstrata_types_SegmentId>> {
return Arc::new(Vec::<Tstrata_types_SegmentId>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02() -> Arc<Vec<Tstrata_types_SegmentId>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02, k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02__nm_init)) }

fn k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Seen>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Seen>::new());
}

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71() -> Arc<Vec<Tstrata_kernel_segments_Seen>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71, k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71__nm_init)) }

pub fn k_strata_kernel_segments_skip_refresh_01351cbc_l_0(mut cp_1: Tstrata_kernel_segments_Segment, mut a0: Tstrata_types_Timestamp) -> Tstrata_kernel_segments_SegmentWrite {
let mut t_2: Tstd_Map_b7f1bec7;
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Seen>>;
let mut t_4: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_5: Arc<Vec<Tstrata_kernel_segments_Segment>>;
let mut t_6: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_7: Arc<Vec<Tstrata_kernel_segments_MembershipChange>>;
let mut t_8: Arc<Vec<Tstrata_kernel_segments_WakeChange>>;
let mut t_9: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_10: Arc<Vec<Tstrata_kernel_segments_BatchChange>>;
let mut t_11: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_12: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_13: Tstd_Tuple2_34d9bee5;
let mut t_14: Arc<Vec<Tstd_Tuple2_34d9bee5>>;
let mut t_15: Tstd_Option_52fe3950;
t_2 = k_std_map_empty_07528fba();
t_3 = k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71();
t_4 = k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac();
t_5 = k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1();
t_6 = k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02();
t_7 = k_strata_kernel_segments_skip_refresh_01351cbc_k83287101();
t_8 = k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2();
t_9 = k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02();
t_10 = k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8();
t_11 = k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2();
t_12 = k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1();
t_13 = Tstd_Tuple2_34d9bee5 { f_0: cp_1.f_0, f_1: a0 };
t_14 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.segments.skip_refresh", &mut __t, __v); __t };
t_15 = __nm_c32259c4b779414b1();
return Tstrata_kernel_segments_SegmentWrite { f_0: t_2, f_1: t_3, f_2: t_4, f_3: t_5, f_4: t_6, f_5: t_7, f_6: t_8, f_7: t_9, f_8: t_10, f_9: t_11, f_10: t_14, f_11: t_15 };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc(mut a0: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> { k_strata_kernel_segments_stamp_cc652fbc_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>) };
}

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_0(mut cp_1: Arc<Vec<Tstrata_types_SegmentMembershipEvent>>, mut a0: Tstrata_types_Context) -> Arc<Vec<Tstrata_kernel_segments_SegmentEvent>> {
let mut t_7: Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>;
let mut t_8: Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>;
let mut t_9: u64;
let mut t_10: u64;
t_7 = { let __c0 = a0.f_0; let __c1 = a0.f_3; let __c2 = a0.f_1; let __c3 = a0.f_4; (Arc::new(move |_a0: Tstrata_types_SegmentMembershipEvent| -> Tstrata_kernel_segments_SegmentEvent { k_strata_kernel_segments_stamp_cc652fbc_l_2(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent>) };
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

pub fn k_strata_kernel_segments_stamp_cc652fbc_l_2(mut cp_3: Tstrata_types_TenantId, mut cp_4: Tstrata_types_Timestamp, mut cp_5: Tstrata_types_Principal, mut cp_6: Arc<String>, mut a0: Tstrata_types_SegmentMembershipEvent) -> Tstrata_kernel_segments_SegmentEvent {
return Tstrata_kernel_segments_SegmentEvent { f_0: cp_3, f_1: cp_4, f_2: cp_5, f_3: cp_6, f_4: a0 };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833(mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Batch>>| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> { k_strata_kernel_segments_start_refresh_5da8e833_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_0(mut cp_21: Tstrata_kernel_segments_Segment, mut a0: Arc<Vec<Tstrata_kernel_segments_Batch>>) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8> {
return { let __c0 = cp_21; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Option_c96297e8 { k_strata_kernel_segments_start_refresh_5da8e833_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Option_c96297e8>) };
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_1(mut cp_2: Tstrata_kernel_segments_Segment, mut cp_13: Arc<Vec<Tstrata_kernel_segments_Batch>>, mut a0: Tstrata_types_Timestamp) -> Tstd_Option_c96297e8 {
let mut t_3: u8;
let mut r_20: Tstd_Option_c96297e8;
t_3 = ((cp_2.f_5) ^ (1u8));
if (t_3) != 0 {
r_20 = __nm_c88beddbe8b98bf5e();
} else {
let mut t_12: Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>;
let mut x_14: u8;
let mut r_19: Tstd_Option_c96297e8;
t_12 = { let __c0 = cp_2.f_0.clone(); let __c1 = cp_2.f_4.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Batch| -> u8 { k_strata_kernel_segments_start_refresh_5da8e833_l_4(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Batch) -> u8>) };
x_14 = k_std_array_any_a50ee0a0_u(t_12, cp_13);
if (x_14) != 0 {
r_19 = __nm_c88beddbe8b98bf5e();
} else {
let mut r_15: Tstrata_kernel_segments_BatchScope;
let mut t_16: Tstd_Option_9c2dd50d;
let mut t_17: Tstrata_types_SegmentReason;
let mut t_18: Tstrata_kernel_segments_Batch;
if (cp_2.f_6) != 0 {
r_15 = __nm_c3a200ee3b5f2ff79();
} else {
r_15 = __nm_caef44d0f6b8c03c3();
}
t_16 = __nm_c0dea5eb309ec0d97();
t_17 = __nm_c303f021520f9ea7d();
t_18 = Tstrata_kernel_segments_Batch { f_0: cp_2.f_0, f_1: r_15, f_2: cp_2.f_4, f_3: t_16, f_4: t_17, f_5: 0u64, f_6: a0 };
r_19 = Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C1(t_18)) };
}
r_20 = r_19;
}
return r_20;
}

pub fn k_strata_kernel_segments_start_refresh_5da8e833_l_4(mut cp_5: Tstrata_types_SegmentId, mut cp_7: u64, mut a0: Tstrata_kernel_segments_Batch) -> u8 {
let mut t_6: u8;
let mut t_8: u8;
let mut t_9: u8;
let mut t_10: Tstrata_kernel_segments_BatchScope;
let mut t_11: u8;
t_6 = k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_5);
t_8 = (((a0.f_2) == (cp_7)) as u8);
t_9 = ((t_6) & (t_8));
t_10 = __nm_caef44d0f6b8c03c3();
t_11 = k_strata_kernel_segments_BatchScope_eq_7e0c34a9_u(a0.f_1, t_10);
return ((t_9) & (t_11));
}

pub fn k_strata_kernel_segments_suspended_c659b527(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> u8 { k_strata_kernel_segments_suspended_c659b527_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> u8>) };
}

pub fn k_strata_kernel_segments_suspended_c659b527_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_kernel_segments_Segment) -> u8 {
let mut r_14: u8;
{ let __nm_s = a0.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
let mut x_3: Tstrata_kernel_segments_Reads;
let mut t_4: Tstrata_types_Principal;
let mut t_5: Arc<String>;
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: Tstrata_types_Principal;
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: u8;
let mut t_13: u8;
v_1 = __f0.clone();
x_3 = k_strata_kernel_segments_reads_of_21f88d02_u(cp_2.f_5.clone(), a0.clone());
t_4 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_1.clone())) };
t_5 = k_strata_kernel_segments_SEGMENTS_DEFINE_09d43bd8(0u8);
t_6 = k_strata_kernel_segments_holds_capability_2de2fb15_u(cp_2.clone(), t_4, t_5);
t_7 = ((t_6) ^ (1u8));
t_8 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_1)) };
t_9 = k_strata_kernel_segments_definer_problems_777608ef_u(cp_2, t_8, a0.f_2, a0.f_9, x_3);
t_10 = __nm_bofu(((({t_9}.len() as u64)) as u128));
t_11 = Big::S(0i64);
t_12 = __nm_beq(t_10, t_11);
t_13 = ((t_12) ^ (1u8));
r_14 = ((t_7) | (t_13));
}
_ => {
__nm_trap();
}
}
}
return r_14;
}

pub fn k_strata_kernel_segments_targets_99f1badf(mut a0: Tstrata_kernel_segments_ChangePlan) -> Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<Vec<Tstrata_kernel_segments_Segment>>| -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> { k_strata_kernel_segments_targets_99f1badf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>>) };
}

fn k_strata_kernel_segments_targets_99f1badf_k4b77520a__nm_init() -> Tstd_Tuple2_9fae6ad9 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Batch>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Target>::new());
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
return Tstd_Tuple2_9fae6ad9 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_segments_targets_99f1badf_k4b77520a() -> Tstd_Tuple2_9fae6ad9 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_targets_99f1badf_k4b77520a, k_strata_kernel_segments_targets_99f1badf_k4b77520a__nm_init)) }

fn k_strata_kernel_segments_targets_99f1badf_k950ebdc1__nm_init() -> Arc<Vec<Tstrata_kernel_segments_Batch>> {
return Arc::new(Vec::<Tstrata_kernel_segments_Batch>::new());
}

pub fn k_strata_kernel_segments_targets_99f1badf_k950ebdc1() -> Arc<Vec<Tstrata_kernel_segments_Batch>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_segments_targets_99f1badf_k950ebdc1, k_strata_kernel_segments_targets_99f1badf_k950ebdc1__nm_init)) }

pub fn k_strata_kernel_segments_targets_99f1badf_l_0(mut cp_110: Tstrata_kernel_segments_ChangePlan, mut a0: Arc<Vec<Tstrata_kernel_segments_Segment>>) -> Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>> {
return { let __c0 = cp_110; let __c1 = a0; (Arc::new(move |_a0: Arc<Vec<Tstd_Tuple2_9c80922e>>| -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> { k_strata_kernel_segments_targets_99f1badf_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_1(mut cp_108: Tstrata_kernel_segments_ChangePlan, mut cp_109: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut a0: Arc<Vec<Tstd_Tuple2_9c80922e>>) -> Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>> {
return { let __c0 = cp_108; let __c1 = cp_109; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_3aa39e81| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> { k_strata_kernel_segments_targets_99f1badf_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_13(mut cp_14: Tstrata_types_SegmentId, mut a0: Tstrata_kernel_segments_Target) -> u8 {
return k_strata_types_SegmentId_eq_70eafeff_u(a0.f_0, cp_14);
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_2(mut cp_105: Tstrata_kernel_segments_ChangePlan, mut cp_106: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_107: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut a0: Tstd_Map_3aa39e81) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>> {
return { let __c0 = cp_105; let __c1 = cp_106; let __c2 = cp_107; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> { k_strata_kernel_segments_targets_99f1badf_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_3(mut cp_101: Tstrata_kernel_segments_ChangePlan, mut cp_102: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_103: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_104: Tstd_Map_3aa39e81, mut a0: u64) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9> {
return { let __c0 = cp_101; let __c1 = cp_102; let __c2 = a0; let __c3 = cp_103; let __c4 = cp_104; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstd_Tuple2_9fae6ad9 { k_strata_kernel_segments_targets_99f1badf_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9>) };
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_34(mut a0: Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId {
return a0.f_1;
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4(mut cp_5: Tstrata_kernel_segments_ChangePlan, mut cp_6: Arc<Vec<Tstrata_kernel_segments_Segment>>, mut cp_29: u64, mut cp_44: Arc<Vec<Tstd_Tuple2_9c80922e>>, mut cp_73: Tstd_Map_3aa39e81, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple2_9fae6ad9 {
let mut t_7: Tstd_Tuple2_9fae6ad9;
let mut t_8: Tstd_Tuple2_9fae6ad9;
let mut t_10: u64;
let mut t_11: u64;
t_7 = k_strata_kernel_segments_targets_99f1badf_k4b77520a();
t_8 = t_7;
t_10 = 0u64;
t_11 = (cp_6.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.segments.targets");
let mut t_9: Tstrata_kernel_segments_Segment;
let mut t_15: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>;
let mut x_16: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut t_17: Big;
let mut t_18: Big;
let mut x_19: u8;
let mut r_23: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut x_24: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut r_31: Arc<Vec<Tstrata_kernel_segments_Batch>>;
let mut x_32: Arc<Vec<Tstrata_kernel_segments_Batch>>;
let mut t_33: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_35: Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>;
let mut t_36: Arc<Vec<Tstrata_types_PrincipalId>>;
let mut t_37: u64;
let mut t_38: u64;
let mut x_40: Tstd_Set_129b97bf;
let mut x_41: Arc<Vec<Tstrata_kernel_segments_Target>>;
let mut x_42: Arc<Vec<Tstrata_kernel_segments_Batch>>;
let mut x_43: Tstd_Tuple3_ac63af33;
let mut t_45: Tstd_Tuple3_ac63af33;
let mut t_47: u64;
let mut t_48: u64;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = cp_6[__nm_ix(t_10)].clone();
t_15 = { let __c0 = t_9.f_0.clone(); (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> u8 { k_strata_kernel_segments_targets_99f1badf_l_13(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> u8>) };
x_16 = k_std_array_filter_95bb7281_u(t_15, cp_5.f_0.clone());
t_17 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_18 = __nm_bofu((((x_16.len() as u64)) as u128));
x_19 = __nm_blt(t_17, t_18);
if (x_19) != 0 {
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
t_20 = Big::S(0i64);
t_21 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_22 = __nm_bofu((((x_16.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_20.clone()), t_21.clone())))))))) != 0 {
__nm_fail("strata.kernel.segments.targets", &*{"array: out of bounds"});
} else {
}
r_23 = __nm_arr_slice("strata.kernel.segments.targets", x_16, ((__nm_btos(t_20)) as u64), ((__nm_btos(t_21)) as u64));
} else {
r_23 = x_16;
}
x_24 = r_23;
if (x_19) != 0 {
let mut t_25: Arc<Vec<Tstrata_kernel_segments_Batch>>;
let mut t_26: Tstrata_kernel_segments_BatchScope;
let mut t_27: Tstd_Option_9c2dd50d;
let mut t_28: Tstrata_types_SegmentReason;
let mut t_30: Tstrata_kernel_segments_Batch;
t_25 = k_strata_kernel_segments_targets_99f1badf_k950ebdc1();
t_26 = __nm_caef44d0f6b8c03c3();
t_27 = __nm_c0dea5eb309ec0d97();
t_28 = __nm_c41e15088c5fb4105();
t_30 = Tstrata_kernel_segments_Batch { f_0: t_9.f_0.clone(), f_1: t_26, f_2: t_9.f_4.clone(), f_3: t_27, f_4: t_28, f_5: cp_29, f_6: a0.clone() };
r_31 = { let mut __t = t_25; let __v = t_30; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_31 = k_strata_kernel_segments_targets_99f1badf_k950ebdc1();
}
x_32 = r_31;
t_33 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_kernel_segments_Target| -> Tstrata_types_PrincipalId { k_strata_kernel_segments_targets_99f1badf_l_34(_a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Target) -> Tstrata_types_PrincipalId>) };
t_36 = Arc::new(Vec::<Tstrata_types_PrincipalId>::new());
t_37 = 0u64;
t_38 = (x_24.len() as u64);
'l_L_39: loop {
__nm_tick("strata.kernel.segments.targets");
if ((((t_37) >= (t_38)) as u8)) != 0 {
break 'l_L_39;
} else {
}
{ let __v = (&*(t_35.clone()))(x_24[__nm_ix(t_37)].clone()); __nm_push("strata.kernel.segments.targets", &mut t_36, __v); }
t_37 = (t_37).wrapping_add(1u64);
}
x_40 = k_std_set_of_array_c128c3e2_u(t_33, t_36);
x_41 = k_std_array_concat_85ba4464_u(t_8.f_0, x_24);
x_42 = k_std_array_concat_27633ede_u(t_8.f_1, x_32);
x_43 = Tstd_Tuple3_ac63af33 { f_0: x_40, f_1: x_41, f_2: x_42 };
t_45 = x_43;
t_47 = 0u64;
t_48 = (cp_44.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.segments.targets");
let mut t_46: Tstd_Tuple2_9c80922e;
let mut t_50: Tstrata_types_SegmentId;
let mut t_51: u8;
let mut r_100: Tstd_Tuple3_ac63af33;
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = cp_44[__nm_ix(t_47)].clone();
t_50 = t_46.f_0.f_0.clone();
t_51 = k_strata_types_SegmentId_eq_70eafeff_u(t_50, t_9.f_0.clone());
if (t_51) != 0 {
r_100 = k_strata_kernel_segments_targets_99f1badf_l_4_o0(t_45, t_46, cp_73.clone(), t_9.clone(), cp_29, a0.clone());
} else {
r_100 = t_45;
}
t_45 = r_100;
t_47 = (t_47).wrapping_add(1u64);
}
t_8 = Tstd_Tuple2_9fae6ad9 { f_0: t_45.f_1, f_1: t_45.f_2 };
t_10 = (t_10).wrapping_add(1u64);
}
return t_8;
}

pub fn k_strata_kernel_segments_targets_99f1badf_l_4_o0(mut t_45: Tstd_Tuple3_ac63af33, mut t_46: Tstd_Tuple2_9c80922e, mut cp_73: Tstd_Map_3aa39e81, mut t_9: Tstrata_kernel_segments_Segment, mut cp_29: u64, mut a0: Tstrata_types_Timestamp) -> Tstd_Tuple3_ac63af33 {
let mut t_52: Tstd_Option_9c2dd50d;
let mut t_53: Big;
let mut t_54: Tstd_Tuple5_6d2c9438;
let mut t_55: Tstd_Tuple5_6d2c9438;
let mut t_57: u64;
let mut t_58: u64;
let mut x_93: Tstd_Tuple5_6d2c9438;
let mut r_99: Arc<Vec<Tstrata_kernel_segments_Batch>>;
let mut r_100: Tstd_Tuple3_ac63af33;
t_52 = __nm_c0dea5eb309ec0d97();
t_53 = Big::S(0i64);
t_54 = Tstd_Tuple5_6d2c9438 { f_0: t_45.f_0, f_1: t_45.f_1, f_2: t_52, f_3: 0u8, f_4: t_53 };
t_55 = t_54;
t_57 = 0u64;
t_58 = (t_46.f_1.len() as u64);
'l_L_59: loop {
__nm_tick("strata.kernel.segments.targets");
let mut t_56: Tstrata_types_Record;
let mut r_92: Tstd_Tuple5_6d2c9438;
if ((((t_57) >= (t_58)) as u8)) != 0 {
break 'l_L_59;
} else {
}
t_56 = t_46.f_1[__nm_ix(t_57)].clone();
if (t_55.f_3.clone()) != 0 {
r_92 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_55.f_2, f_3: t_55.f_3, f_4: t_55.f_4 };
} else {
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: u8;
let mut t_63: Big;
let mut t_64: u8;
let mut t_65: u8;
let mut r_91: Tstd_Tuple5_6d2c9438;
t_60 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_61 = k_std_set_size_fe7323d7(t_55.f_0.clone());
t_62 = __nm_ble(t_60, t_61);
t_63 = k_strata_kernel_segments_BATCH_6cf76940(0u8);
t_64 = __nm_ble(t_63, t_55.f_4.clone());
t_65 = ((t_62) | (t_64));
if (t_65) != 0 {
r_91 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: t_55.f_2, f_3: 1u8, f_4: t_55.f_4 };
} else {
let mut x_66: Tstd_Option_9c2dd50d;
let mut t_67: Big;
let mut x_68: Big;
let mut t_69: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_70: Arc<dyn Fn(Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>>;
let mut t_71: Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>;
let mut t_72: Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Arc<dyn Fn(Tstd_Tuple2_da862ef4) -> Tstd_Ordering>>;
let mut t_74: Tstd_Tuple2_da862ef4;
let mut t_75: Tstd_Option_f50695c4;
let mut r_77: Tstd_Option_f8e46209;
let mut r_90: Tstd_Tuple5_6d2c9438;
x_66 = Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C1(t_56.f_0.clone())) };
t_67 = Big::S(1i64);
x_68 = __nm_badd(t_55.f_4, t_67);
t_69 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_70 = k_std_Tuple2_cmp_5f72b2af(t_69);
t_71 = { (Arc::new(move |_a0: Tstrata_types_RecordId| -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering> { k_strata_types_RecordId_cmp_56318dd7(_a0) }) as Arc<dyn Fn(Tstrata_types_RecordId) -> Arc<dyn Fn(Tstrata_types_RecordId) -> Tstd_Ordering>>) };
t_72 = (&*(t_70))(t_71);
t_74 = Tstd_Tuple2_da862ef4 { f_0: t_56.f_1.clone(), f_1: t_56.f_0.clone() };
t_75 = k_std_map_get_b9492ba8_u(t_72, cp_73.clone(), t_74);
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f50695c4::C0 => {
r_77 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C1(t_56.clone())) };
}
__nm_Tstd_Option_f50695c4::C1(__f0) => {
let mut v_76: Tstd_Option_f8e46209;
v_76 = __f0;
r_77 = v_76;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_90 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: x_66, f_3: 0u8, f_4: x_68 };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_78: Tstrata_types_Record;
let mut t_79: Tstd_Option_1e1b3699;
let mut r_89: Tstd_Tuple5_6d2c9438;
v_78 = __f0;
t_79 = k_strata_kernel_segments_person_of_a0ed6d69_u(v_78, t_9.f_9.clone());
{ let __nm_s = t_79;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_89 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: x_66, f_3: 0u8, f_4: x_68 };
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_80: Tstrata_types_PrincipalId;
let mut t_81: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_82: u8;
let mut r_88: Tstd_Tuple5_6d2c9438;
v_80 = __f0;
t_81 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_82 = k_std_set_has_f7dc0dff_u(t_81, t_55.f_0.clone(), v_80.clone());
if (t_82) != 0 {
r_88 = Tstd_Tuple5_6d2c9438 { f_0: t_55.f_0, f_1: t_55.f_1, f_2: x_66, f_3: 0u8, f_4: x_68 };
} else {
let mut t_83: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_84: Tstd_Set_129b97bf;
let mut t_85: Tstrata_kernel_segments_Locate;
let mut t_86: Tstrata_kernel_segments_Target;
let mut t_87: Arc<Vec<Tstrata_kernel_segments_Target>>;
t_83 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_84 = k_std_set_insert_76d61f50_u(t_83, t_55.f_0, v_80.clone());
t_85 = Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C0(t_56.f_0)) };
t_86 = Tstrata_kernel_segments_Target { f_0: t_9.f_0.clone(), f_1: v_80, f_2: t_85 };
t_87 = { let mut __t = t_55.f_1; let __v = t_86; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
r_88 = Tstd_Tuple5_6d2c9438 { f_0: t_84, f_1: t_87, f_2: x_66, f_3: 0u8, f_4: x_68 };
}
r_89 = r_88;
}
_ => {
__nm_trap();
}
}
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
r_92 = r_91;
}
t_55 = r_92;
t_57 = (t_57).wrapping_add(1u64);
}
x_93 = t_55;
if (x_93.f_3) != 0 {
let mut t_94: Tstrata_types_FieldId;
let mut t_95: Tstrata_types_RecordId;
let mut t_96: Tstrata_kernel_segments_BatchScope;
let mut t_97: Tstrata_types_SegmentReason;
let mut t_98: Tstrata_kernel_segments_Batch;
t_94 = t_46.f_0.f_2.clone();
t_95 = t_46.f_0.f_3;
t_96 = Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C1(t_94, t_95)) };
t_97 = __nm_c41e15088c5fb4105();
t_98 = Tstrata_kernel_segments_Batch { f_0: t_9.f_0, f_1: t_96, f_2: t_9.f_4, f_3: x_93.f_2, f_4: t_97, f_5: cp_29, f_6: a0 };
r_99 = { let mut __t = t_45.f_2; let __v = t_98; __nm_push("strata.kernel.segments.targets", &mut __t, __v); __t };
} else {
r_99 = t_45.f_2;
}
r_100 = Tstd_Tuple3_ac63af33 { f_0: x_93.f_0, f_1: x_93.f_1, f_2: r_99 };
return r_100;
}

pub fn k_strata_kernel_segments_test_predicate_29f63135(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> { k_strata_kernel_segments_test_predicate_29f63135_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_0(mut cp_57: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>> {
return { let __c0 = cp_57; let __c1 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> { k_strata_kernel_segments_test_predicate_29f63135_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_1(mut cp_55: Tstrata_types_State, mut cp_56: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>> {
return { let __c0 = cp_55; let __c1 = a0; let __c2 = cp_56; (Arc::new(move |_a0: Tstrata_kernel_segments_Reads| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> { k_strata_kernel_segments_test_predicate_29f63135_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_2(mut cp_52: Tstrata_types_State, mut cp_53: Tstrata_kernel_segments_Segment, mut cp_54: Tstrata_types_Principal, mut a0: Tstrata_kernel_segments_Reads) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>> {
return { let __c0 = cp_52; let __c1 = cp_53; let __c2 = cp_54; let __c3 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> { k_strata_kernel_segments_test_predicate_29f63135_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_3(mut cp_48: Tstrata_types_State, mut cp_49: Tstrata_kernel_segments_Segment, mut cp_50: Tstrata_types_Principal, mut cp_51: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c> {
return { let __c0 = cp_48; let __c1 = cp_49; let __c2 = a0; let __c3 = cp_50; let __c4 = cp_51; (Arc::new(move |_a0: Tstrata_types_Timestamp| -> Tstrata_types_Result_c7f8ac6c { k_strata_kernel_segments_test_predicate_29f63135_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c>) };
}

pub fn k_strata_kernel_segments_test_predicate_29f63135_l_4(mut cp_5: Tstrata_types_State, mut cp_9: Tstrata_kernel_segments_Segment, mut cp_11: Tstrata_types_PrincipalId, mut cp_24: Tstrata_types_Principal, mut cp_31: Tstrata_kernel_segments_Reads, mut a0: Tstrata_types_Timestamp) -> Tstrata_types_Result_c7f8ac6c {
let mut r_47: Tstrata_types_Result_c7f8ac6c;
{ let __nm_s = cp_5.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
let mut t_6: Tstrata_types_ErrorKind;
let mut t_7: Tstrata_types_DomainError;
t_6 = __nm_cf0c71234f1891674();
t_7 = k_strata_kernel_intent_DomainError_new_996df661_u(t_6, __nm_t76cd6a221d564827());
r_47 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_7)) };
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_8: Tstrata_types_TenantState;
let mut x_10: Tstrata_kernel_rules_Lookup;
let mut t_12: Tstrata_kernel_segments_Locate;
let mut x_13: Tstrata_kernel_segments_Target;
let mut t_14: Tstrata_types_Result_0fb4ac60;
let mut r_46: Tstrata_types_Result_c7f8ac6c;
v_8 = __f0.clone();
x_10 = Tstrata_kernel_rules_Lookup { f_0: v_8, f_1: cp_5.f_2.clone() };
t_12 = __nm_cc98479472dc3784f();
x_13 = Tstrata_kernel_segments_Target { f_0: cp_9.f_0.clone(), f_1: cp_11.clone(), f_2: t_12 };
t_14 = k_strata_kernel_segments_locate_b6f1ef24_u(cp_9.clone(), x_10.clone(), x_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0fb4ac60::C0(__f0) => {
let mut v_15: Tstd_Option_f8e46209;
let mut r_44: Tstrata_types_Result_c7f8ac6c;
v_15 = __f0;
{ let __nm_s = v_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
let mut t_16: Tstrata_types_ErrorKind;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_DomainError;
t_16 = __nm_c97035f51633705e8();
t_17 = cp_9.f_2.f_0;
t_18 = __nm_cat(__nm_tb1326d1cf3250c33(), &*{t_17});
t_19 = __nm_cat(t_18, &*{" record of "});
t_20 = __nm_cat(t_19, &*{cp_11.f_0});
t_21 = __nm_cat(t_20, &*{" that the caller may read"});
t_22 = k_strata_kernel_intent_DomainError_new_996df661_u(t_16, t_21);
r_44 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_22)) };
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_23: Tstrata_types_Record;
let mut t_25: Tstrata_types_Result_c4a3b3f7;
let mut r_28: u8;
let mut r_43: Tstrata_types_Result_c7f8ac6c;
v_23 = __f0;
t_25 = k_strata_kernel_read_visible_in_a16c2a52_u(x_10, cp_24, v_23.clone(), a0.clone());
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4a3b3f7::C0(__f0) => {
let mut v_26: u8;
v_26 = __f0;
r_28 = v_26;
}
__nm_Tstrata_types_Result_c4a3b3f7::C1(__f0) => {
r_28 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_28) != 0 {
let mut t_29: Tstrata_types_Result_472c5b80;
let mut r_35: Tstrata_types_Result_c7f8ac6c;
t_29 = k_strata_kernel_segments_evaluate_4531040b_u(cp_9.clone(), cp_5, v_23, cp_11, a0);
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_472c5b80::C0(__f0) => {
let mut v_30: Tstrata_kernel_segments_Evaluation;
let mut t_32: Arc<Vec<Arc<String>>>;
let mut t_33: Tstrata_types_SegmentTestResult;
v_30 = __f0;
t_32 = k_strata_kernel_segments_Reads_field_names_aed2ab3f_u(cp_31, cp_9.f_2);
t_33 = Tstrata_types_SegmentTestResult { f_0: v_30.f_0, f_1: t_32 };
r_35 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C0(t_33)) };
}
__nm_Tstrata_types_Result_472c5b80::C1(__f0) => {
let mut v_34: Tstrata_types_DomainError;
v_34 = __f0;
r_35 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_34)) };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_35;
} else {
let mut t_36: Tstrata_types_ErrorKind;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Tstrata_types_DomainError;
t_36 = __nm_c97035f51633705e8();
t_37 = cp_9.f_2.f_0;
t_38 = __nm_cat(__nm_tb1326d1cf3250c33(), &*{t_37});
t_39 = __nm_cat(t_38, &*{" record of "});
t_40 = __nm_cat(t_39, &*{cp_11.f_0});
t_41 = __nm_cat(t_40, &*{" that the caller may read"});
t_42 = k_strata_kernel_intent_DomainError_new_996df661_u(t_36, t_41);
r_43 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(t_42)) };
}
r_44 = r_43;
}
_ => {
__nm_trap();
}
}
}
r_46 = r_44;
}
__nm_Tstrata_types_Result_0fb4ac60::C1(__f0) => {
let mut v_45: Tstrata_types_DomainError;
v_45 = __f0;
r_46 = Tstrata_types_Result_c7f8ac6c { v: Arc::new(__nm_Tstrata_types_Result_c7f8ac6c::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
r_47 = r_46;
}
_ => {
__nm_trap();
}
}
}
return r_47;
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>) };
}

fn k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf__nm_init() -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
return Arc::new(Vec::<Tstrata_kernel_settings_CopyDependency>::new());
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf() -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf, k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf__nm_init)) }

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_0(mut cp_22: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstd_Set_d0358b3b| -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> { k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>) };
}

pub fn k_strata_kernel_settings_copy_dependencies_b1d0a440_l_1(mut cp_9: Tstrata_types_TenantState, mut cp_12: Tstrata_types_Principal, mut a0: Tstd_Set_d0358b3b) -> Arc<Vec<Tstrata_kernel_settings_CopyDependency>> {
let mut t_2: Arc<Vec<Tstrata_types_SettingId>>;
let mut t_3: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>;
let mut t_4: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>;
let mut t_6: u64;
let mut t_7: u64;
t_2 = k_std_set_elements_171b1d66(a0);
t_3 = k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf();
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.kernel.settings.copy_dependencies");
let mut t_5: Tstrata_types_SettingId;
let mut t_10: Tstd_Option_81423e43;
let mut r_21: Arc<Vec<Tstrata_kernel_settings_CopyDependency>>;
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_10 = k_strata_kernel_settings_definition_4873b07d_u(cp_9.f_5.clone(), t_5.clone());
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_81423e43::C0 => {
r_21 = t_4;
}
__nm_Tstd_Option_81423e43::C1(__f0) => {
let mut v_11: Tstrata_types_SettingDef;
let mut t_13: Tstd_Map_86853304;
let mut x_14: Tstrata_types_SettingResolution;
let mut r_19: Tstrata_kernel_settings_Refinement;
let mut t_20: Tstrata_kernel_settings_CopyDependency;
v_11 = __f0;
t_13 = k_std_map_empty_5c451277();
x_14 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_9.clone(), v_11, cp_12.clone(), t_13);
{ let __nm_s = x_14.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SettingSource::C3 => {
let mut r_16: Tstrata_kernel_settings_Refinement;
{ let __nm_s = x_14.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_55a4d743::C0 => {
r_16 = __nm_cb1d241b013f35d5f();
}
__nm_Tstd_Option_55a4d743::C1(__f0) => {
let mut v_15: Tstrata_types_TeamId;
v_15 = __f0;
r_16 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C1(v_15)) };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_16;
}
__nm_Tstrata_types_SettingSource::C4 => {
let mut r_18: Tstrata_kernel_settings_Refinement;
{ let __nm_s = cp_12.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_17: Tstrata_types_PrincipalId;
v_17 = __f0.clone();
r_18 = Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C2(v_17)) };
}
_ => {
r_18 = __nm_cb1d241b013f35d5f();
}
}
}
r_19 = r_18;
}
_ => {
r_19 = __nm_cb1d241b013f35d5f();
}
}
}
t_20 = Tstrata_kernel_settings_CopyDependency { f_0: t_5, f_1: x_14.f_4, f_2: x_14.f_5, f_3: r_19 };
r_21 = { let mut __t = t_4; let __v = t_20; __nm_push("strata.kernel.settings.copy_dependencies", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_4 = r_21;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_kernel_settings_may_read_effbd5bd(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_settings_may_read_effbd5bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_settings_may_read_effbd5bd_l_0(mut cp_2: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> u8 {
let mut r_6: u8;
let mut r_10: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
let mut t_3: Tstd_Option_c3522f9c;
let mut r_5: u8;
v_1 = __f0.clone();
t_3 = k_strata_kernel_automation_automation_role_d889f745_u(cp_2.f_5.clone(), v_1);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c3522f9c::C0 => {
r_5 = 1u8;
}
__nm_Tstd_Option_c3522f9c::C1(__f0) => {
r_5 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_6 = r_5;
}
_ => {
r_6 = 0u8;
}
}
}
if (r_6) != 0 {
r_10 = 1u8;
} else {
let mut t_7: Arc<String>;
let mut t_8: Tstrata_types_Grant;
let mut t_9: Tstd_Set_1aa56dfa;
t_7 = k_strata_kernel_settings_SETTING_READ_8daebf9f(0u8);
t_8 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(t_7)) };
t_9 = k_std_set_singleton_448112f6(t_8);
r_10 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_2, a0, t_9);
}
return r_10;
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_c2a7e261_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_c2a7e261_l_0(mut cp_1: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_2: Tstd_Map_86853304;
t_2 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_all_with_edc3588b_u(cp_1, a0, t_2);
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_0(mut cp_14: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>> {
return { let __c0 = cp_14; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_types_SettingResolution>> { k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>>>) };
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_8: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_types_SettingResolution>> {
let mut t_3: Arc<Vec<Tstrata_types_SettingDef>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>;
let mut t_10: Arc<Vec<Tstrata_types_SettingResolution>>;
let mut t_11: u64;
let mut t_12: u64;
t_3 = k_strata_kernel_settings_all_definitions_5b01acd2(cp_2.f_5.clone());
t_9 = { let __c0 = cp_2; let __c1 = cp_8; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingResolution { k_strata_kernel_settings_resolve_all_with_edc3588b_l_4(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution>) };
t_10 = Arc::new(Vec::<Tstrata_types_SettingResolution>::new());
t_11 = 0u64;
t_12 = (t_3.len() as u64);
'l_L_13: loop {
__nm_tick("strata.kernel.settings.resolve_all_with");
if ((((t_11) >= (t_12)) as u8)) != 0 {
break 'l_L_13;
} else {
}
{ let __v = (&*(t_9.clone()))(t_3[__nm_ix(t_11)].clone()); __nm_push("strata.kernel.settings.resolve_all_with", &mut t_10, __v); }
t_11 = (t_11).wrapping_add(1u64);
}
return t_10;
}

pub fn k_strata_kernel_settings_resolve_all_with_edc3588b_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingResolution {
return k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_5, a0, cp_6, cp_7);
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_0(mut cp_5: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_ea5a0c0f_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Tstrata_types_Result_f4719800 {
let mut t_4: Tstd_Map_86853304;
t_4 = k_std_map_empty_5c451277();
return k_strata_kernel_settings_resolve_for_with_10a75151_u(cp_2, cp_3, a0, t_4);
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> { k_strata_kernel_settings_resolve_for_with_10a75151_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>>) };
}

fn k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0__nm_init() -> Arc<Vec<Tstrata_types_Check>> {
return Arc::new(Vec::<Tstrata_types_Check>::new());
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0() -> Arc<Vec<Tstrata_types_Check>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0, k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0__nm_init)) }

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_0(mut cp_27: Tstrata_types_TenantState, mut a0: Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>> {
return { let __c0 = cp_27; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> { k_strata_kernel_settings_resolve_for_with_10a75151_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_1(mut cp_25: Tstrata_types_TenantState, mut cp_26: Tstrata_types_PrincipalId, mut a0: Tstrata_types_SettingId) -> Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800> {
return { let __c0 = cp_25; let __c1 = cp_26; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Tstrata_types_Result_f4719800 { k_strata_kernel_settings_resolve_for_with_10a75151_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Tstrata_types_Result_f4719800>) };
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_2(mut cp_4: Tstrata_types_TenantState, mut cp_5: Tstrata_types_PrincipalId, mut cp_15: Tstrata_types_SettingId, mut a0: Tstd_Map_86853304) -> Tstrata_types_Result_f4719800 {
let mut t_3: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
let mut t_6: u8;
let mut t_10: Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>;
let mut t_11: Arc<Vec<Tstrata_types_TeamDef>>;
let mut t_12: u8;
let mut t_13: u8;
let mut r_24: Tstrata_types_Result_f4719800;
t_3 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
t_6 = k_std_map_has_364f4ccb_u(t_3, cp_4.f_6.clone(), cp_5.clone());
t_10 = { let __c0 = cp_5.clone(); (Arc::new(move |_a0: Tstrata_types_TeamDef| -> u8 { k_strata_kernel_settings_resolve_for_with_10a75151_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TeamDef) -> u8>) };
t_11 = k_strata_kernel_schema_TenantSchema_all_te_331d645c(cp_4.f_5.clone());
t_12 = k_std_array_any_501939f6_u(t_10, t_11);
t_13 = ((t_6) | (t_12));
if (t_13) != 0 {
let mut t_14: Tstrata_types_Principal;
t_14 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(cp_5)) };
r_24 = k_strata_kernel_settings_resolve_with_e4981bfc_u(cp_4, t_14, cp_15, a0);
} else {
let mut t_16: Tstrata_types_ErrorKind;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_DomainError;
let mut t_19: Arc<Vec<Tstrata_types_Check>>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_Check;
let mut t_22: Arc<Vec<Tstrata_types_Check>>;
let mut t_23: Tstrata_types_DomainError;
t_16 = __nm_cfff64f15c99268f9();
t_17 = __nm_cat(__nm_teea0566309b0d770(), &*{cp_5.f_0.clone()});
t_18 = k_strata_kernel_intent_DomainError_new_996df661_u(t_16, t_17);
t_19 = k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0();
t_20 = __nm_cat(__nm_teea0566309b0d770(), &*{cp_5.f_0});
t_21 = k_strata_kernel_intent_Check_fail_a37ca752_u(__nm_t8c5551982c332d59(), t_20);
t_22 = { let mut __t = t_19; let __v = t_21; __nm_push("strata.kernel.settings.resolve_for_with", &mut __t, __v); __t };
t_23 = k_strata_kernel_intent_DomainError_with_f1ef788b_u(t_18, t_22);
r_24 = Tstrata_types_Result_f4719800 { v: Arc::new(__nm_Tstrata_types_Result_f4719800::C1(t_23)) };
}
return r_24;
}

pub fn k_strata_kernel_settings_resolve_for_with_10a75151_l_7(mut cp_9: Tstrata_types_PrincipalId, mut a0: Tstrata_types_TeamDef) -> u8 {
let mut t_8: Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>;
t_8 = { (Arc::new(move |_a0: Tstrata_types_PrincipalId| -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering> { k_strata_types_PrincipalId_cmp_9022100c(_a0) }) as Arc<dyn Fn(Tstrata_types_PrincipalId) -> Arc<dyn Fn(Tstrata_types_PrincipalId) -> Tstd_Ordering>>) };
return k_std_set_has_f7dc0dff_u(t_8, a0.f_2, cp_9);
}

pub fn k_strata_kernel_settings_views_for_044f5176(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> { k_strata_kernel_settings_views_for_044f5176_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_0(mut cp_68: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>> {
return { let __c0 = cp_68; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_86853304| -> Arc<Vec<Tstrata_kernel_settings_SettingView>> { k_strata_kernel_settings_views_for_044f5176_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>>>) };
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_62: Tstrata_types_Principal, mut a0: Tstd_Map_86853304) -> Arc<Vec<Tstrata_kernel_settings_SettingView>> {
let mut t_3: Arc<Vec<Tstrata_types_SettingDef>>;
let mut t_63: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>;
let mut t_64: Arc<Vec<Tstrata_kernel_settings_SettingView>>;
let mut t_65: u64;
let mut t_66: u64;
t_3 = k_strata_kernel_settings_all_definitions_5b01acd2(cp_2.f_5.clone());
t_63 = { let __c0 = cp_2; let __c1 = cp_62; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_kernel_settings_SettingView { k_strata_kernel_settings_views_for_044f5176_l_4(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView>) };
t_64 = Arc::new(Vec::<Tstrata_kernel_settings_SettingView>::new());
t_65 = 0u64;
t_66 = (t_3.len() as u64);
'l_L_67: loop {
__nm_tick("strata.kernel.settings.views_for");
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
{ let __v = (&*(t_63.clone()))(t_3[__nm_ix(t_65)].clone()); __nm_push("strata.kernel.settings.views_for", &mut t_64, __v); }
t_65 = (t_65).wrapping_add(1u64);
}
return t_64;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_10(mut cp_11: Tstrata_types_Principal, mut cp_16: Tstrata_types_TenantState, mut a0: Tstrata_types_SettingLevel) -> u8 {
let mut r_39: u8;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SettingLevel::C3 => {
let mut r_38: u8;
{ let __nm_s = cp_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
r_38 = 1u8;
}
_ => {
r_38 = 0u8;
}
}
}
r_39 = r_38;
}
_ => {
let mut r_13: u8;
let mut r_20: u8;
{ let __nm_s = cp_11.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Principal::C2(__f0) => {
r_13 = 1u8;
}
_ => {
r_13 = 0u8;
}
}
}
if (r_13) != 0 {
let mut t_14: Tstd_Option_ac72a09a;
let mut r_19: u8;
t_14 = k_strata_kernel_settings_write_capability_0a43624e(a0);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_15: Arc<String>;
let mut t_17: Tstrata_types_Grant;
let mut t_18: Tstd_Set_1aa56dfa;
v_15 = __f0;
t_17 = Tstrata_types_Grant { v: Arc::new(__nm_Tstrata_types_Grant::C0(v_15)) };
t_18 = k_std_set_singleton_448112f6(t_17);
r_19 = k_strata_kernel_rules_holds_any_eacfda35_u(cp_16, cp_11, t_18);
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
r_39 = r_20;
}
}
}
return r_39;
}

pub fn k_strata_kernel_settings_views_for_044f5176_l_4(mut cp_5: Tstrata_types_TenantState, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstd_Map_86853304, mut a0: Tstrata_types_SettingDef) -> Tstrata_kernel_settings_SettingView {
let mut t_8: Tstrata_types_SettingResolution;
let mut t_9: Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>;
let mut t_41: Tstd_Set_be3942e6;
let mut t_42: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_43: Arc<Vec<Tstrata_types_SettingLevel>>;
let mut t_44: Tstd_Set_be3942e6;
let mut r_50: Tstd_Option_deb35bda;
let mut r_52: u64;
let mut r_61: u64;
t_8 = k_strata_kernel_settings_resolve_definitio_b3ffad86_u(cp_5.clone(), a0.clone(), cp_6.clone(), cp_7);
t_9 = { (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering> { k_strata_types_SettingLevel_cmp_2e4e54d7(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> Arc<dyn Fn(Tstrata_types_SettingLevel) -> Tstd_Ordering>>) };
t_40 = { let __c0 = cp_6.clone(); let __c1 = cp_5.clone(); (Arc::new(move |_a0: Tstrata_types_SettingLevel| -> u8 { k_strata_kernel_settings_views_for_044f5176_l_10(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SettingLevel) -> u8>) };
t_41 = k_strata_kernel_settings_open_levels_af3d69f1(a0.clone());
t_42 = k_std_set_elements_f70c683a(t_41);
t_43 = k_std_array_filter_6476f870_u(t_40, t_42);
t_44 = k_std_set_of_array_98c26e36_u(t_9, t_43);
{ let __nm_s = cp_5.f_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f1560149::C0 => {
r_50 = __nm_c1094cfaf83fb3079();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_45: Tstrata_types_SettingValues;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_47: Tstrata_types_SettingLevel;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
v_45 = __f0.clone();
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_47 = __nm_c2986d3af662507f1();
t_48 = cp_5.f_0.f_0;
t_49 = k_strata_kernel_settings_override_key_33b5d0f9_u(a0.f_0.clone(), t_47, t_48);
r_50 = k_std_map_get_13336c4e_u(t_46, v_45.f_0, t_49);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_52 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_51: Tstrata_types_SettingOverride;
v_51 = __f0;
r_52 = v_51.f_4;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = cp_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Principal::C2(__f0) => {
let mut v_53: Tstrata_types_PrincipalId;
let mut r_58: Tstd_Option_deb35bda;
let mut r_60: u64;
v_53 = __f0;
{ let __nm_s = cp_5.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f1560149::C0 => {
r_58 = __nm_c1094cfaf83fb3079();
}
__nm_Tstd_Option_f1560149::C1(__f0) => {
let mut v_54: Tstrata_types_SettingValues;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstrata_types_SettingLevel;
let mut t_57: Arc<String>;
v_54 = __f0;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = __nm_c23da749e11f1c0d4();
t_57 = k_strata_kernel_settings_override_key_33b5d0f9_u(a0.f_0.clone(), t_56, v_53.f_0);
r_58 = k_std_map_get_13336c4e_u(t_55, v_54.f_0, t_57);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb35bda::C0 => {
r_60 = 0u64;
}
__nm_Tstd_Option_deb35bda::C1(__f0) => {
let mut v_59: Tstrata_types_SettingOverride;
v_59 = __f0;
r_60 = v_59.f_4;
}
_ => {
__nm_trap();
}
}
}
r_61 = r_60;
}
_ => {
r_61 = 0u64;
}
}
}
return Tstrata_kernel_settings_SettingView { f_0: a0, f_1: t_8, f_2: t_44, f_3: r_52, f_4: r_61 };
}

pub fn k_strata_kernel_summary_answer_94a35133(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> { k_strata_kernel_summary_answer_94a35133_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_0(mut cp_44: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c> {
return { let __c0 = cp_44; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstd_Option_a43afa2c { k_strata_kernel_summary_answer_94a35133_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstd_Option_a43afa2c>) };
}

pub fn k_strata_kernel_summary_answer_94a35133_l_1(mut cp_2: Tstrata_types_State, mut cp_6: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstd_Option_a43afa2c {
let mut r_43: Tstd_Option_a43afa2c;
{ let __nm_s = cp_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_43 = __nm_c6e8df2c6c5b96548();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_3: Tstrata_types_TenantState;
let mut x_4: Tstrata_types_TenantSchema;
let mut x_5: Tstrata_types_Principal;
let mut x_7: Tstd_Option_ac72a09a;
let mut r_42: Tstd_Option_a43afa2c;
v_3 = __f0;
x_4 = v_3.f_5.clone();
x_5 = a0.f_1;
x_7 = k_strata_kernel_summary_served_key_98acb0bd_u(x_4.clone(), cp_6);
{ let __nm_s = x_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_42 = __nm_c6e8df2c6c5b96548();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstd_Map_e838bb02;
let mut t_11: Tstd_Option_0802e22f;
let mut r_41: Tstd_Option_a43afa2c;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_kernel_summary_declared_36903441(x_4.clone());
t_11 = k_std_map_get_fde456ee_u(t_9, t_10, v_8.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_41 = __nm_c6e8df2c6c5b96548();
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_12: Tstrata_kernel_summary_Declared;
let mut x_13: Tstrata_types_SummaryDecl;
let mut t_14: u8;
let mut t_15: u8;
let mut t_16: Tstrata_types_Result_6525f067;
let mut r_19: u8;
let mut t_20: u8;
let mut r_40: Tstd_Option_a43afa2c;
v_12 = __f0;
x_13 = v_12.f_2.clone();
t_14 = k_strata_kernel_summary_in_audience_17598c2d_u(v_3.clone(), x_13, x_5);
t_15 = ((t_14) ^ (1u8));
t_16 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_4.clone(), v_12.clone());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_19 = 0u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_19 = 1u8;
}
_ => {
__nm_trap();
}
}
}
t_20 = ((t_15) | (r_19));
if (t_20) != 0 {
r_40 = __nm_c6e8df2c6c5b96548();
} else {
let mut x_21: Tstrata_types_StateNeed;
let mut t_22: u8;
let mut t_23: u8;
let mut r_39: Tstd_Option_a43afa2c;
x_21 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(v_8.clone())) };
t_22 = k_strata_kernel_state_Coverage_covers_2cb063c5_u(cp_2.f_2, x_21.clone());
t_23 = ((t_22) ^ (1u8));
if (t_23) != 0 {
let mut t_24: Tstrata_types_DomainError;
let mut t_25: Tstrata_types_Result_3a3c1d24;
t_24 = k_strata_kernel_rules_insufficient_f1fa08ec(x_21);
t_25 = Tstrata_types_Result_3a3c1d24 { v: Arc::new(__nm_Tstrata_types_Result_3a3c1d24::C1(t_24)) };
r_39 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_25)) };
} else {
let mut r_38: Tstd_Option_a43afa2c;
{ let __nm_s = v_3.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac97cff9::C0 => {
r_38 = __nm_c6e8df2c6c5b96548();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
let mut v_26: Tstd_Map_e0bd5aa4;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Tstd_Option_987ee14d;
let mut r_37: Tstd_Option_a43afa2c;
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_std_map_get_38819e79_u(t_27, v_26, v_8);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_37 = __nm_c6e8df2c6c5b96548();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
let mut v_29: Tstrata_types_SummaryState;
let mut t_30: u8;
let mut t_31: u64;
let mut t_32: u64;
let mut t_33: u8;
let mut t_34: u8;
let mut r_36: Tstd_Option_a43afa2c;
v_29 = __f0;
t_30 = ((v_29.f_1.clone()) ^ (1u8));
t_31 = x_4.f_0.f_0.clone();
t_32 = v_29.f_0.f_0.clone();
t_33 = (((t_31) < (t_32)) as u8);
t_34 = ((t_30) | (t_33));
if (t_34) != 0 {
r_36 = __nm_c6e8df2c6c5b96548();
} else {
let mut t_35: Tstrata_types_Result_3a3c1d24;
t_35 = k_strata_kernel_summary_result_of_5ae99368_u(x_4, v_12, v_29, v_3.f_2);
r_36 = Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C1(t_35)) };
}
r_37 = r_36;
}
_ => {
__nm_trap();
}
}
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
r_40 = r_39;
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

pub fn k_strata_kernel_summary_differences_fdc31a59(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> Arc<Vec<Arc<String>>> { k_strata_kernel_summary_differences_fdc31a59_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> Arc<Vec<Arc<String>>> {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Tstd_Set_284063f7;
let mut x_7: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<dyn Fn(Arc<String>) -> u8>;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_std_map_keys_5340edd8(cp_1.f_2.clone());
t_4 = k_std_map_keys_5340edd8(a0.f_2.clone());
t_5 = k_std_array_concat_2da9cacc_u(t_3, t_4);
t_6 = k_std_set_of_array_7ceb5b19_u(t_2, t_5);
x_7 = k_std_set_elements_d9bfcab4(t_6);
t_17 = { let __c0 = cp_1.f_2; let __c1 = a0.f_2; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_kernel_summary_differences_fdc31a59_l_8(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
return k_std_array_filter_f106dbf4_u(t_17, x_7);
}

pub fn k_strata_kernel_summary_differences_fdc31a59_l_8(mut cp_11: Tstd_Map_37b1562c, mut cp_14: Tstd_Map_37b1562c, mut a0: Arc<String>) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_bf1896d2;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_bf1896d2;
let mut t_16: u8;
t_9 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_4d6dc625_u(t_10, cp_11, a0.clone());
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_4d6dc625_u(t_13, cp_14, a0);
t_16 = k_std_Option_eq_21f47bbb_u(t_9, t_12, t_15);
return ((t_16) ^ (1u8));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryDecl| -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> { k_strata_kernel_summary_in_audience_17598c2d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8>>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_0(mut cp_14: Tstrata_types_TenantState, mut a0: Tstrata_types_SummaryDecl) -> Arc<dyn Fn(Tstrata_types_Principal) -> u8> {
return { let __c0 = cp_14; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_5: Tstrata_types_SummaryDecl, mut a0: Tstrata_types_Principal) -> u8 {
let mut x_3: Tstd_Set_a4e5261e;
let mut x_4: Tstrata_types_RoleId;
let mut t_6: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_7: u8;
let mut t_11: Arc<dyn Fn(Tstrata_types_RoleId) -> u8>;
let mut t_12: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_13: u8;
x_3 = k_strata_kernel_rules_roles_of_b70b3808_u(cp_2, a0);
x_4 = k_strata_kernel_types_owner_role_01c29659(0u8);
t_6 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_7 = k_std_set_has_4580e789_u(t_6, x_3.clone(), x_4);
t_11 = { let __c0 = x_3; (Arc::new(move |_a0: Tstrata_types_RoleId| -> u8 { k_strata_kernel_summary_in_audience_17598c2d_l_8(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> u8>) };
t_12 = k_std_set_elements_7ed4fff1(cp_5.f_0);
t_13 = k_std_array_any_223d1bcd_u(t_11, t_12);
return ((t_7) | (t_13));
}

pub fn k_strata_kernel_summary_in_audience_17598c2d_l_8(mut cp_10: Tstd_Set_a4e5261e, mut a0: Tstrata_types_RoleId) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
t_9 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
return k_std_set_has_4580e789_u(t_9, cp_10, a0);
}

pub fn k_strata_kernel_summary_may_see_f194e755(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> { k_strata_kernel_summary_may_see_f194e755_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>>) };
}

fn k_strata_kernel_summary_may_see_f194e755_ka7175508__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_ka7175508() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_may_see_f194e755_ka7175508, k_strata_kernel_summary_may_see_f194e755_ka7175508__nm_init)) }

pub fn k_strata_kernel_summary_may_see_f194e755_l_0(mut cp_22: Tstrata_types_TenantState, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067> {
return { let __c0 = cp_22; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Tstrata_types_Result_6525f067 { k_strata_kernel_summary_may_see_f194e755_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Tstrata_types_Result_6525f067>) };
}

pub fn k_strata_kernel_summary_may_see_f194e755_l_1(mut cp_3: Tstrata_types_TenantState, mut cp_5: Arc<String>, mut a0: Tstrata_types_Principal) -> Tstrata_types_Result_6525f067 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_e838bb02;
let mut t_6: Tstd_Option_0802e22f;
let mut r_21: Tstrata_types_Result_6525f067;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_strata_kernel_summary_declared_36903441(cp_3.f_5.clone());
t_6 = k_std_map_get_fde456ee_u(t_2, t_4, cp_5.clone());
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
let mut t_7: Arc<String>;
t_7 = __nm_cat(cp_5, &*{" is not a maintained summary"});
r_21 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_7)) };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_8: Tstrata_kernel_summary_Declared;
let mut x_9: Tstrata_types_SummaryDecl;
let mut t_10: u8;
let mut t_11: u8;
let mut r_20: Tstrata_types_Result_6525f067;
v_8 = __f0;
x_9 = v_8.f_2.clone();
t_10 = k_strata_kernel_summary_in_audience_17598c2d_u(cp_3.clone(), x_9, a0);
t_11 = ((t_10) ^ (1u8));
if (t_11) != 0 {
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
t_12 = __nm_cat(__nm_t3eda2a9fd24a7fb8(), &*{cp_5});
t_13 = __nm_cat(t_12, &*{" sees its state"});
r_20 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_13)) };
} else {
let mut t_14: Tstrata_types_Result_6525f067;
let mut r_19: Tstrata_types_Result_6525f067;
t_14 = k_strata_kernel_summary_eligibility_aee1c6dd_u(cp_3.f_5, v_8);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_19 = k_strata_kernel_summary_may_see_f194e755_ka7175508();
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
v_16 = __f0;
t_17 = __nm_cat(cp_5, &*{" is not served: "});
t_18 = __nm_cat(t_17, &*{v_16});
r_19 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_19;
}
r_21 = r_20;
}
_ => {
__nm_trap();
}
}
}
return r_21;
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1(mut a0: Tstd_Option_bf1896d2) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Tstd_Option_bf1896d2 { k_strata_kernel_summary_merge_group_93fb00f1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2>) };
}

pub fn k_strata_kernel_summary_merge_group_93fb00f1_l_0(mut cp_1: Tstd_Option_bf1896d2, mut a0: Tstrata_types_SummaryGroup) -> Tstd_Option_bf1896d2 {
let mut r_10: Tstrata_kernel_summary_Acc;
let mut x_11: Tstrata_kernel_summary_Acc;
let mut t_12: Tstrata_kernel_summary_Acc;
let mut x_13: Tstrata_kernel_summary_Acc;
let mut t_14: u8;
let mut t_15: u8;
let mut r_17: Tstd_Option_bf1896d2;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_bf1896d2::C0 => {
let mut t_2: Big;
let mut t_3: i128;
let mut t_4: Big;
let mut t_5: i128;
let mut t_6: Big;
let mut t_7: i128;
let mut t_8: Tstd_Map_787012b6;
t_2 = Big::S(0i64);
if (((__nm_blt(t_2.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_2.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{"i128 out of range"});
} else {
}
t_3 = ((__nm_btos(t_2)) as i128);
t_4 = Big::S(0i64);
if (((__nm_blt(t_4.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_4.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{"i128 out of range"});
} else {
}
t_5 = ((__nm_btos(t_4)) as i128);
t_6 = Big::S(0i64);
if (((__nm_blt(t_6.clone(), __nm_blit("-170141183460469231731687303715884105728"))) | (__nm_blt(__nm_blit("170141183460469231731687303715884105727"), t_6.clone())))) != 0 {
__nm_fail("strata.kernel.summary.merge_group", &*{"i128 out of range"});
} else {
}
t_7 = ((__nm_btos(t_6)) as i128);
t_8 = k_std_map_empty_7a2b7f79();
r_10 = Tstrata_kernel_summary_Acc { f_0: t_3, f_1: t_5, f_2: t_7, f_3: t_8 };
}
__nm_Tstd_Option_bf1896d2::C1(__f0) => {
let mut v_9: Tstrata_types_SummaryGroup;
v_9 = __f0;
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
let mut t_16: Tstrata_types_SummaryGroup;
t_16 = k_strata_kernel_summary_Acc_group_c45bc7f4_u(x_13, a0.f_0);
r_17 = Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C1(t_16)) };
} else {
r_17 = __nm_cd45c37d19150083a();
}
return r_17;
}

pub fn k_strata_kernel_summary_plan_bceb590f(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>> { k_strata_kernel_summary_plan_bceb590f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>>) };
}

fn k_strata_kernel_summary_plan_bceb590f_k14981c61__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t95eb1de9c4d657e3())) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k14981c61() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_k14981c61, k_strata_kernel_summary_plan_bceb590f_k14981c61__nm_init)) }

fn k_strata_kernel_summary_plan_bceb590f_k2ee720e6__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t275b022939451c39())) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k2ee720e6() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_k2ee720e6, k_strata_kernel_summary_plan_bceb590f_k2ee720e6__nm_init)) }

fn k_strata_kernel_summary_plan_bceb590f_k46b80176__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_tf77c21fd4f871fab())) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k46b80176() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_k46b80176, k_strata_kernel_summary_plan_bceb590f_k46b80176__nm_init)) }

fn k_strata_kernel_summary_plan_bceb590f_k5693a557__nm_init() -> Tstd_Tuple2_cb990376 {
let mut t_0: Tstd_Option_fc93d43d;
let mut t_1: Arc<Vec<Arc<String>>>;
t_0 = __nm_c99d0c1fe876cd729();
t_1 = Arc::new(Vec::<Arc<String>>::new());
return Tstd_Tuple2_cb990376 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_kernel_summary_plan_bceb590f_k5693a557() -> Tstd_Tuple2_cb990376 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_k5693a557, k_strata_kernel_summary_plan_bceb590f_k5693a557__nm_init)) }

fn k_strata_kernel_summary_plan_bceb590f_k9a6580e8__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_kernel_summary_plan_bceb590f_k9a6580e8() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_k9a6580e8, k_strata_kernel_summary_plan_bceb590f_k9a6580e8__nm_init)) }

fn k_strata_kernel_summary_plan_bceb590f_ka64ede2a__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(__nm_t47343ad7abebc12b())) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_ka64ede2a() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_ka64ede2a, k_strata_kernel_summary_plan_bceb590f_ka64ede2a__nm_init)) }

fn k_strata_kernel_summary_plan_bceb590f_kec687b1e__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
return { let mut __t = t_0; let __v = __nm_t76cd6a221d564827(); __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}

pub fn k_strata_kernel_summary_plan_bceb590f_kec687b1e() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_summary_plan_bceb590f_kec687b1e, k_strata_kernel_summary_plan_bceb590f_kec687b1e__nm_init)) }

pub fn k_strata_kernel_summary_plan_bceb590f_l_0(mut cp_105: Tstrata_types_State, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>> {
return { let __c0 = cp_105; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Arc<Vec<Arc<String>>> { k_strata_kernel_summary_plan_bceb590f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Arc<Vec<Arc<String>>>>) };
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_1(mut cp_2: Tstrata_types_State, mut cp_5: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Arc<Vec<Arc<String>>> {
let mut r_104: Arc<Vec<Arc<String>>>;
{ let __nm_s = cp_2.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6085bea9::C0 => {
r_104 = k_strata_kernel_summary_plan_bceb590f_kec687b1e();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_3: Tstrata_types_TenantState;
v_3 = __f0;
r_104 = k_strata_kernel_summary_plan_bceb590f_l_1_o0(v_3, cp_5, a0);
}
_ => {
__nm_trap();
}
}
}
return r_104;
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_1_o0(mut v_3: Tstrata_types_TenantState, mut cp_5: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Arc<Vec<Arc<String>>> {
let mut x_4: Tstrata_types_TenantSchema;
let mut x_6: Tstrata_types_QueryId;
let mut x_7: Tstrata_types_AggregateId;
let mut x_8: Tstd_Map_7ba94ddd;
let mut x_9: Tstrata_types_Principal;
let mut t_10: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_deb6976a;
let mut r_103: Arc<Vec<Arc<String>>>;
let mut r_104: Arc<Vec<Arc<String>>>;
x_4 = v_3.f_5.clone();
x_6 = cp_5.f_0.clone();
x_7 = cp_5.f_1.clone();
x_8 = cp_5.f_2.clone();
x_9 = a0.f_1;
t_10 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_44a7418e_u(t_10, x_4.f_8.clone(), x_6.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<String>;
t_12 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_13 = __nm_cat(__nm_t27b2cf6447c93c30(), &*{x_6.f_0});
r_103 = { let mut __t = t_12; let __v = t_13; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_14: Tstrata_types_QueryDef;
v_14 = __f0;
r_103 = k_strata_kernel_summary_plan_bceb590f_l_1_o1(x_6, x_7, x_4, v_3, cp_5, x_9, v_14, x_8);
}
_ => {
__nm_trap();
}
}
}
r_104 = r_103;
return r_104;
}

pub fn k_strata_kernel_summary_plan_bceb590f_l_1_o1(mut x_6: Tstrata_types_QueryId, mut x_7: Tstrata_types_AggregateId, mut x_4: Tstrata_types_TenantSchema, mut v_3: Tstrata_types_TenantState, mut cp_5: Tstrata_types_AggregateRequest, mut x_9: Tstrata_types_Principal, mut v_14: Tstrata_types_QueryDef, mut x_8: Tstd_Map_7ba94ddd) -> Arc<Vec<Arc<String>>> {
let mut x_15: Arc<String>;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Tstd_Map_e838bb02;
let mut t_18: Tstd_Option_0802e22f;
let mut r_70: Tstd_Tuple2_cb990376;
let mut r_102: Arc<Vec<Arc<String>>>;
let mut r_103: Arc<Vec<Arc<String>>>;
x_15 = k_strata_kernel_summary_key_fbce29db_u(x_6.f_0, x_7.f_0);
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_summary_declared_36903441(x_4.clone());
t_18 = k_std_map_get_fde456ee_u(t_16, t_17, x_15.clone());
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
let mut t_19: Tstd_Option_fc93d43d;
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_21: Arc<String>;
let mut t_22: Arc<Vec<Arc<String>>>;
t_19 = __nm_c99d0c1fe876cd729();
t_20 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_21 = __nm_cat(x_15, &*{" is not a maintained summary"});
t_22 = { let mut __t = t_20; let __v = t_21; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_70 = Tstd_Tuple2_cb990376 { f_0: t_19, f_1: t_22 };
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_23: Tstrata_kernel_summary_Declared;
let mut x_24: Tstrata_types_SummaryDecl;
let mut r_27: Tstd_Option_987ee14d;
let mut x_28: Tstd_Option_987ee14d;
let mut t_29: Tstd_Option_ac72a09a;
let mut r_43: Tstd_Option_ac72a09a;
let mut r_69: Tstd_Tuple2_cb990376;
v_23 = __f0;
x_24 = v_23.f_2.clone();
{ let __nm_s = v_3.f_10.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac97cff9::C0 => {
r_27 = __nm_ca8231c7caa815614();
}
__nm_Tstd_Option_ac97cff9::C1(__f0) => {
let mut v_25: Tstd_Map_e0bd5aa4;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_25 = __f0.clone();
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_27 = k_std_map_get_38819e79_u(t_26, v_25, x_15.clone());
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = k_strata_kernel_summary_served_key_98acb0bd_u(x_4.clone(), cp_5);
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_43 = k_strata_kernel_summary_plan_bceb590f_k2ee720e6();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut t_31: u8;
let mut t_32: u8;
let mut r_42: Tstd_Option_ac72a09a;
t_31 = k_strata_kernel_summary_in_audience_17598c2d_u(v_3, x_24, x_9.clone());
t_32 = ((t_31) ^ (1u8));
if (t_32) != 0 {
r_42 = k_strata_kernel_summary_plan_bceb590f_ka64ede2a();
} else {
let mut t_33: Tstrata_types_Result_6525f067;
let mut r_41: Tstd_Option_ac72a09a;
t_33 = k_strata_kernel_summary_eligibility_aee1c6dd_u(x_4.clone(), v_23);
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_38: Tstd_Option_ac72a09a;
{ let __nm_s = x_28.clone();
match &*__nm_s.v {
__nm_Tstd_Option_987ee14d::C0 => {
r_38 = k_strata_kernel_summary_plan_bceb590f_k46b80176();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
let mut v_35: Tstrata_types_SummaryState;
let mut t_36: u8;
let mut r_37: Tstd_Option_ac72a09a;
v_35 = __f0.clone();
t_36 = ((v_35.f_1) ^ (1u8));
if (t_36) != 0 {
r_37 = k_strata_kernel_summary_plan_bceb590f_k14981c61();
} else {
r_37 = __nm_ce976b50b3a22bcf2();
}
r_38 = r_37;
}
_ => {
__nm_trap();
}
}
}
r_41 = r_38;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_39: Arc<String>;
let mut t_40: Arc<String>;
v_39 = __f0;
t_40 = __nm_cat(__nm_t4a1c0f1a73171802(), &*{v_39});
r_41 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_40)) };
}
_ => {
__nm_trap();
}
}
}
r_42 = r_41;
}
r_43 = r_42;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_61: Tstd_Tuple2_cb990376;
{ let __nm_s = x_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_987ee14d::C0 => {
r_61 = k_strata_kernel_summary_plan_bceb590f_k5693a557();
}
__nm_Tstd_Option_987ee14d::C1(__f0) => {
let mut v_44: Tstrata_types_SummaryState;
let mut t_45: Arc<Vec<Arc<String>>>;
let mut t_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: u64;
let mut t_49: Big;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Big;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<Vec<Arc<String>>>;
let mut t_58: Arc<Vec<Arc<String>>>;
let mut t_59: Tstd_Option_fc93d43d;
let mut t_60: Arc<Vec<Arc<String>>>;
v_44 = __f0;
t_45 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_46 = __nm_cat(__nm_te73d67b006f8aaa1(), &*{x_15});
t_47 = __nm_cat(t_46, &*{": ready, built at schema version "});
t_48 = v_44.f_0.f_0;
t_49 = __nm_bofu(((t_48) as u128));
t_50 = __nm_bdec(t_49);
t_51 = __nm_cat(t_47, &*{t_50});
t_52 = __nm_cat(t_51, &*{", "});
t_53 = k_std_map_size_cea9dac4(v_44.f_2);
t_54 = __nm_bdec(t_53);
t_55 = __nm_cat(t_52, &*{t_54});
t_56 = __nm_cat(t_55, &*{" groups"});
t_57 = { let mut __t = t_45; let __v = t_56; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_58 = { let mut __t = t_57; let __v = __nm_tdaee0b50f34e07cb(); __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_59 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_58)) };
t_60 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
r_61 = Tstd_Tuple2_cb990376 { f_0: t_59, f_1: t_60 };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_61;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_62: Arc<String>;
let mut t_63: Tstd_Option_fc93d43d;
let mut t_64: Arc<Vec<Arc<String>>>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<Vec<Arc<String>>>;
v_62 = __f0;
t_63 = __nm_c99d0c1fe876cd729();
t_64 = k_strata_kernel_summary_plan_bceb590f_k9a6580e8();
t_65 = __nm_cat(__nm_t6fa455d318db8c00(), &*{x_15});
t_66 = __nm_cat(t_65, &*{" not used: "});
t_67 = __nm_cat(t_66, &*{v_62});
t_68 = { let mut __t = t_64; let __v = t_67; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
r_69 = Tstd_Tuple2_cb990376 { f_0: t_63, f_1: t_68 };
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
{ let __nm_s = r_70.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
let mut t_71: Tstd_Option_661ee55f;
let mut x_72: Tstrata_kernel_query_plan_FilterAccess;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: u32;
let mut t_77: u32;
let mut t_78: Big;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Arc<Vec<Arc<String>>>;
let mut t_83: Arc<String>;
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: u32;
let mut t_87: Big;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Arc<String>;
let mut x_91: Arc<Vec<Arc<String>>>;
let mut r_100: Arc<Vec<Arc<String>>>;
t_71 = Tstd_Option_661ee55f { v: Arc::new(__nm_Tstd_Option_661ee55f::C1(x_9)) };
x_72 = k_strata_kernel_query_plan_filter_access_441a7a56_u(x_4, v_14.clone(), x_8, t_71);
t_73 = v_14.f_1.f_0;
t_74 = __nm_cat(__nm_taf87eebab939275c(), &*{t_73});
t_75 = __nm_cat(t_74, &*{" in id order: one window of "});
t_76 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_77 = (t_76).wrapping_add(1u32);
if ((((t_77) < (t_76)) as u8)) != 0 {
__nm_fail("strata.kernel.summary.plan", &*{"u32 overflow"});
} else {
}
t_78 = __nm_bofu(((t_77) as u128));
t_79 = __nm_bdec(t_78);
t_80 = __nm_cat(t_75, &*{t_79});
t_81 = __nm_cat(t_80, &*{" records"});
t_82 = { let mut __t = r_70.f_1.clone(); let __v = t_81; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
t_83 = k_strata_kernel_aggregates_SCAN_BOUND_EXCE_f28576ad(0u8);
t_84 = __nm_cat(__nm_ta8cf09604b3cfd57(), &*{t_83});
t_85 = __nm_cat(t_84, &*{" when the type holds more than "});
t_86 = k_strata_kernel_limits_MAX_SCAN_RECORDS_5365fc9e(0u8);
t_87 = __nm_bofu(((t_86) as u128));
t_88 = __nm_bdec(t_87);
t_89 = __nm_cat(t_85, &*{t_88});
t_90 = __nm_cat(t_89, &*{" records"});
x_91 = { let mut __t = t_82; let __v = t_90; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
{ let __nm_s = x_72;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_kernel_query_plan_FilterAccess::C2(__f0, __f1) => {
let mut v_92: Tstrata_types_FieldId;
let mut v_93: Arc<Vec<Tstrata_types_Value>>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Big;
let mut t_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: Arc<String>;
v_92 = __f0;
v_93 = __f1;
t_94 = __nm_cat(__nm_tbb9e5673ecb28aea(), &*{v_92.f_0});
t_95 = __nm_cat(t_94, &*{" holds for "});
t_96 = __nm_bofu(((({v_93}.len() as u64)) as u128));
t_97 = __nm_bdec(t_96);
t_98 = __nm_cat(t_95, &*{t_97});
t_99 = __nm_cat(t_98, &*{" value(s)"});
r_100 = { let mut __t = r_70.f_1; let __v = t_99; __nm_push("strata.kernel.summary.plan", &mut __t, __v); __t };
}
_ => {
r_100 = x_91;
}
}
}
r_102 = r_100;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_101: Arc<Vec<Arc<String>>>;
v_101 = __f0;
r_102 = v_101;
}
_ => {
__nm_trap();
}
}
}
r_103 = r_102;
return r_103;
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d(mut a0: Tstrata_types_SummaryState) -> Arc<dyn Fn(Tstrata_types_SummaryState) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SummaryState| -> u8 { k_strata_kernel_summary_same_groups_7db59c8d_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SummaryState) -> u8>) };
}

pub fn k_strata_kernel_summary_same_groups_7db59c8d_l_0(mut cp_1: Tstrata_types_SummaryState, mut a0: Tstrata_types_SummaryState) -> u8 {
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>;
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> u8> { k_std_eq_str_3d2bf7a2(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> u8>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_SummaryGroup| -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8> { k_strata_types_SummaryGroup_eq_c29441d2(_a0) }) as Arc<dyn Fn(Tstrata_types_SummaryGroup) -> Arc<dyn Fn(Tstrata_types_SummaryGroup) -> u8>>) };
return k_std_Map_eq_9fcea270_u(t_2, t_3, cp_1.f_2, a0.f_2);
}

pub fn k_strata_kernel_summary_schema_change_need_46481072(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> { k_strata_kernel_summary_schema_change_need_46481072_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_0(mut cp_31: Tstrata_types_TenantSchema, mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e> {
return { let __c0 = a0; let __c1 = cp_31; (Arc::new(move |_a0: Tstd_Set_434a496e| -> Tstd_Set_434a496e { k_strata_kernel_summary_schema_change_need_46481072_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_434a496e) -> Tstd_Set_434a496e>) };
}

pub fn k_strata_kernel_summary_schema_change_need_46481072_l_1(mut cp_2: Tstrata_types_TenantSchema, mut cp_14: Tstrata_types_TenantSchema, mut a0: Tstd_Set_434a496e) -> Tstd_Set_434a496e {
let mut t_3: Tstd_Map_e838bb02;
let mut t_4: Arc<Vec<Tstd_Tuple2_adeac801>>;
let mut t_5: Tstd_Set_434a496e;
let mut t_7: u64;
let mut t_8: u64;
t_3 = k_strata_kernel_summary_declared_36903441(cp_2.clone());
t_4 = k_std_map_entries_0733fae9(t_3);
t_5 = a0;
t_7 = 0u64;
t_8 = (t_4.len() as u64);
'l_L_9: loop {
__nm_tick("strata.kernel.summary.schema_change_needs");
let mut t_6: Tstd_Tuple2_adeac801;
let mut t_10: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_StateNeed;
let mut x_12: Tstd_Set_434a496e;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Map_e838bb02;
let mut t_16: Tstd_Option_0802e22f;
let mut r_25: u8;
let mut x_26: u8;
let mut r_30: Tstd_Set_434a496e;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_4[__nm_ix(t_7)].clone();
t_10 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C8(t_6.f_0.clone())) };
x_12 = k_std_set_insert_cc1161f9_u(t_10, t_5, t_11);
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_summary_declared_36903441(cp_14.clone());
t_16 = k_std_map_get_fde456ee_u(t_13, t_15, t_6.f_0);
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0802e22f::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_0802e22f::C1(__f0) => {
let mut v_17: Tstrata_kernel_summary_Declared;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: u8;
let mut t_21: Tstrata_types_Result_6525f067;
let mut r_24: u8;
v_17 = __f0;
t_18 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(cp_14.clone(), v_17.clone());
t_19 = k_strata_kernel_summary_fingerprint_b7fb0d1c_u(cp_2.clone(), t_6.f_1.clone());
t_20 = __nm_seq(&*{t_18}, &*{t_19});
t_21 = k_strata_kernel_summary_eligibility_aee1c6dd_u(cp_14.clone(), v_17);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_24 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_24 = 0u8;
}
_ => {
__nm_trap();
}
}
}
r_25 = ((t_20) & (r_24));
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
if (x_26) != 0 {
r_30 = x_12;
} else {
let mut t_27: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_28: Tstrata_types_QueryDef;
let mut t_29: Tstrata_types_StateNeed;
t_27 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_28 = t_6.f_1.f_0;
t_29 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_28.f_1)) };
r_30 = k_std_set_insert_cc1161f9_u(t_27, x_12, t_29);
}
t_5 = r_30;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_kernel_summary_served_key_98acb0bd(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Tstd_Option_ac72a09a { k_strata_kernel_summary_served_key_98acb0bd_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_kernel_summary_served_key_98acb0bd_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Tstrata_types_AggregateRequest) -> Tstd_Option_ac72a09a {
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut x_3: Tstd_Option_deb6976a;
let mut r_33: Tstd_Option_ac72a09a;
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
x_3 = k_std_map_get_44a7418e_u(t_2, cp_1.f_8, a0.f_0.clone());
{ let __nm_s = x_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_33 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_4: Tstrata_types_QueryDef;
let mut r_32: Tstd_Option_ac72a09a;
v_4 = __f0;
{ let __nm_s = v_4.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7a94a80::C0 => {
r_32 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_b7a94a80::C1(__f0) => {
let mut v_5: Arc<Vec<Tstrata_types_AggregateDef>>;
let mut t_6: Tstd_Option_414b82b7;
let mut t_7: Tstd_Option_414b82b7;
let mut t_9: u64;
let mut t_10: u64;
let mut x_16: Tstd_Option_414b82b7;
let mut r_31: Tstd_Option_ac72a09a;
v_5 = __f0;
t_6 = __nm_c809350a0c7113943();
t_7 = t_6;
t_9 = 0u64;
t_10 = (v_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.kernel.summary.served_key");
let mut t_8: Tstrata_types_AggregateDef;
let mut r_15: Tstd_Option_414b82b7;
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = v_5[__nm_ix(t_9)].clone();
{ let __nm_s = t_7.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
let mut t_12: u8;
let mut r_13: Tstd_Option_414b82b7;
t_12 = k_strata_types_AggregateId_eq_ff20ac64_u(t_8.f_0.clone(), a0.f_1.clone());
if (t_12) != 0 {
r_13 = Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C1(t_8)) };
} else {
r_13 = __nm_c809350a0c7113943();
}
r_15 = r_13;
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
r_15 = t_7;
}
_ => {
__nm_trap();
}
}
}
t_7 = r_15;
t_9 = (t_9).wrapping_add(1u64);
}
x_16 = t_7;
{ let __nm_s = x_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
r_31 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_17: Tstrata_types_AggregateDef;
let mut r_30: Tstd_Option_ac72a09a;
v_17 = __f0;
{ let __nm_s = v_17.f_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2ff8609c::C0 => {
r_30 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_2ff8609c::C1(__f0) => {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: u8;
let mut t_25: u8;
let mut r_29: Tstd_Option_ac72a09a;
t_19 = k_std_map_size_233cef1c(a0.f_2);
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
t_22 = k_std_map_size_eae46d86(a0.f_3);
t_23 = Big::S(0i64);
t_24 = __nm_beq(t_22, t_23);
t_25 = ((t_21) & (t_24));
if (t_25) != 0 {
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
t_26 = a0.f_0.f_0;
t_27 = a0.f_1.f_0;
t_28 = k_strata_kernel_summary_key_fbce29db_u(t_26, t_27);
r_29 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_28)) };
} else {
r_29 = __nm_ce976b50b3a22bcf2();
}
r_30 = r_29;
}
_ => {
__nm_trap();
}
}
}
r_31 = r_30;
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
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
return r_33;
}

pub fn k_strata_kernel_transition_needs_dd0853ce(mut a0: Tstd_Option_7beab53f) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_needs_dd0853ce_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_transition_needs_dd0853ce_kfac5e071__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_transition_needs_dd0853ce_kfac5e071() -> Arc<Vec<Tstrata_types_StateNeed>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_transition_needs_dd0853ce_kfac5e071, k_strata_kernel_transition_needs_dd0853ce_kfac5e071__nm_init)) }

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0(mut cp_1: Tstd_Option_7beab53f, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_201: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = cp_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7beab53f::C0 => {
r_201 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
}
__nm_Tstd_Option_7beab53f::C1(__f0) => {
let mut v_2: Tstrata_types_TenantSchema;
v_2 = __f0;
r_201 = k_strata_kernel_transition_needs_dd0853ce_l_0_o0(a0, v_2);
}
_ => {
__nm_trap();
}
}
}
return r_201;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0_o0(mut a0: Tstrata_types_Intent, mut v_2: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_200: Tstd_Set_434a496e;
let mut r_201: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Intent::C1(__f0, __f1, __f2) => {
let mut v_5: Arc<Vec<Tstrata_types_SchemaChange>>;
v_5 = __f0.clone();
r_200 = k_strata_kernel_transition_needs_dd0853ce_l_0_o1(v_2, v_5);
}
__nm_Tstrata_types_Intent::C13(__f0, __f1) => {
let mut v_89: Tstrata_types_ObjectTypeId;
let mut v_90: Tstd_Map_53439446;
let mut t_91: Tstd_Set_434a496e;
v_89 = __f0.clone();
v_90 = __f1.clone();
t_91 = k_std_set_empty_e303dcfe();
r_200 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2, t_91, v_89, v_90);
}
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_92: Tstrata_types_ObjectTypeId;
let mut v_93: Tstrata_types_RecordId;
let mut v_94: Tstd_Map_53439446;
v_92 = __f0.clone();
v_93 = __f1.clone();
v_94 = __f2.clone();
r_200 = k_strata_kernel_transition_needs_dd0853ce_l_0_o2(v_92, v_93, v_2, v_94);
}
__nm_Tstrata_types_Intent::C15(__f0, __f1, __f2) => {
let mut v_114: Tstrata_types_ObjectTypeId;
let mut v_115: Tstrata_types_RecordId;
v_114 = __f0.clone();
v_115 = __f1.clone();
r_200 = k_strata_kernel_transition_needs_dd0853ce_l_0_o3(v_114, v_115, v_2);
}
__nm_Tstrata_types_Intent::C16(__f0, __f1, __f2, __f3, __f4) => {
let mut t_137: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_138: Tstd_Set_434a496e;
let mut t_139: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_140: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_141: Tstd_Set_434a496e;
t_137 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_138 = k_std_set_empty_e303dcfe();
t_139 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_140 = k_strata_kernel_erasure_needs_89af55e5_u(v_2, a0);
t_141 = k_std_set_of_array_e6506419_u(t_139, t_140);
r_200 = k_std_set_union_14dbc0a2_u(t_137, t_138, t_141);
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_147: Tstrata_types_TenantOperationId;
let mut v_148: Tstd_Map_7ba94ddd;
let mut t_150: Tstd_Set_434a496e;
v_147 = __f0.clone();
v_148 = __f1.clone();
t_150 = k_std_set_empty_e303dcfe();
r_200 = k_strata_kernel_operations_needs_ab004dea_u(v_2, v_147, v_148, t_150);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
let mut v_153: Tstrata_types_LedgerUnit;
let mut v_154: Tstrata_types_Timestamp;
let mut t_155: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_156: Tstd_Set_434a496e;
let mut t_157: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_158: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_159: Tstd_Set_434a496e;
v_153 = __f0.clone();
v_154 = __f1.clone();
t_155 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_156 = k_std_set_empty_e303dcfe();
t_157 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_158 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_153, v_154);
t_159 = k_std_set_of_array_e6506419_u(t_157, t_158);
r_200 = k_std_set_union_14dbc0a2_u(t_155, t_156, t_159);
}
__nm_Tstrata_types_Intent::C22(__f0, __f1) => {
let mut t_162: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_163: Tstd_Set_434a496e;
let mut t_164: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_165: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_166: Tstd_Set_434a496e;
t_162 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_163 = k_std_set_empty_e303dcfe();
t_164 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_165 = k_strata_kernel_retention_needs_28aea3e9_u(v_2, a0);
t_166 = k_std_set_of_array_e6506419_u(t_164, t_165);
r_200 = k_std_set_union_14dbc0a2_u(t_162, t_163, t_166);
}
__nm_Tstrata_types_Intent::C23(__f0, __f1) => {
let mut v_167: Tstrata_types_ObjectTypeId;
let mut v_168: Tstd_Option_9c2dd50d;
let mut t_169: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_170: Tstd_Set_434a496e;
let mut t_171: Big;
let mut t_172: u32;
let mut t_173: Tstrata_types_StateNeed;
v_167 = __f0.clone();
v_168 = __f1.clone();
t_169 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_170 = k_std_set_empty_e303dcfe();
t_171 = k_strata_kernel_erasure_BATCH_746b2774(0u8);
if (((__nm_blt(t_171.clone(), Big::S(0i64))) | (__nm_blt(Big::S(4294967295i64), t_171.clone())))) != 0 {
__nm_fail("strata.kernel.transition.needs", &*{"u32 out of range"});
} else {
}
t_172 = ((__nm_btos(t_171)) as u32);
t_173 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C3(v_167, v_168, t_172)) };
r_200 = k_std_set_insert_cc1161f9_u(t_169, t_170, t_173);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
let mut v_174: Tstrata_types_HeldChange;
let mut t_177: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_178: Tstd_Set_434a496e;
let mut t_179: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_180: Tstd_Option_7beab53f;
let mut t_181: Tstrata_types_Intent;
let mut t_182: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_183: Tstd_Set_434a496e;
v_174 = __f0.clone();
t_177 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_178 = k_std_set_empty_e303dcfe();
t_179 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_180 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_2)) };
t_181 = k_strata_kernel_holds_intent_of_c57e0e9d(v_174);
t_182 = k_strata_kernel_transition_needs_dd0853ce_u(t_180, t_181);
t_183 = k_std_set_of_array_e6506419_u(t_179, t_182);
r_200 = k_std_set_union_14dbc0a2_u(t_177, t_178, t_183);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
let mut v_184: Tstrata_types_HeldOperationId;
v_184 = __f0.clone();
r_200 = k_strata_kernel_transition_needs_dd0853ce_l_0_o4(v_2, v_184);
}
_ => {
r_200 = k_std_set_empty_e303dcfe();
}
}
}
r_201 = k_std_set_elements_51b64cf8(r_200);
return r_201;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0_o1(mut v_2: Tstrata_types_TenantSchema, mut v_5: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Set_434a496e {
let mut t_8: Tstrata_types_TenantSchema;
let mut t_10: u64;
let mut t_11: u64;
let mut x_14: Tstrata_types_TenantSchema;
let mut t_15: Tstd_Set_ea0251ef;
let mut x_16: Arc<Vec<Tstrata_types_ObjectTypeId>>;
let mut x_17: Tstd_Set_434a496e;
let mut t_18: Tstd_Set_434a496e;
let mut t_20: u64;
let mut t_21: u64;
let mut x_59: Tstd_Set_434a496e;
let mut t_60: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_61: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_62: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_63: Tstd_Set_434a496e;
let mut x_64: Tstd_Set_434a496e;
let mut x_65: Tstd_Set_434a496e;
let mut r_200: Tstd_Set_434a496e;
t_8 = v_2.clone();
t_10 = 0u64;
t_11 = (v_5.len() as u64);
'l_L_12: loop {
__nm_tick("strata.kernel.transition.needs");
let mut t_9: Tstrata_types_SchemaChange;
let mut t_13: Tstd_Tuple2_19b4253f;
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = v_5[__nm_ix(t_10)].clone();
t_13 = k_strata_kernel_transition_apply_change_fec3a354_u(t_8, t_9);
t_8 = t_13.f_1;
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
let mut t_19: Tstrata_types_ObjectTypeId;
let mut t_23: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_26: Tstd_Option_c840c1c2;
let mut r_39: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_40: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_41: Tstd_Option_c840c1c2;
let mut r_54: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_55: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_56: Tstrata_types_StateNeed;
let mut t_57: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_58: Tstd_Set_434a496e;
if ((((t_20) >= (t_21)) as u8)) != 0 {
break 'l_L_22;
} else {
}
t_19 = x_16[__nm_ix(t_20)].clone();
t_23 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_72d7be2b_u(t_25, v_2.f_1.clone(), t_19.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_39 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_27: Tstrata_types_ObjectTypeDef;
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_29: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_30: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_32: u64;
let mut t_33: u64;
v_27 = __f0;
t_28 = k_std_map_values_e3472a93(v_27.f_2);
t_29 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
t_30 = t_29;
t_32 = 0u64;
t_33 = (t_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.kernel.transition.needs");
let mut t_31: Tstrata_types_FieldDef;
let mut t_35: Tstd_Option_7c596d00;
let mut r_38: Arc<Vec<Tstrata_types_StateNeed>>;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = t_28[__nm_ix(t_32)].clone();
t_35 = k_strata_kernel_types_FieldType_ref_target_01044950(t_31.f_2);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_38 = t_30;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_36: Tstd_Tuple3_80823475;
let mut t_37: Tstrata_types_StateNeed;
v_36 = __f0;
t_37 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_36.f_0)) };
r_38 = { let mut __t = t_30; let __v = t_37; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_30 = r_38;
t_32 = (t_32).wrapping_add(1u64);
}
r_39 = t_30;
}
_ => {
__nm_trap();
}
}
}
t_40 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_72d7be2b_u(t_40, x_14.f_1.clone(), t_19.clone());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_54 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_42: Tstrata_types_ObjectTypeDef;
let mut t_43: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_44: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_45: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_47: u64;
let mut t_48: u64;
v_42 = __f0;
t_43 = k_std_map_values_e3472a93(v_42.f_2);
t_44 = k_strata_kernel_transition_needs_dd0853ce_kfac5e071();
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.kernel.transition.needs");
let mut t_46: Tstrata_types_FieldDef;
let mut t_50: Tstd_Option_7c596d00;
let mut r_53: Arc<Vec<Tstrata_types_StateNeed>>;
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
t_50 = k_strata_kernel_types_FieldType_ref_target_01044950(t_46.f_2);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7c596d00::C0 => {
r_53 = t_45;
}
__nm_Tstd_Option_7c596d00::C1(__f0) => {
let mut v_51: Tstd_Tuple3_80823475;
let mut t_52: Tstrata_types_StateNeed;
v_51 = __f0;
t_52 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(v_51.f_0)) };
r_53 = { let mut __t = t_45; let __v = t_52; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_45 = r_53;
t_47 = (t_47).wrapping_add(1u64);
}
r_54 = t_45;
}
_ => {
__nm_trap();
}
}
}
t_55 = k_std_array_concat_9cd32787_u(r_39, r_54);
t_56 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C2(t_19)) };
t_57 = { let mut __t = t_55; let __v = t_56; __nm_push("strata.kernel.transition.needs", &mut __t, __v); __t };
t_58 = k_std_set_of_array_e6506419_u(t_24, t_57);
t_18 = k_std_set_union_14dbc0a2_u(t_23, t_18, t_58);
t_20 = (t_20).wrapping_add(1u64);
}
x_59 = t_18;
t_60 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_61 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_62 = k_strata_kernel_ledger_schema_change_needs_d698a0c7(v_5.clone());
t_63 = k_std_set_of_array_e6506419_u(t_61, t_62);
x_64 = k_std_set_union_14dbc0a2_u(t_60, x_59, t_63);
x_65 = k_strata_kernel_summary_schema_change_need_46481072_u(v_2, x_14, x_64);
r_200 = k_strata_kernel_object_meta_removal_needs_b74e1e80_u(v_5, x_65);
return r_200;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0_o2(mut v_92: Tstrata_types_ObjectTypeId, mut v_93: Tstrata_types_RecordId, mut v_2: Tstrata_types_TenantSchema, mut v_94: Tstd_Map_53439446) -> Tstd_Set_434a496e {
let mut t_96: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_97: Tstd_Set_434a496e;
let mut t_98: Tstrata_types_StateNeed;
let mut x_99: Tstd_Set_434a496e;
let mut t_100: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_101: Tstd_Set_434a496e;
let mut t_102: Tstrata_types_StateNeed;
let mut t_103: Tstd_Set_434a496e;
let mut x_104: Tstd_Set_434a496e;
let mut t_105: Arc<Vec<Tstrata_kernel_computed_Dependent>>;
let mut t_106: Tstd_Set_434a496e;
let mut t_108: u64;
let mut t_109: u64;
let mut r_200: Tstd_Set_434a496e;
t_96 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_97 = k_std_set_empty_e303dcfe();
t_98 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_92.clone(), v_93.clone())) };
x_99 = k_std_set_insert_cc1161f9_u(t_96, t_97, t_98);
t_100 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_101 = k_std_set_empty_e303dcfe();
t_102 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_92.clone(), v_93.clone())) };
t_103 = k_std_set_insert_cc1161f9_u(t_100, t_101, t_102);
x_104 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2.clone(), t_103, v_92.clone(), v_94);
t_105 = k_strata_kernel_computed_dependents_75365040_u(v_2, v_92);
t_106 = x_104;
t_108 = 0u64;
t_109 = (t_105.len() as u64);
'l_L_110: loop {
__nm_tick("strata.kernel.transition.needs");
let mut t_107: Tstrata_kernel_computed_Dependent;
let mut t_111: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_112: Tstrata_types_Value;
let mut t_113: Tstrata_types_StateNeed;
if ((((t_108) >= (t_109)) as u8)) != 0 {
break 'l_L_110;
} else {
}
t_107 = t_105[__nm_ix(t_108)].clone();
t_111 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_112 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_93.clone())) };
t_113 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_107.f_0, t_107.f_1, t_112)) };
t_106 = k_std_set_insert_cc1161f9_u(t_111, t_106, t_113);
t_108 = (t_108).wrapping_add(1u64);
}
r_200 = t_106;
return r_200;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0_o3(mut v_114: Tstrata_types_ObjectTypeId, mut v_115: Tstrata_types_RecordId, mut v_2: Tstrata_types_TenantSchema) -> Tstd_Set_434a496e {
let mut t_117: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_118: Tstd_Set_434a496e;
let mut t_119: Tstrata_types_StateNeed;
let mut x_120: Tstd_Set_434a496e;
let mut t_121: Arc<Vec<Tstd_Tuple3_1c1ab26c>>;
let mut t_122: Tstd_Set_434a496e;
let mut t_124: u64;
let mut t_125: u64;
let mut r_200: Tstd_Set_434a496e;
t_117 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_118 = k_std_set_empty_e303dcfe();
t_119 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C0(v_114.clone(), v_115.clone())) };
x_120 = k_std_set_insert_cc1161f9_u(t_117, t_118, t_119);
t_121 = k_strata_kernel_schema_TenantSchema_referr_3cb62d2c_u(v_2, v_114);
t_122 = x_120;
t_124 = 0u64;
t_125 = (t_121.len() as u64);
'l_L_126: loop {
__nm_tick("strata.kernel.transition.needs");
let mut t_123: Tstd_Tuple3_1c1ab26c;
let mut t_127: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_128: Tstrata_types_ObjectTypeId;
let mut t_129: Tstrata_types_FieldId;
let mut t_130: Tstrata_types_Value;
let mut t_131: Tstrata_types_StateNeed;
if ((((t_124) >= (t_125)) as u8)) != 0 {
break 'l_L_126;
} else {
}
t_123 = t_121[__nm_ix(t_124)].clone();
t_127 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_128 = t_123.f_0.f_0;
t_129 = t_123.f_1.f_0;
t_130 = Tstrata_types_Value { v: Arc::new(__nm_Tstrata_types_Value::C5(v_115.clone())) };
t_131 = Tstrata_types_StateNeed { v: Arc::new(__nm_Tstrata_types_StateNeed::C1(t_128, t_129, t_130)) };
t_122 = k_std_set_insert_cc1161f9_u(t_127, t_122, t_131);
t_124 = (t_124).wrapping_add(1u64);
}
r_200 = t_122;
return r_200;
}

pub fn k_strata_kernel_transition_needs_dd0853ce_l_0_o4(mut v_2: Tstrata_types_TenantSchema, mut v_184: Tstrata_types_HeldOperationId) -> Tstd_Set_434a496e {
let mut t_188: Tstd_Option_2fb2b9a5;
let mut r_196: Tstd_Set_434a496e;
let mut r_200: Tstd_Set_434a496e;
t_188 = k_strata_kernel_holds_needs_of_f44f386c_u(v_2.clone(), v_184);
{ let __nm_s = t_188;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_196 = k_std_set_empty_e303dcfe();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
let mut v_189: Tstrata_types_Intent;
let mut t_190: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_191: Tstd_Set_434a496e;
let mut t_192: Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>;
let mut t_193: Tstd_Option_7beab53f;
let mut t_194: Arc<Vec<Tstrata_types_StateNeed>>;
let mut t_195: Tstd_Set_434a496e;
v_189 = __f0;
t_190 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_191 = k_std_set_empty_e303dcfe();
t_192 = { (Arc::new(move |_a0: Tstrata_types_StateNeed| -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering> { k_strata_types_StateNeed_cmp_7f06c922(_a0) }) as Arc<dyn Fn(Tstrata_types_StateNeed) -> Arc<dyn Fn(Tstrata_types_StateNeed) -> Tstd_Ordering>>) };
t_193 = Tstd_Option_7beab53f { v: Arc::new(__nm_Tstd_Option_7beab53f::C1(v_2)) };
t_194 = k_strata_kernel_transition_needs_dd0853ce_u(t_193, v_189);
t_195 = k_std_set_of_array_e6506419_u(t_192, t_194);
r_196 = k_std_set_union_14dbc0a2_u(t_190, t_191, t_195);
}
_ => {
__nm_trap();
}
}
}
r_200 = r_196;
return r_200;
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Intent| -> Arc<Vec<Tstrata_types_StateNeed>> { k_strata_kernel_transition_refine_needs_69ac52d8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>>>) };
}

fn k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9__nm_init() -> Arc<Vec<Tstrata_types_StateNeed>> {
return Arc::new(Vec::<Tstrata_types_StateNeed>::new());
}

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9() -> Arc<Vec<Tstrata_types_StateNeed>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9, k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9__nm_init)) }

pub fn k_strata_kernel_transition_refine_needs_69ac52d8_l_0(mut cp_1: Tstrata_types_State, mut a0: Tstrata_types_Intent) -> Arc<Vec<Tstrata_types_StateNeed>> {
let mut r_93: Arc<Vec<Tstrata_types_StateNeed>>;
{ let __nm_s = cp_1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6085bea9::C0 => {
r_93 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstd_Option_6085bea9::C1(__f0) => {
let mut v_2: Tstrata_types_TenantState;
let mut r_92: Arc<Vec<Tstrata_types_StateNeed>>;
v_2 = __f0.clone();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Intent::C14(__f0, __f1, __f2, __f3) => {
let mut v_33: Tstrata_types_ObjectTypeId;
let mut v_34: Tstrata_types_RecordId;
let mut v_35: Tstd_Map_53439446;
let mut t_37: Tstd_Option_f8e46209;
let mut r_53: Arc<Vec<Tstrata_types_StateNeed>>;
v_33 = __f0;
v_34 = __f1;
v_35 = __f2;
t_37 = k_strata_kernel_state_TenantState_record_0f3416b9_u(v_2.clone(), v_33.clone(), v_34);
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f8e46209::C0 => {
r_53 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstd_Option_f8e46209::C1(__f0) => {
let mut v_38: Tstrata_types_Record;
let mut t_39: Arc<Vec<Tstd_Tuple2_dbd99d95>>;
let mut t_40: Tstd_Map_53439446;
let mut t_42: u64;
let mut t_43: u64;
let mut x_50: Tstd_Map_53439446;
let mut x_51: Tstd_Set_434a496e;
let mut t_52: Tstd_Set_434a496e;
v_38 = __f0;
t_39 = k_std_map_entries_53c3aff2(v_35);
t_40 = v_38.f_6;
t_42 = 0u64;
t_43 = (t_39.len() as u64);
'l_L_44: loop {
__nm_tick("strata.kernel.transition.refine_needs");
let mut t_41: Tstd_Tuple2_dbd99d95;
let mut t_45: u8;
let mut t_46: u8;
let mut r_49: Tstd_Map_53439446;
if ((((t_42) >= (t_43)) as u8)) != 0 {
break 'l_L_44;
} else {
}
t_41 = t_39[__nm_ix(t_42)].clone();
t_45 = k_strata_kernel_types_Value_is_null_1f043704(t_41.f_1.clone());
t_46 = ((t_45) ^ (1u8));
if (t_46) != 0 {
let mut t_47: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_47 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_49 = k_std_map_insert_a112722b_u(t_47, t_40, t_41.f_0, t_41.f_1);
} else {
let mut t_48: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
t_48 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_49 = k_std_map_remove_2e3a8cee_u(t_48, t_40, t_41.f_0);
}
t_40 = r_49;
t_42 = (t_42).wrapping_add(1u64);
}
x_50 = t_40;
x_51 = k_std_set_empty_e303dcfe();
t_52 = k_strata_kernel_transition_field_needs_1e1a2bd2_u(v_2.f_5, x_51, v_33, x_50);
r_53 = k_std_set_elements_51b64cf8(t_52);
}
_ => {
__nm_trap();
}
}
}
r_92 = r_53;
}
__nm_Tstrata_types_Intent::C18(__f0, __f1, __f2) => {
let mut v_67: Tstrata_types_TenantOperationId;
let mut v_68: Tstd_Map_7ba94ddd;
v_67 = __f0;
v_68 = __f1;
r_92 = k_strata_kernel_operations_refine_needs_94e8277f_u(v_2, v_67, v_68);
}
__nm_Tstrata_types_Intent::C19(__f0) => {
let mut v_70: Arc<Vec<Tstrata_types_LedgerPostingRequest>>;
v_70 = __f0;
r_92 = k_strata_kernel_ledger_intent_needs_b95cc166_u(v_2.f_0, v_70);
}
__nm_Tstrata_types_Intent::C20(__f0) => {
let mut v_71: Tstrata_types_LedgerTransaction;
v_71 = __f0;
r_92 = k_strata_kernel_ledger_transaction_needs_cf09ba1a_u(v_2.f_0, v_71);
}
__nm_Tstrata_types_Intent::C21(__f0, __f1) => {
let mut v_72: Tstrata_types_LedgerUnit;
let mut v_73: Tstrata_types_Timestamp;
v_72 = __f0;
v_73 = __f1;
r_92 = k_strata_kernel_ledger_expiry_needs_eeb9dc85_u(v_72, v_73);
}
__nm_Tstrata_types_Intent::C24(__f0, __f1, __f2) => {
let mut v_78: Tstrata_types_HeldChange;
let mut t_81: Tstrata_types_Intent;
v_78 = __f0;
t_81 = k_strata_kernel_holds_intent_of_c57e0e9d(v_78);
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, t_81);
}
__nm_Tstrata_types_Intent::C25(__f0, __f1, __f2, __f3) => {
let mut v_82: Tstrata_types_HeldOperationId;
let mut t_86: Tstd_Option_2fb2b9a5;
let mut r_88: Arc<Vec<Tstrata_types_StateNeed>>;
v_82 = __f0;
t_86 = k_strata_kernel_holds_needs_of_f44f386c_u(v_2.f_5, v_82);
{ let __nm_s = t_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_2fb2b9a5::C0 => {
r_88 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
}
__nm_Tstd_Option_2fb2b9a5::C1(__f0) => {
let mut v_87: Tstrata_types_Intent;
v_87 = __f0;
r_88 = k_strata_kernel_transition_refine_needs_69ac52d8_u(cp_1, v_87);
}
_ => {
__nm_trap();
}
}
}
r_92 = r_88;
}
_ => {
r_92 = k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9();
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
return r_93;
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateRequest| -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> { k_strata_kernel_world_World_aggregate_6bc9652f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_0(mut cp_5: Tstrata_kernel_world_World, mut a0: Tstrata_types_AggregateRequest) -> Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24> {
return { let __c0 = cp_5; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Context| -> Tstrata_types_Result_3a3c1d24 { k_strata_kernel_world_World_aggregate_6bc9652f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24>) };
}

pub fn k_strata_kernel_world_World_aggregate_6bc9652f_l_1(mut cp_2: Tstrata_kernel_world_World, mut cp_4: Tstrata_types_AggregateRequest, mut a0: Tstrata_types_Context) -> Tstrata_types_Result_3a3c1d24 {
let mut t_3: Tstrata_types_State;
t_3 = k_strata_kernel_world_World_state_187bb2af_u(cp_2, a0.f_0.clone());
return k_strata_kernel_aggregates_run_aae142fb_u(t_3, cp_4, a0);
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17(mut a0: Tstrata_kernel_world_World) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<String> { k_strata_kernel_world_World_tenant_hash_a419df17_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<String>>) };
}

pub fn k_strata_kernel_world_World_tenant_hash_a419df17_l_0(mut cp_2: Tstrata_kernel_world_World, mut a0: Tstrata_types_TenantId) -> Arc<String> {
let mut t_1: Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>;
let mut t_3: Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_6085bea9;
let mut t_5: Tstrata_types_Json;
t_1 = { (Arc::new(move |_a0: Tstrata_types_TenantState| -> Tstrata_types_Json { k_strata_kernel_json_types_TenantState_92d187fb(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantState) -> Tstrata_types_Json>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering> { k_strata_types_TenantId_cmp_d2fee46c(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_ed2bccf9_u(t_3, cp_2.f_0, a0);
t_5 = k_strata_kernel_json_option_e916e3b3_u(t_1, t_4);
return k_strata_kernel_canon_hash_of_d98d0076(t_5);
}

struct __nm_Ks {
__nm_c0b418dca518a5a36: std::cell::RefCell<Option<Tstd_Option_156801cc>>,
__nm_c0d953897f424f640: std::cell::RefCell<Option<Tstrata_kernel_segments_Locate>>,
__nm_c0dea5eb309ec0d97: std::cell::RefCell<Option<Tstd_Option_9c2dd50d>>,
__nm_c0eb429d6e86eaeb8: std::cell::RefCell<Option<Tstrata_kernel_segments_CountPlan>>,
__nm_c1094cfaf83fb3079: std::cell::RefCell<Option<Tstd_Option_deb35bda>>,
__nm_c1a0de76569eee8d8: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c1b702981a87e507f: std::cell::RefCell<Option<Tstd_Option_960e8fd3>>,
__nm_c1fc3093bbf8bbf02: std::cell::RefCell<Option<Tstd_Option_b2614e51>>,
__nm_c23da749e11f1c0d4: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c2986d3af662507f1: std::cell::RefCell<Option<Tstrata_types_SettingLevel>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c303f021520f9ea7d: std::cell::RefCell<Option<Tstrata_types_SegmentReason>>,
__nm_c32259c4b779414b1: std::cell::RefCell<Option<Tstd_Option_52fe3950>>,
__nm_c3a200ee3b5f2ff79: std::cell::RefCell<Option<Tstrata_kernel_segments_BatchScope>>,
__nm_c3da3b07290ff0df4: std::cell::RefCell<Option<Tstd_Option_083e88ae>>,
__nm_c40fe626116957586: std::cell::RefCell<Option<Tstd_Option_0e9265c3>>,
__nm_c413ac458c7895ab9: std::cell::RefCell<Option<Tstrata_kernel_segments_CountPlan>>,
__nm_c41e15088c5fb4105: std::cell::RefCell<Option<Tstrata_types_SegmentReason>>,
__nm_c565af3e4c61071da: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c5840282fcc5a4c2a: std::cell::RefCell<Option<Tstrata_types_SegmentDirection>>,
__nm_c641457c101064e06: std::cell::RefCell<Option<Tstd_Option_1e1b3699>>,
__nm_c6a9e8e51cbb18f01: std::cell::RefCell<Option<Tstd_Option_e247e6e2>>,
__nm_c6e8df2c6c5b96548: std::cell::RefCell<Option<Tstd_Option_a43afa2c>>,
__nm_c7b2276ccfbf317bf: std::cell::RefCell<Option<Tstd_Option_e029f5cd>>,
__nm_c80391f55008301ea: std::cell::RefCell<Option<Tstd_Option_dc91a3d8>>,
__nm_c809350a0c7113943: std::cell::RefCell<Option<Tstd_Option_414b82b7>>,
__nm_c88beddbe8b98bf5e: std::cell::RefCell<Option<Tstd_Option_c96297e8>>,
__nm_c947d714529e2378c: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c96f629b3518b08f7: std::cell::RefCell<Option<Tstrata_types_FieldType>>,
__nm_c97035f51633705e8: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_c99d0c1fe876cd729: std::cell::RefCell<Option<Tstd_Option_fc93d43d>>,
__nm_ca8231c7caa815614: std::cell::RefCell<Option<Tstd_Option_987ee14d>>,
__nm_caef44d0f6b8c03c3: std::cell::RefCell<Option<Tstrata_kernel_segments_BatchScope>>,
__nm_cb1d241b013f35d5f: std::cell::RefCell<Option<Tstrata_kernel_settings_Refinement>>,
__nm_cbd20a4116759aed0: std::cell::RefCell<Option<Tstrata_types_Coverage>>,
__nm_cbde3cbe25a328e16: std::cell::RefCell<Option<Tstrata_types_SegmentReason>>,
__nm_cc7bcbcda3c2642e2: std::cell::RefCell<Option<Tstrata_types_SegmentDirection>>,
__nm_cc98479472dc3784f: std::cell::RefCell<Option<Tstrata_kernel_segments_Locate>>,
__nm_cd45c37d19150083a: std::cell::RefCell<Option<Tstd_Option_bf1896d2>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_ce70b61e8b007f039: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cefbc2a72cbe42ef0: std::cell::RefCell<Option<Tstrata_types_SegmentReason>>,
__nm_cf0c71234f1891674: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cf1311f71696000e6: std::cell::RefCell<Option<Tstd_Option_6699705b>>,
__nm_cfa2c4bd5bbabe6f5: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_cfff64f15c99268f9: std::cell::RefCell<Option<Tstrata_types_ErrorKind>>,
__nm_t01f5e55f7720c9a0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t062963d75ad2eef2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0a940f946860b811: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0bf40e7f8f914d04: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0f2f470e5d0feca7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t108b92c986470008: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13eb08c708c5e6dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1c3c8f40de219f9f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t275b022939451c39: std::cell::RefCell<Option<Arc<String>>>,
__nm_t27b2cf6447c93c30: std::cell::RefCell<Option<Arc<String>>>,
__nm_t346e500ba4e01e42: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3d7c5c8d36da0981: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3eda2a9fd24a7fb8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t44f6d0dd5c543c84: std::cell::RefCell<Option<Arc<String>>>,
__nm_t47343ad7abebc12b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4a1c0f1a73171802: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4c45aeaa2a7b870d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t552098c326301b0a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t65e27d27df0983a1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t67beea24ab527842: std::cell::RefCell<Option<Arc<String>>>,
__nm_t67e09e3bc449485a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6fa455d318db8c00: std::cell::RefCell<Option<Arc<String>>>,
__nm_t73e1ba5feb5a9c4d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75f6320ee78f4a0d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t76cd6a221d564827: std::cell::RefCell<Option<Arc<String>>>,
__nm_t85b1b17709a40fd4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8c5551982c332d59: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95eb1de9c4d657e3: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta18ea8011c6605d2: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta8cf09604b3cfd57: std::cell::RefCell<Option<Arc<String>>>,
__nm_taac509641a5f53cd: std::cell::RefCell<Option<Arc<String>>>,
__nm_taf87eebab939275c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb1326d1cf3250c33: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbb9e5673ecb28aea: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4cf7be330241886: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc53076276e0c0460: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc6bbfd415a680969: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc806c515b1fbbe8c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tceb0d163006e63b0: std::cell::RefCell<Option<Arc<String>>>,
__nm_td54699e62030e0da: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaee0b50f34e07cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_te3b5c86578d7126f: std::cell::RefCell<Option<Arc<String>>>,
__nm_te56148e6b832cf08: std::cell::RefCell<Option<Arc<String>>>,
__nm_te73d67b006f8aaa1: std::cell::RefCell<Option<Arc<String>>>,
__nm_te7b257e2d2649f3e: std::cell::RefCell<Option<Arc<String>>>,
__nm_te8eecef5fe33f48d: std::cell::RefCell<Option<Arc<String>>>,
__nm_te956c325725574be: std::cell::RefCell<Option<Arc<String>>>,
__nm_tea8f853c85deede8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tecbb2ffbf6e98783: std::cell::RefCell<Option<Arc<String>>>,
__nm_teea0566309b0d770: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf04213134e2030ff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf77c21fd4f871fab: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb432ed515d34abe: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfc34a0bdcc02a83b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfc5f0700e635ef07: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e: std::cell::RefCell<Option<Tstrata_kernel_segments_Evaluation>>,
k_strata_kernel_segments_decide_targets_b0650388_k95abd524: std::cell::RefCell<Option<Tstrata_kernel_segments_Decided>>,
k_strata_kernel_segments_define_33ed1fd6_k00164bb4: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SegmentId>>>>,
k_strata_kernel_segments_define_33ed1fd6_k300ce344: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>>,
k_strata_kernel_segments_define_33ed1fd6_k3467e6c8: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Seen>>>>,
k_strata_kernel_segments_define_33ed1fd6_k470a6f27: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_WakeChange>>>>,
k_strata_kernel_segments_define_33ed1fd6_k549c388a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_PrincipalId>>>>,
k_strata_kernel_segments_define_33ed1fd6_k58b24510: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Segment>>>>,
k_strata_kernel_segments_define_33ed1fd6_k955d1e8a: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_MembershipChange>>>>,
k_strata_kernel_segments_define_33ed1fd6_kd35117e6: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_34d9bee5>>>>,
k_strata_kernel_segments_define_33ed1fd6_ke88b65cb: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_BatchChange>>>>,
k_strata_kernel_segments_define_33ed1fd6_kf6b7092b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_segments_definer_problems_777608ef_kc05578d3: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155: std::cell::RefCell<Option<Arc<Vec<Big>>>>,
k_strata_kernel_segments_draft_875a5cd2_k12528586: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_segments_draft_875a5cd2_ke9f16488: std::cell::RefCell<Option<Arc<Vec<u8>>>>,
k_strata_kernel_segments_erase_1b633f24_k263f0687: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_34d9bee5>>>>,
k_strata_kernel_segments_erase_1b633f24_k480b9931: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SegmentId>>>>,
k_strata_kernel_segments_erase_1b633f24_k982b771a: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Segment>>>>,
k_strata_kernel_segments_erase_1b633f24_k9fc50e2f: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_PrincipalId>>>>,
k_strata_kernel_segments_erase_1b633f24_kb1ecb953: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_BatchChange>>>>,
k_strata_kernel_segments_erase_1b633f24_keca5d2fb: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Seen>>>>,
k_strata_kernel_segments_erase_1b633f24_kefa5c144: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>>,
k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2: std::cell::RefCell<Option<Tstrata_types_Result_0fb4ac60>>,
k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_segments_member_visible_1e130fae_k00133346: std::cell::RefCell<Option<Tstrata_types_Result_c4a3b3f7>>,
k_strata_kernel_segments_member_visible_1e130fae_kf5598abd: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_FieldId>>>>,
k_strata_kernel_segments_members_page_2520b934_k10d23ef7: std::cell::RefCell<Option<Tstrata_types_Result_26c40adc>>,
k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SegmentSummary>>>>,
k_strata_kernel_segments_needs_for_3c15394f_kb16e7134: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_StateNeed>>>>,
k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd: std::cell::RefCell<Option<Arc<Vec<i64>>>>,
k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb: std::cell::RefCell<Option<Tstd_Tuple2_8a3fb8e3>>,
k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d: std::cell::RefCell<Option<Tstd_Tuple2_a9e8399a>>,
k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_PrincipalId>>>>,
k_strata_kernel_segments_preview_d431df6f_k95a190eb: std::cell::RefCell<Option<Tstrata_types_Result_957c1b66>>,
k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_segments_record_needs_61eed0a7_kd184039e: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Target>>>>,
k_strata_kernel_segments_record_needs_61eed0a7_keec233f5: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Segment>>>>,
k_strata_kernel_segments_remove_68458c0f_k08d892ad: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_BatchChange>>>>,
k_strata_kernel_segments_remove_68458c0f_k1188b926: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SegmentId>>>>,
k_strata_kernel_segments_remove_68458c0f_k16161451: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_WakeChange>>>>,
k_strata_kernel_segments_remove_68458c0f_k526fc211: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>>,
k_strata_kernel_segments_remove_68458c0f_k609ad3f1: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Segment>>>>,
k_strata_kernel_segments_remove_68458c0f_k64291a68: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Seen>>>>,
k_strata_kernel_segments_remove_68458c0f_k755713aa: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_34d9bee5>>>>,
k_strata_kernel_segments_remove_68458c0f_ka9807dc5: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_segments_remove_68458c0f_kf5f4638a: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_PrincipalId>>>>,
k_strata_kernel_segments_remove_68458c0f_kfd906361: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_MembershipChange>>>>,
k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_BatchChange>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_SegmentEvent>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Segment>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_WakeChange>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k83287101: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_MembershipChange>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_PrincipalId>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_34d9bee5>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_SegmentId>>>>,
k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Seen>>>>,
k_strata_kernel_segments_targets_99f1badf_k4b77520a: std::cell::RefCell<Option<Tstd_Tuple2_9fae6ad9>>,
k_strata_kernel_segments_targets_99f1badf_k950ebdc1: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_segments_Batch>>>>,
k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf: std::cell::RefCell<Option<Arc<Vec<Tstrata_kernel_settings_CopyDependency>>>>,
k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Check>>>>,
k_strata_kernel_summary_may_see_f194e755_ka7175508: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_kernel_summary_plan_bceb590f_k14981c61: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_summary_plan_bceb590f_k2ee720e6: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_summary_plan_bceb590f_k46b80176: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_summary_plan_bceb590f_k5693a557: std::cell::RefCell<Option<Tstd_Tuple2_cb990376>>,
k_strata_kernel_summary_plan_bceb590f_k9a6580e8: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_summary_plan_bceb590f_ka64ede2a: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
k_strata_kernel_summary_plan_bceb590f_kec687b1e: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_kernel_transition_needs_dd0853ce_kfac5e071: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_StateNeed>>>>,
k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_StateNeed>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0b418dca518a5a36: std::cell::RefCell::new(None), __nm_c0d953897f424f640: std::cell::RefCell::new(None), __nm_c0dea5eb309ec0d97: std::cell::RefCell::new(None), __nm_c0eb429d6e86eaeb8: std::cell::RefCell::new(None), __nm_c1094cfaf83fb3079: std::cell::RefCell::new(None), __nm_c1a0de76569eee8d8: std::cell::RefCell::new(None), __nm_c1b702981a87e507f: std::cell::RefCell::new(None), __nm_c1fc3093bbf8bbf02: std::cell::RefCell::new(None), __nm_c23da749e11f1c0d4: std::cell::RefCell::new(None), __nm_c2986d3af662507f1: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c303f021520f9ea7d: std::cell::RefCell::new(None), __nm_c32259c4b779414b1: std::cell::RefCell::new(None), __nm_c3a200ee3b5f2ff79: std::cell::RefCell::new(None), __nm_c3da3b07290ff0df4: std::cell::RefCell::new(None), __nm_c40fe626116957586: std::cell::RefCell::new(None), __nm_c413ac458c7895ab9: std::cell::RefCell::new(None), __nm_c41e15088c5fb4105: std::cell::RefCell::new(None), __nm_c565af3e4c61071da: std::cell::RefCell::new(None), __nm_c5840282fcc5a4c2a: std::cell::RefCell::new(None), __nm_c641457c101064e06: std::cell::RefCell::new(None), __nm_c6a9e8e51cbb18f01: std::cell::RefCell::new(None), __nm_c6e8df2c6c5b96548: std::cell::RefCell::new(None), __nm_c7b2276ccfbf317bf: std::cell::RefCell::new(None), __nm_c80391f55008301ea: std::cell::RefCell::new(None), __nm_c809350a0c7113943: std::cell::RefCell::new(None), __nm_c88beddbe8b98bf5e: std::cell::RefCell::new(None), __nm_c947d714529e2378c: std::cell::RefCell::new(None), __nm_c96f629b3518b08f7: std::cell::RefCell::new(None), __nm_c97035f51633705e8: std::cell::RefCell::new(None), __nm_c99d0c1fe876cd729: std::cell::RefCell::new(None), __nm_ca8231c7caa815614: std::cell::RefCell::new(None), __nm_caef44d0f6b8c03c3: std::cell::RefCell::new(None), __nm_cb1d241b013f35d5f: std::cell::RefCell::new(None), __nm_cbd20a4116759aed0: std::cell::RefCell::new(None), __nm_cbde3cbe25a328e16: std::cell::RefCell::new(None), __nm_cc7bcbcda3c2642e2: std::cell::RefCell::new(None), __nm_cc98479472dc3784f: std::cell::RefCell::new(None), __nm_cd45c37d19150083a: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_ce70b61e8b007f039: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cefbc2a72cbe42ef0: std::cell::RefCell::new(None), __nm_cf0c71234f1891674: std::cell::RefCell::new(None), __nm_cf1311f71696000e6: std::cell::RefCell::new(None), __nm_cfa2c4bd5bbabe6f5: std::cell::RefCell::new(None), __nm_cfff64f15c99268f9: std::cell::RefCell::new(None), __nm_t01f5e55f7720c9a0: std::cell::RefCell::new(None), __nm_t062963d75ad2eef2: std::cell::RefCell::new(None), __nm_t0a940f946860b811: std::cell::RefCell::new(None), __nm_t0bf40e7f8f914d04: std::cell::RefCell::new(None), __nm_t0f2f470e5d0feca7: std::cell::RefCell::new(None), __nm_t108b92c986470008: std::cell::RefCell::new(None), __nm_t13eb08c708c5e6dc: std::cell::RefCell::new(None), __nm_t1c3c8f40de219f9f: std::cell::RefCell::new(None), __nm_t275b022939451c39: std::cell::RefCell::new(None), __nm_t27b2cf6447c93c30: std::cell::RefCell::new(None), __nm_t346e500ba4e01e42: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t3d7c5c8d36da0981: std::cell::RefCell::new(None), __nm_t3eda2a9fd24a7fb8: std::cell::RefCell::new(None), __nm_t44f6d0dd5c543c84: std::cell::RefCell::new(None), __nm_t47343ad7abebc12b: std::cell::RefCell::new(None), __nm_t4a1c0f1a73171802: std::cell::RefCell::new(None), __nm_t4c45aeaa2a7b870d: std::cell::RefCell::new(None), __nm_t552098c326301b0a: std::cell::RefCell::new(None), __nm_t65e27d27df0983a1: std::cell::RefCell::new(None), __nm_t67beea24ab527842: std::cell::RefCell::new(None), __nm_t67e09e3bc449485a: std::cell::RefCell::new(None), __nm_t6fa455d318db8c00: std::cell::RefCell::new(None), __nm_t73e1ba5feb5a9c4d: std::cell::RefCell::new(None), __nm_t75f6320ee78f4a0d: std::cell::RefCell::new(None), __nm_t76cd6a221d564827: std::cell::RefCell::new(None), __nm_t85b1b17709a40fd4: std::cell::RefCell::new(None), __nm_t8c5551982c332d59: std::cell::RefCell::new(None), __nm_t95eb1de9c4d657e3: std::cell::RefCell::new(None), __nm_ta18ea8011c6605d2: std::cell::RefCell::new(None), __nm_ta8cf09604b3cfd57: std::cell::RefCell::new(None), __nm_taac509641a5f53cd: std::cell::RefCell::new(None), __nm_taf87eebab939275c: std::cell::RefCell::new(None), __nm_tb1326d1cf3250c33: std::cell::RefCell::new(None), __nm_tbb9e5673ecb28aea: std::cell::RefCell::new(None), __nm_tc4cf7be330241886: std::cell::RefCell::new(None), __nm_tc53076276e0c0460: std::cell::RefCell::new(None), __nm_tc6bbfd415a680969: std::cell::RefCell::new(None), __nm_tc806c515b1fbbe8c: std::cell::RefCell::new(None), __nm_tceb0d163006e63b0: std::cell::RefCell::new(None), __nm_td54699e62030e0da: std::cell::RefCell::new(None), __nm_tdaee0b50f34e07cb: std::cell::RefCell::new(None), __nm_te3b5c86578d7126f: std::cell::RefCell::new(None), __nm_te56148e6b832cf08: std::cell::RefCell::new(None), __nm_te73d67b006f8aaa1: std::cell::RefCell::new(None), __nm_te7b257e2d2649f3e: std::cell::RefCell::new(None), __nm_te8eecef5fe33f48d: std::cell::RefCell::new(None), __nm_te956c325725574be: std::cell::RefCell::new(None), __nm_tea8f853c85deede8: std::cell::RefCell::new(None), __nm_tecbb2ffbf6e98783: std::cell::RefCell::new(None), __nm_teea0566309b0d770: std::cell::RefCell::new(None), __nm_tf04213134e2030ff: std::cell::RefCell::new(None), __nm_tf77c21fd4f871fab: std::cell::RefCell::new(None), __nm_tfb432ed515d34abe: std::cell::RefCell::new(None), __nm_tfc34a0bdcc02a83b: std::cell::RefCell::new(None), __nm_tfc5f0700e635ef07: std::cell::RefCell::new(None), k_strata_kernel_segments_decide_targets_b0650388_k70f5f03e: std::cell::RefCell::new(None), k_strata_kernel_segments_decide_targets_b0650388_k95abd524: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k00164bb4: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k300ce344: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k3467e6c8: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k470a6f27: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k549c388a: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k58b24510: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_k955d1e8a: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_kd35117e6: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_ke88b65cb: std::cell::RefCell::new(None), k_strata_kernel_segments_define_33ed1fd6_kf6b7092b: std::cell::RefCell::new(None), k_strata_kernel_segments_definer_problems_777608ef_kc05578d3: std::cell::RefCell::new(None), k_strata_kernel_segments_derive_segment_id_5a47b808_k54abbde8: std::cell::RefCell::new(None), k_strata_kernel_segments_derive_segment_id_5a47b808_kc0847155: std::cell::RefCell::new(None), k_strata_kernel_segments_draft_875a5cd2_k12528586: std::cell::RefCell::new(None), k_strata_kernel_segments_draft_875a5cd2_ke9f16488: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_k263f0687: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_k480b9931: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_k982b771a: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_k9fc50e2f: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_kb1ecb953: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_keca5d2fb: std::cell::RefCell::new(None), k_strata_kernel_segments_erase_1b633f24_kefa5c144: std::cell::RefCell::new(None), k_strata_kernel_segments_locate_b6f1ef24_k48ec0fa2: std::cell::RefCell::new(None), k_strata_kernel_segments_may_read_members_0d65a689_k41bb8f2b: std::cell::RefCell::new(None), k_strata_kernel_segments_member_visible_1e130fae_k00133346: std::cell::RefCell::new(None), k_strata_kernel_segments_member_visible_1e130fae_kf5598abd: std::cell::RefCell::new(None), k_strata_kernel_segments_members_page_2520b934_k10d23ef7: std::cell::RefCell::new(None), k_strata_kernel_segments_my_segments_b2816875_kfc89d8fd: std::cell::RefCell::new(None), k_strata_kernel_segments_needs_for_3c15394f_kb16e7134: std::cell::RefCell::new(None), k_strata_kernel_segments_next_wake_42d6cef9_k1aa391cd: std::cell::RefCell::new(None), k_strata_kernel_segments_plan_change_7c6bc03f_k5526c0eb: std::cell::RefCell::new(None), k_strata_kernel_segments_plan_change_7c6bc03f_k7b896c9d: std::cell::RefCell::new(None), k_strata_kernel_segments_plan_change_7c6bc03f_kf12a3c10: std::cell::RefCell::new(None), k_strata_kernel_segments_preview_d431df6f_k95a190eb: std::cell::RefCell::new(None), k_strata_kernel_segments_principal_field_p_ce588556_ke0fe3b91: std::cell::RefCell::new(None), k_strata_kernel_segments_record_needs_61eed0a7_kd184039e: std::cell::RefCell::new(None), k_strata_kernel_segments_record_needs_61eed0a7_keec233f5: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k08d892ad: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k1188b926: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k16161451: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k526fc211: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k609ad3f1: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k64291a68: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_k755713aa: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_ka9807dc5: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_kf5f4638a: std::cell::RefCell::new(None), k_strata_kernel_segments_remove_68458c0f_kfd906361: std::cell::RefCell::new(None), k_strata_kernel_segments_schema_change_pro_41fe6d64_k16a57597: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k4bada0e8: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k596d1cac: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k5aca81d1: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k7e94e0d2: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k83287101: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k8398e3d2: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_k9cbefac1: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_kc02a7f02: std::cell::RefCell::new(None), k_strata_kernel_segments_skip_refresh_01351cbc_kc1a5dd71: std::cell::RefCell::new(None), k_strata_kernel_segments_targets_99f1badf_k4b77520a: std::cell::RefCell::new(None), k_strata_kernel_segments_targets_99f1badf_k950ebdc1: std::cell::RefCell::new(None), k_strata_kernel_settings_copy_dependencies_b1d0a440_kf69472bf: std::cell::RefCell::new(None), k_strata_kernel_settings_resolve_for_with_10a75151_kb783ebc0: std::cell::RefCell::new(None), k_strata_kernel_summary_may_see_f194e755_ka7175508: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_k14981c61: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_k2ee720e6: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_k46b80176: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_k5693a557: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_k9a6580e8: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_ka64ede2a: std::cell::RefCell::new(None), k_strata_kernel_summary_plan_bceb590f_kec687b1e: std::cell::RefCell::new(None), k_strata_kernel_transition_needs_dd0853ce_kfac5e071: std::cell::RefCell::new(None), k_strata_kernel_transition_refine_needs_69ac52d8_k467177b9: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0b418dca518a5a36() -> Tstd_Option_156801cc { __NM_KS.with(|k| __nm_kget(&k.__nm_c0b418dca518a5a36, || Tstd_Option_156801cc { v: Arc::new(__nm_Tstd_Option_156801cc::C0) })) }
#[inline]
fn __nm_c0d953897f424f640() -> Tstrata_kernel_segments_Locate { __NM_KS.with(|k| __nm_kget(&k.__nm_c0d953897f424f640, || Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C2) })) }
#[inline]
fn __nm_c0dea5eb309ec0d97() -> Tstd_Option_9c2dd50d { __NM_KS.with(|k| __nm_kget(&k.__nm_c0dea5eb309ec0d97, || Tstd_Option_9c2dd50d { v: Arc::new(__nm_Tstd_Option_9c2dd50d::C0) })) }
#[inline]
fn __nm_c0eb429d6e86eaeb8() -> Tstrata_kernel_segments_CountPlan { __NM_KS.with(|k| __nm_kget(&k.__nm_c0eb429d6e86eaeb8, || Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C0) })) }
#[inline]
fn __nm_c1094cfaf83fb3079() -> Tstd_Option_deb35bda { __NM_KS.with(|k| __nm_kget(&k.__nm_c1094cfaf83fb3079, || Tstd_Option_deb35bda { v: Arc::new(__nm_Tstd_Option_deb35bda::C0) })) }
#[inline]
fn __nm_c1a0de76569eee8d8() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1a0de76569eee8d8, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C0) })) }
#[inline]
fn __nm_c1b702981a87e507f() -> Tstd_Option_960e8fd3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b702981a87e507f, || Tstd_Option_960e8fd3 { v: Arc::new(__nm_Tstd_Option_960e8fd3::C0) })) }
#[inline]
fn __nm_c1fc3093bbf8bbf02() -> Tstd_Option_b2614e51 { __NM_KS.with(|k| __nm_kget(&k.__nm_c1fc3093bbf8bbf02, || Tstd_Option_b2614e51 { v: Arc::new(__nm_Tstd_Option_b2614e51::C0) })) }
#[inline]
fn __nm_c23da749e11f1c0d4() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c23da749e11f1c0d4, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C3) })) }
#[inline]
fn __nm_c2986d3af662507f1() -> Tstrata_types_SettingLevel { __NM_KS.with(|k| __nm_kget(&k.__nm_c2986d3af662507f1, || Tstrata_types_SettingLevel { v: Arc::new(__nm_Tstrata_types_SettingLevel::C1) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c303f021520f9ea7d() -> Tstrata_types_SegmentReason { __NM_KS.with(|k| __nm_kget(&k.__nm_c303f021520f9ea7d, || Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C2) })) }
#[inline]
fn __nm_c32259c4b779414b1() -> Tstd_Option_52fe3950 { __NM_KS.with(|k| __nm_kget(&k.__nm_c32259c4b779414b1, || Tstd_Option_52fe3950 { v: Arc::new(__nm_Tstd_Option_52fe3950::C0) })) }
#[inline]
fn __nm_c3a200ee3b5f2ff79() -> Tstrata_kernel_segments_BatchScope { __NM_KS.with(|k| __nm_kget(&k.__nm_c3a200ee3b5f2ff79, || Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C2) })) }
#[inline]
fn __nm_c3da3b07290ff0df4() -> Tstd_Option_083e88ae { __NM_KS.with(|k| __nm_kget(&k.__nm_c3da3b07290ff0df4, || Tstd_Option_083e88ae { v: Arc::new(__nm_Tstd_Option_083e88ae::C0) })) }
#[inline]
fn __nm_c40fe626116957586() -> Tstd_Option_0e9265c3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c40fe626116957586, || Tstd_Option_0e9265c3 { v: Arc::new(__nm_Tstd_Option_0e9265c3::C0) })) }
#[inline]
fn __nm_c413ac458c7895ab9() -> Tstrata_kernel_segments_CountPlan { __NM_KS.with(|k| __nm_kget(&k.__nm_c413ac458c7895ab9, || Tstrata_kernel_segments_CountPlan { v: Arc::new(__nm_Tstrata_kernel_segments_CountPlan::C1) })) }
#[inline]
fn __nm_c41e15088c5fb4105() -> Tstrata_types_SegmentReason { __NM_KS.with(|k| __nm_kget(&k.__nm_c41e15088c5fb4105, || Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C0) })) }
#[inline]
fn __nm_c565af3e4c61071da() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c565af3e4c61071da, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C20) })) }
#[inline]
fn __nm_c5840282fcc5a4c2a() -> Tstrata_types_SegmentDirection { __NM_KS.with(|k| __nm_kget(&k.__nm_c5840282fcc5a4c2a, || Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C1) })) }
#[inline]
fn __nm_c641457c101064e06() -> Tstd_Option_1e1b3699 { __NM_KS.with(|k| __nm_kget(&k.__nm_c641457c101064e06, || Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) })) }
#[inline]
fn __nm_c6a9e8e51cbb18f01() -> Tstd_Option_e247e6e2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a9e8e51cbb18f01, || Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) })) }
#[inline]
fn __nm_c6e8df2c6c5b96548() -> Tstd_Option_a43afa2c { __NM_KS.with(|k| __nm_kget(&k.__nm_c6e8df2c6c5b96548, || Tstd_Option_a43afa2c { v: Arc::new(__nm_Tstd_Option_a43afa2c::C0) })) }
#[inline]
fn __nm_c7b2276ccfbf317bf() -> Tstd_Option_e029f5cd { __NM_KS.with(|k| __nm_kget(&k.__nm_c7b2276ccfbf317bf, || Tstd_Option_e029f5cd { v: Arc::new(__nm_Tstd_Option_e029f5cd::C0) })) }
#[inline]
fn __nm_c80391f55008301ea() -> Tstd_Option_dc91a3d8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c80391f55008301ea, || Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) }
#[inline]
fn __nm_c809350a0c7113943() -> Tstd_Option_414b82b7 { __NM_KS.with(|k| __nm_kget(&k.__nm_c809350a0c7113943, || Tstd_Option_414b82b7 { v: Arc::new(__nm_Tstd_Option_414b82b7::C0) })) }
#[inline]
fn __nm_c88beddbe8b98bf5e() -> Tstd_Option_c96297e8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c88beddbe8b98bf5e, || Tstd_Option_c96297e8 { v: Arc::new(__nm_Tstd_Option_c96297e8::C0) })) }
#[inline]
fn __nm_c947d714529e2378c() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c947d714529e2378c, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C3) })) }
#[inline]
fn __nm_c96f629b3518b08f7() -> Tstrata_types_FieldType { __NM_KS.with(|k| __nm_kget(&k.__nm_c96f629b3518b08f7, || Tstrata_types_FieldType { v: Arc::new(__nm_Tstrata_types_FieldType::C0) })) }
#[inline]
fn __nm_c97035f51633705e8() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c97035f51633705e8, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C6) })) }
#[inline]
fn __nm_c99d0c1fe876cd729() -> Tstd_Option_fc93d43d { __NM_KS.with(|k| __nm_kget(&k.__nm_c99d0c1fe876cd729, || Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) })) }
#[inline]
fn __nm_ca8231c7caa815614() -> Tstd_Option_987ee14d { __NM_KS.with(|k| __nm_kget(&k.__nm_ca8231c7caa815614, || Tstd_Option_987ee14d { v: Arc::new(__nm_Tstd_Option_987ee14d::C0) })) }
#[inline]
fn __nm_caef44d0f6b8c03c3() -> Tstrata_kernel_segments_BatchScope { __NM_KS.with(|k| __nm_kget(&k.__nm_caef44d0f6b8c03c3, || Tstrata_kernel_segments_BatchScope { v: Arc::new(__nm_Tstrata_kernel_segments_BatchScope::C0) })) }
#[inline]
fn __nm_cb1d241b013f35d5f() -> Tstrata_kernel_settings_Refinement { __NM_KS.with(|k| __nm_kget(&k.__nm_cb1d241b013f35d5f, || Tstrata_kernel_settings_Refinement { v: Arc::new(__nm_Tstrata_kernel_settings_Refinement::C0) })) }
#[inline]
fn __nm_cbd20a4116759aed0() -> Tstrata_types_Coverage { __NM_KS.with(|k| __nm_kget(&k.__nm_cbd20a4116759aed0, || Tstrata_types_Coverage { v: Arc::new(__nm_Tstrata_types_Coverage::C0) })) }
#[inline]
fn __nm_cbde3cbe25a328e16() -> Tstrata_types_SegmentReason { __NM_KS.with(|k| __nm_kget(&k.__nm_cbde3cbe25a328e16, || Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C1) })) }
#[inline]
fn __nm_cc7bcbcda3c2642e2() -> Tstrata_types_SegmentDirection { __NM_KS.with(|k| __nm_kget(&k.__nm_cc7bcbcda3c2642e2, || Tstrata_types_SegmentDirection { v: Arc::new(__nm_Tstrata_types_SegmentDirection::C0) })) }
#[inline]
fn __nm_cc98479472dc3784f() -> Tstrata_kernel_segments_Locate { __NM_KS.with(|k| __nm_kget(&k.__nm_cc98479472dc3784f, || Tstrata_kernel_segments_Locate { v: Arc::new(__nm_Tstrata_kernel_segments_Locate::C1) })) }
#[inline]
fn __nm_cd45c37d19150083a() -> Tstd_Option_bf1896d2 { __NM_KS.with(|k| __nm_kget(&k.__nm_cd45c37d19150083a, || Tstd_Option_bf1896d2 { v: Arc::new(__nm_Tstd_Option_bf1896d2::C0) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_ce70b61e8b007f039() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ce70b61e8b007f039, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C21) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cefbc2a72cbe42ef0() -> Tstrata_types_SegmentReason { __NM_KS.with(|k| __nm_kget(&k.__nm_cefbc2a72cbe42ef0, || Tstrata_types_SegmentReason { v: Arc::new(__nm_Tstrata_types_SegmentReason::C3) })) }
#[inline]
fn __nm_cf0c71234f1891674() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cf0c71234f1891674, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C2) })) }
#[inline]
fn __nm_cf1311f71696000e6() -> Tstd_Option_6699705b { __NM_KS.with(|k| __nm_kget(&k.__nm_cf1311f71696000e6, || Tstd_Option_6699705b { v: Arc::new(__nm_Tstd_Option_6699705b::C0) })) }
#[inline]
fn __nm_cfa2c4bd5bbabe6f5() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfa2c4bd5bbabe6f5, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C23) })) }
#[inline]
fn __nm_cfff64f15c99268f9() -> Tstrata_types_ErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfff64f15c99268f9, || Tstrata_types_ErrorKind { v: Arc::new(__nm_Tstrata_types_ErrorKind::C4) })) }
#[inline]
fn __nm_t01f5e55f7720c9a0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t01f5e55f7720c9a0, || Arc::new(String::from("segment:name")))) }
#[inline]
fn __nm_t062963d75ad2eef2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t062963d75ad2eef2, || Arc::new(String::from("a segment name has 1 to 120 characters")))) }
#[inline]
fn __nm_t0a940f946860b811() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0a940f946860b811, || Arc::new(String::from("the refresh interval of this predicate is from ")))) }
#[inline]
fn __nm_t0bf40e7f8f914d04() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0bf40e7f8f914d04, || Arc::new(String::from("may not read every record of ")))) }
#[inline]
fn __nm_t0f2f470e5d0feca7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0f2f470e5d0feca7, || Arc::new(String::from("may read the members")))) }
#[inline]
fn __nm_t108b92c986470008() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t108b92c986470008, || Arc::new(String::from("the members of ")))) }
#[inline]
fn __nm_t13eb08c708c5e6dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13eb08c708c5e6dc, || Arc::new(String::from("the predicate does not read the time")))) }
#[inline]
fn __nm_t1c3c8f40de219f9f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1c3c8f40de219f9f, || Arc::new(String::from("segment ")))) }
#[inline]
fn __nm_t275b022939451c39() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t275b022939451c39, || Arc::new(String::from("the request has parameters or a filter")))) }
#[inline]
fn __nm_t27b2cf6447c93c30() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t27b2cf6447c93c30, || Arc::new(String::from("no query ")))) }
#[inline]
fn __nm_t346e500ba4e01e42() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t346e500ba4e01e42, || Arc::new(String::from("the subject type and principal field of a segment do not change; remove it and define another")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t3d7c5c8d36da0981() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3d7c5c8d36da0981, || Arc::new(String::from("the snapshot is of another tenant")))) }
#[inline]
fn __nm_t3eda2a9fd24a7fb8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3eda2a9fd24a7fb8, || Arc::new(String::from("only the audience of ")))) }
#[inline]
fn __nm_t44f6d0dd5c543c84() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t44f6d0dd5c543c84, || Arc::new(String::from("segment:subject")))) }
#[inline]
fn __nm_t47343ad7abebc12b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t47343ad7abebc12b, || Arc::new(String::from("the reader holds no role of its audience")))) }
#[inline]
fn __nm_t4a1c0f1a73171802() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4a1c0f1a73171802, || Arc::new(String::from("its audience is not eligible: ")))) }
#[inline]
fn __nm_t4c45aeaa2a7b870d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4c45aeaa2a7b870d, || Arc::new(String::from("segment:read")))) }
#[inline]
fn __nm_t552098c326301b0a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t552098c326301b0a, || Arc::new(String::from("segment:principal-field")))) }
#[inline]
fn __nm_t65e27d27df0983a1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t65e27d27df0983a1, || Arc::new(String::from("unknown field ")))) }
#[inline]
fn __nm_t67beea24ab527842() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t67beea24ab527842, || Arc::new(String::from("a name has 1 to 120 characters")))) }
#[inline]
fn __nm_t67e09e3bc449485a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t67e09e3bc449485a, || Arc::new(String::from("the subject type and principal field of a segment do not change")))) }
#[inline]
fn __nm_t6fa455d318db8c00() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6fa455d318db8c00, || Arc::new(String::from("summary ")))) }
#[inline]
fn __nm_t73e1ba5feb5a9c4d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t73e1ba5feb5a9c4d, || Arc::new(String::from("draft")))) }
#[inline]
fn __nm_t75f6320ee78f4a0d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75f6320ee78f4a0d, || Arc::new(String::from("a predicate that reads the time declares a refresh interval (SEG-017)")))) }
#[inline]
fn __nm_t76cd6a221d564827() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t76cd6a221d564827, || Arc::new(String::from("no such tenant")))) }
#[inline]
fn __nm_t85b1b17709a40fd4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t85b1b17709a40fd4, || Arc::new(String::from("limit:segments-per-object")))) }
#[inline]
fn __nm_t8c5551982c332d59() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8c5551982c332d59, || Arc::new(String::from("setting:recipient_is_a_person")))) }
#[inline]
fn __nm_t95eb1de9c4d657e3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95eb1de9c4d657e3, || Arc::new(String::from("it has no ready commit")))) }
#[inline]
fn __nm_ta18ea8011c6605d2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta18ea8011c6605d2, || Arc::new(String::from("segment:suspended")))) }
#[inline]
fn __nm_ta8cf09604b3cfd57() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta8cf09604b3cfd57, || Arc::new(String::from("refused with ")))) }
#[inline]
fn __nm_taac509641a5f53cd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taac509641a5f53cd, || Arc::new(String::from("within the tenant's bounds")))) }
#[inline]
fn __nm_taf87eebab939275c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taf87eebab939275c, || Arc::new(String::from("scan ")))) }
#[inline]
fn __nm_tb1326d1cf3250c33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb1326d1cf3250c33, || Arc::new(String::from("no ")))) }
#[inline]
fn __nm_tbb9e5673ecb28aea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbb9e5673ecb28aea, || Arc::new(String::from("read the records the index of ")))) }
#[inline]
fn __nm_tc4cf7be330241886() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4cf7be330241886, || Arc::new(String::from("a predicate that does not read the time has no refresh interval (SEG-020)")))) }
#[inline]
fn __nm_tc53076276e0c0460() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc53076276e0c0460, || Arc::new(String::from("principal")))) }
#[inline]
fn __nm_tc6bbfd415a680969() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc6bbfd415a680969, || Arc::new(String::from("a tenant holds at most ")))) }
#[inline]
fn __nm_tc806c515b1fbbe8c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc806c515b1fbbe8c, || Arc::new(String::from("limit:full-refresh")))) }
#[inline]
fn __nm_tceb0d163006e63b0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tceb0d163006e63b0, || Arc::new(String::from("no refresh interval")))) }
#[inline]
fn __nm_td54699e62030e0da() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td54699e62030e0da, || Arc::new(String::from("segment:reach")))) }
#[inline]
fn __nm_tdaee0b50f34e07cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaee0b50f34e07cb, || Arc::new(String::from("records read: 0")))) }
#[inline]
fn __nm_te3b5c86578d7126f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te3b5c86578d7126f, || Arc::new(String::from("another segment is named ")))) }
#[inline]
fn __nm_te56148e6b832cf08() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te56148e6b832cf08, || Arc::new(String::from("segment:bounds")))) }
#[inline]
fn __nm_te73d67b006f8aaa1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te73d67b006f8aaa1, || Arc::new(String::from("read summary ")))) }
#[inline]
fn __nm_te7b257e2d2649f3e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te7b257e2d2649f3e, || Arc::new(String::from("no segment ")))) }
#[inline]
fn __nm_te8eecef5fe33f48d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te8eecef5fe33f48d, || Arc::new(String::from("at most ")))) }
#[inline]
fn __nm_te956c325725574be() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te956c325725574be, || Arc::new(String::from("the membership of ")))) }
#[inline]
fn __nm_tea8f853c85deede8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tea8f853c85deede8, || Arc::new(String::from("segment:refresh")))) }
#[inline]
fn __nm_tecbb2ffbf6e98783() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tecbb2ffbf6e98783, || Arc::new(String::from("the definer may not read every record of ")))) }
#[inline]
fn __nm_teea0566309b0d770() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teea0566309b0d770, || Arc::new(String::from("the tenant has no principal ")))) }
#[inline]
fn __nm_tf04213134e2030ff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf04213134e2030ff, || Arc::new(String::from("strata-segment")))) }
#[inline]
fn __nm_tf77c21fd4f871fab() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf77c21fd4f871fab, || Arc::new(String::from("the store holds no state for it")))) }
#[inline]
fn __nm_tfb432ed515d34abe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb432ed515d34abe, || Arc::new(String::from("unknown subject object type ")))) }
#[inline]
fn __nm_tfc34a0bdcc02a83b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfc34a0bdcc02a83b, || Arc::new(String::from("limit:segments")))) }
#[inline]
fn __nm_tfc5f0700e635ef07() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfc5f0700e635ef07, || Arc::new(String::from("the definer may no longer define this segment")))) }

