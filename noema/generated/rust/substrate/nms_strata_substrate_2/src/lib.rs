#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_cmp::*;
use nms_std_crypto::*;
use nms_std_eq::*;
use nms_std_f64::*;
use nms_std_int::*;
use nms_std_json::*;
use nms_std_set::*;
use nms_std_utf8::*;
use nms_strata_kernel_agents::*;
use nms_strata_kernel_aggregates::*;
use nms_strata_kernel_approvals::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_canon::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
use nms_strata_kernel_holds::*;
use nms_strata_kernel_intent::*;
use nms_strata_kernel_json::*;
use nms_strata_kernel_json_de::*;
use nms_strata_kernel_json_de_types_1::*;
use nms_strata_kernel_json_de_types_2::*;
use nms_strata_kernel_json_de_types_3::*;
use nms_strata_kernel_json_decodes::*;
use nms_strata_kernel_json_str::*;
use nms_strata_kernel_json_types::*;
use nms_strata_kernel_ledger::*;
use nms_strata_kernel_ledger_policy::*;
use nms_strata_kernel_limits::*;
use nms_strata_kernel_model::*;
use nms_strata_kernel_products::*;
use nms_strata_kernel_read::*;
use nms_strata_kernel_schema::*;
use nms_strata_kernel_scoped::*;
use nms_strata_kernel_segment_flow::*;
use nms_strata_kernel_segments::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_kernel_ui::*;
use nms_strata_substrate_1::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

pub fn k_strata_kernel_json_array_1e416ad6_u(mut a0: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>>;
let mut t_1: u64;
let mut t_2: u64;
t_0 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_0)) };
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(mut a0: Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_Json;
let mut x_9: Tstd_Map_3e2222ea;
let mut r_13: Tstd_Map_3e2222ea;
let mut x_14: Tstd_Map_3e2222ea;
let mut r_18: Tstd_Map_3e2222ea;
let mut x_19: Tstd_Map_3e2222ea;
let mut r_23: Tstd_Map_3e2222ea;
let mut x_24: Tstd_Map_3e2222ea;
let mut r_28: Tstd_Map_3e2222ea;
let mut x_29: Tstd_Map_3e2222ea;
let mut r_33: Tstd_Map_3e2222ea;
let mut x_34: Tstd_Map_3e2222ea;
let mut r_39: Tstd_Map_3e2222ea;
let mut x_40: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_3 = k_std_map_insert_a965dc39_u(t_1, x_0, __nm_t08f0939b59186bba(), t_2);
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_6 = k_std_map_insert_a965dc39_u(t_4, x_3, __nm_tfde4253a55b7c4de(), t_5);
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_9 = k_std_map_insert_a965dc39_u(t_7, x_6, __nm_t87ccc4a815fc00ce(), t_8);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_13 = x_9;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Tstrata_types_Json;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = k_strata_kernel_json_str_a5e0b490(v_10);
r_13 = k_std_map_insert_a965dc39_u(t_11, x_9, __nm_tad999cb3595f2e29(), t_12);
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_18 = x_14;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_15: Arc<String>;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Tstrata_types_Json;
v_15 = __f0;
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_kernel_json_str_a5e0b490(v_15);
r_18 = k_std_map_insert_a965dc39_u(t_16, x_14, __nm_t95151d61bd33b1e6(), t_17);
}
_ => {
__nm_trap();
}
}
}
x_19 = r_18;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_19;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_20: Arc<String>;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Tstrata_types_Json;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_str_a5e0b490(v_20);
r_23 = k_std_map_insert_a965dc39_u(t_21, x_19, __nm_tcc65a358ebe2d6d4(), t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_28 = x_24;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_25: Arc<String>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Tstrata_types_Json;
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_kernel_json_str_a5e0b490(v_25);
r_28 = k_std_map_insert_a965dc39_u(t_26, x_24, __nm_t550e117041cdb5e3(), t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_33 = x_29;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_30: Arc<String>;
let mut t_31: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_32: Tstrata_types_Json;
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_32 = k_strata_kernel_json_str_a5e0b490(v_30);
r_33 = k_std_map_insert_a965dc39_u(t_31, x_29, __nm_t21a2543b386fef6a(), t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_39 = x_34;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_35: Arc<Vec<Arc<String>>>;
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_38: Tstrata_types_Json;
v_35 = __f0;
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_38 = k_strata_kernel_json_array_fdd6fec1_u(t_37, v_35);
r_39 = k_std_map_insert_a965dc39_u(t_36, x_34, __nm_t17f257ef7a888b42(), t_38);
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_40)) };
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<Vec<Tstrata_types_SegmentId>> { k_strata_substrate_product_SegmentChanges__1df6d540_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>>) };
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
return k_strata_substrate_product_SegmentChanges__1df6d540_u(cp_1, a0);
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Result_71c52d90 { k_strata_substrate_product_SegmentChanges__e45e6091_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90>) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
return k_strata_substrate_product_SegmentChanges__e45e6091_u(cp_1, a0);
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>> { k_strata_substrate_project_aggregate_reque_4f70c944_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_0(mut cp_13: Tstrata_types_ViewSection, mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>> { k_strata_substrate_project_aggregate_reque_4f70c944_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_1(mut cp_11: Tstrata_types_ViewSection, mut cp_12: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest> { k_strata_substrate_project_aggregate_reque_4f70c944_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_2(mut cp_8: Tstrata_types_ViewSection, mut cp_9: Tstrata_types_AggregateId, mut cp_10: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Tstrata_types_AggregateRequest { k_strata_substrate_project_aggregate_reque_4f70c944_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest>) };
}

pub fn k_strata_substrate_project_aggregate_reque_4f70c944_l_3(mut cp_4: Tstrata_types_ViewSection, mut cp_5: Tstrata_types_AggregateId, mut cp_6: Tstd_Map_f7883c28, mut cp_7: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Tstrata_types_AggregateRequest {
return k_strata_substrate_project_aggregate_reque_4f70c944_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_AggregateId| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_0(mut cp_26: Tstrata_types_ViewSection, mut a0: Tstrata_types_AggregateId) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>> {
return { let __c0 = cp_26; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_1(mut cp_24: Tstrata_types_ViewSection, mut cp_25: Tstrata_types_AggregateId, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>> {
return { let __c0 = cp_24; let __c1 = cp_25; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>> { k_strata_substrate_project_aggregate_reque_c7737def_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_2(mut cp_21: Tstrata_types_ViewSection, mut cp_22: Tstrata_types_AggregateId, mut cp_23: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>> {
return { let __c0 = cp_21; let __c1 = cp_22; let __c2 = cp_23; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>> { k_strata_substrate_project_aggregate_reque_c7737def_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_3(mut cp_17: Tstrata_types_ViewSection, mut cp_18: Tstrata_types_AggregateId, mut cp_19: Tstd_Map_f7883c28, mut cp_20: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = cp_19; let __c3 = cp_20; let __c4 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest> { k_strata_substrate_project_aggregate_reque_c7737def_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_4(mut cp_12: Tstrata_types_ViewSection, mut cp_13: Tstrata_types_AggregateId, mut cp_14: Tstd_Map_f7883c28, mut cp_15: Tstd_Map_f7883c28, mut cp_16: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest> {
return { let __c0 = cp_12; let __c1 = cp_13; let __c2 = cp_14; let __c3 = cp_15; let __c4 = cp_16; let __c5 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_AggregateRequest { k_strata_substrate_project_aggregate_reque_c7737def_l_5(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), __c5.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_AggregateRequest>) };
}

pub fn k_strata_substrate_project_aggregate_reque_c7737def_l_5(mut cp_6: Tstrata_types_ViewSection, mut cp_7: Tstrata_types_AggregateId, mut cp_8: Tstd_Map_f7883c28, mut cp_9: Tstd_Map_f7883c28, mut cp_10: Tstd_Map_0a5a8fca, mut cp_11: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstrata_types_AggregateRequest {
return k_strata_substrate_project_aggregate_reque_c7737def_u(cp_6, cp_7, cp_8, cp_9, cp_10, cp_11, a0);
}

pub fn k_strata_substrate_project_argument_values_d08af4eb(mut a0: Tstd_Map_be31dcb4) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>> { k_strata_substrate_project_argument_values_d08af4eb_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_0(mut cp_19: Tstd_Map_be31dcb4, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>> { k_strata_substrate_project_argument_values_d08af4eb_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_1(mut cp_17: Tstd_Map_be31dcb4, mut cp_18: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>> { k_strata_substrate_project_argument_values_d08af4eb_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_2(mut cp_14: Tstd_Map_be31dcb4, mut cp_15: Tstd_Map_f7883c28, mut cp_16: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd> { k_strata_substrate_project_argument_values_d08af4eb_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_3(mut cp_10: Tstd_Map_be31dcb4, mut cp_11: Tstd_Map_f7883c28, mut cp_12: Tstd_Map_f7883c28, mut cp_13: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstd_Map_7ba94ddd { k_strata_substrate_project_argument_values_d08af4eb_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstd_Map_7ba94ddd>) };
}

pub fn k_strata_substrate_project_argument_values_d08af4eb_l_4(mut cp_5: Tstd_Map_be31dcb4, mut cp_6: Tstd_Map_f7883c28, mut cp_7: Tstd_Map_f7883c28, mut cp_8: Tstd_Map_0a5a8fca, mut cp_9: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstd_Map_7ba94ddd {
return k_strata_substrate_project_argument_values_d08af4eb_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_c7b2ba11> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_c7b2ba11 { k_strata_substrate_project_match_route_b0e7ff1f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_c7b2ba11>) };
}

pub fn k_strata_substrate_project_match_route_b0e7ff1f_l_0(mut cp_1: Tstrata_types_TenantSchema, mut a0: Arc<String>) -> Tstd_Option_c7b2ba11 {
return k_strata_substrate_project_match_route_b0e7ff1f_u(cp_1, a0);
}

pub fn k_strata_substrate_project_name_for_reader_b941e297(mut a0: Arc<String>) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>> {
return { let __c0 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> { k_strata_substrate_project_name_for_reader_b941e297_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_0(mut cp_8: Arc<String>, mut a0: u8) -> Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: u8| -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_name_for_reader_b941e297_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_1(mut cp_6: Arc<String>, mut cp_7: u8, mut a0: u8) -> Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_ac72a09a| -> Tstd_Option_ac72a09a { k_strata_substrate_project_name_for_reader_b941e297_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_name_for_reader_b941e297_l_2(mut cp_3: Arc<String>, mut cp_4: u8, mut cp_5: u8, mut a0: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
return k_strata_substrate_project_name_for_reader_b941e297_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> { k_strata_substrate_project_resolved_settin_45e048f0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_ViewDef| -> Tstd_Map_b87f8db0 { k_strata_substrate_project_resolved_settin_45e048f0_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0>) };
}

pub fn k_strata_substrate_project_resolved_settin_45e048f0_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_types_ViewDef) -> Tstd_Map_b87f8db0 {
return k_strata_substrate_project_resolved_settin_45e048f0_u(cp_2, cp_3, a0);
}

pub fn k_strata_substrate_project_section_request_ae024f83(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>> { k_strata_substrate_project_section_request_ae024f83_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_0(mut cp_19: Tstrata_types_ViewSection, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>> { k_strata_substrate_project_section_request_ae024f83_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_1(mut cp_17: Tstrata_types_ViewSection, mut cp_18: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>> { k_strata_substrate_project_section_request_ae024f83_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_2(mut cp_14: Tstrata_types_ViewSection, mut cp_15: Tstd_Map_f7883c28, mut cp_16: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: Tstd_Map_b87f8db0| -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_section_request_ae024f83_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_3(mut cp_10: Tstrata_types_ViewSection, mut cp_11: Tstd_Map_f7883c28, mut cp_12: Tstd_Map_f7883c28, mut cp_13: Tstd_Map_0a5a8fca, mut a0: Tstd_Map_b87f8db0) -> Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_types_Value| -> Tstrata_types_ReadRequest { k_strata_substrate_project_section_request_ae024f83_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Value) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_section_request_ae024f83_l_4(mut cp_5: Tstrata_types_ViewSection, mut cp_6: Tstd_Map_f7883c28, mut cp_7: Tstd_Map_f7883c28, mut cp_8: Tstd_Map_0a5a8fca, mut cp_9: Tstd_Map_b87f8db0, mut a0: Tstrata_types_Value) -> Tstrata_types_ReadRequest {
return k_strata_substrate_project_section_request_ae024f83_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_substrate_project_section_request_aebf8a48(mut a0: Tstrata_types_ViewSection) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>> { k_strata_substrate_project_section_request_aebf8a48_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>>) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_l_0(mut cp_8: Tstrata_types_ViewSection, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstd_Map_f7883c28| -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_section_request_aebf8a48_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_l_1(mut cp_6: Tstrata_types_ViewSection, mut cp_7: Tstd_Map_f7883c28, mut a0: Tstd_Map_f7883c28) -> Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstd_Map_0a5a8fca| -> Tstrata_types_ReadRequest { k_strata_substrate_project_section_request_aebf8a48_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_section_request_aebf8a48_l_2(mut cp_3: Tstrata_types_ViewSection, mut cp_4: Tstd_Map_f7883c28, mut cp_5: Tstd_Map_f7883c28, mut a0: Tstd_Map_0a5a8fca) -> Tstrata_types_ReadRequest {
return k_strata_substrate_project_section_request_aebf8a48_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80(mut a0: Tstrata_types_Record) -> Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Set_9f8c6afd| -> Tstrata_types_Record { k_strata_substrate_project_select_fields_ac3a2d80_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Set_9f8c6afd) -> Tstrata_types_Record>) };
}

pub fn k_strata_substrate_project_select_fields_ac3a2d80_l_0(mut cp_1: Tstrata_types_Record, mut a0: Tstd_Set_9f8c6afd) -> Tstrata_types_Record {
return k_strata_substrate_project_select_fields_ac3a2d80_u(cp_1, a0);
}

pub fn k_strata_substrate_project_title_field_ec951105(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Tstd_Option_e67dac91 { k_strata_substrate_project_title_field_ec951105_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91>) };
}

pub fn k_strata_substrate_project_title_field_ec951105_l_0(mut cp_1: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Tstd_Option_e67dac91 {
return k_strata_substrate_project_title_field_ec951105_u(cp_1, a0);
}

pub fn k_strata_substrate_project_title_of_3634e7d3(mut a0: Tstrata_types_ObjectTypeDef) -> Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_15e9a4e0| -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> { k_strata_substrate_project_title_of_3634e7d3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_0(mut cp_4: Tstrata_types_ObjectTypeDef, mut a0: Tstd_Option_15e9a4e0) -> Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Record| -> Tstd_Option_ac72a09a { k_strata_substrate_project_title_of_3634e7d3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Record) -> Tstd_Option_ac72a09a>) };
}

pub fn k_strata_substrate_project_title_of_3634e7d3_l_1(mut cp_2: Tstrata_types_ObjectTypeDef, mut cp_3: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_Record) -> Tstd_Option_ac72a09a {
return k_strata_substrate_project_title_of_3634e7d3_u(cp_2, cp_3, a0);
}

pub fn k_strata_substrate_project_with_page_7fc4381f(mut a0: Tstrata_types_ReadRequest) -> Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_e029f5cd| -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest> { k_strata_substrate_project_with_page_7fc4381f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest>>) };
}

pub fn k_strata_substrate_project_with_page_7fc4381f_l_0(mut cp_4: Tstrata_types_ReadRequest, mut a0: Tstd_Option_e029f5cd) -> Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_05b8896e| -> Tstrata_types_ReadRequest { k_strata_substrate_project_with_page_7fc4381f_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest>) };
}

pub fn k_strata_substrate_project_with_page_7fc4381f_l_1(mut cp_2: Tstrata_types_ReadRequest, mut cp_3: Tstd_Option_e029f5cd, mut a0: Tstd_Option_05b8896e) -> Tstrata_types_ReadRequest {
return k_strata_substrate_project_with_page_7fc4381f_u(cp_2, cp_3, a0);
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_AbandonBy| -> Tstrata_types_Result_fa8d2163 { k_strata_substrate_staged_abandon_plan_88d8b879_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163>) };
}

pub fn k_strata_substrate_staged_abandon_plan_88d8b879_l_0(mut cp_1: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstrata_types_Result_fa8d2163 {
return k_strata_substrate_staged_abandon_plan_88d8b879_u(cp_1, a0);
}

pub fn k_strata_substrate_staged_expire_6104e5b1(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(i64) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: i64| -> u8 { k_strata_substrate_staged_expire_6104e5b1_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(i64) -> u8>) };
}

pub fn k_strata_substrate_staged_expire_6104e5b1_l_0(mut cp_1: Tstrata_substrate_staged_StagedJob, mut a0: i64) -> u8 {
return k_strata_substrate_staged_expire_6104e5b1_u(cp_1, a0);
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_AbandonBy| -> Tstd_Tuple2_8731ca93 { k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93>) };
}

pub fn k_strata_substrate_staged_mark_abandoned_2d1bbd56_l_0(mut cp_1: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_AbandonBy) -> Tstd_Tuple2_8731ca93 {
return k_strata_substrate_staged_mark_abandoned_2d1bbd56_u(cp_1, a0);
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_StagingPolicy| -> Arc<dyn Fn(u8) -> u8> { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8>>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_0(mut cp_4: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_StagingPolicy) -> Arc<dyn Fn(u8) -> u8> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: u8| -> u8 { k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(u8) -> u8>) };
}

pub fn k_strata_substrate_staged_pre_authorised_a_ddcab20b_l_1(mut cp_2: Tstrata_substrate_staged_StagedJob, mut cp_3: Tstrata_substrate_staged_StagingPolicy, mut a0: u8) -> u8 {
return k_strata_substrate_staged_pre_authorised_a_ddcab20b_u(cp_2, cp_3, a0);
}

pub fn k_strata_substrate_staged_resume_7f00ea61(mut a0: Tstrata_substrate_staged_StagedJob) -> Arc<dyn Fn(Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_Authority| -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> { k_strata_substrate_staged_resume_7f00ea61_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_0(mut cp_8: Tstrata_substrate_staged_StagedJob, mut a0: Tstrata_substrate_staged_Authority) -> Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_substrate_staged_Approval| -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> { k_strata_substrate_staged_resume_7f00ea61_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_1(mut cp_6: Tstrata_substrate_staged_StagedJob, mut cp_7: Tstrata_substrate_staged_Authority, mut a0: Tstrata_substrate_staged_Approval) -> Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: i64| -> Tstd_Tuple2_8ad48585 { k_strata_substrate_staged_resume_7f00ea61_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(i64) -> Tstd_Tuple2_8ad48585>) };
}

pub fn k_strata_substrate_staged_resume_7f00ea61_l_2(mut cp_3: Tstrata_substrate_staged_StagedJob, mut cp_4: Tstrata_substrate_staged_Authority, mut cp_5: Tstrata_substrate_staged_Approval, mut a0: i64) -> Tstd_Tuple2_8ad48585 {
return k_strata_substrate_staged_resume_7f00ea61_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae(mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_0(mut cp_13: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>> {
return { let __c0 = cp_13; let __c1 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_1(mut cp_11: Tstd_Option_fc93d43d, mut cp_12: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>> {
return { let __c0 = cp_11; let __c1 = cp_12; let __c2 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> { k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_2(mut cp_8: Tstd_Option_fc93d43d, mut cp_9: Tstd_Option_fc93d43d, mut cp_10: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395> {
return { let __c0 = cp_8; let __c1 = cp_9; let __c2 = cp_10; let __c3 = a0; (Arc::new(move |_a0: Tstd_Option_fc93d43d| -> Tstrata_types_Result_d86f8395 { k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395>) };
}

pub fn k_strata_substrate_subscribe_Selector_from_db4326ae_l_3(mut cp_4: Tstd_Option_fc93d43d, mut cp_5: Tstd_Option_fc93d43d, mut cp_6: Tstd_Option_fc93d43d, mut cp_7: Tstd_Option_fc93d43d, mut a0: Tstd_Option_fc93d43d) -> Tstrata_types_Result_d86f8395 {
return k_strata_substrate_subscribe_Selector_from_db4326ae_u(cp_4, cp_5, cp_6, cp_7, a0);
}

pub fn k_strata_substrate_subscribe_admit_51644478(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> { k_strata_substrate_subscribe_admit_51644478_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>>) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_l_0(mut cp_4: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9> {
return { let __c0 = cp_4; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Tstrata_types_Result_bf6b37d9 { k_strata_substrate_subscribe_admit_51644478_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9>) };
}

pub fn k_strata_substrate_subscribe_admit_51644478_l_1(mut cp_2: Tstrata_types_TenantState, mut cp_3: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Tstrata_types_Result_bf6b37d9 {
return k_strata_substrate_subscribe_admit_51644478_u(cp_2, cp_3, a0);
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7(mut a0: Tstrata_types_TenantState) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_0(mut cp_8: Tstrata_types_TenantState, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_1(mut cp_6: Tstrata_types_TenantState, mut cp_7: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_9b3ad2f7_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_4: Tstrata_types_Principal, mut cp_5: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
return k_strata_substrate_subscribe_notice_9b3ad2f7_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_0(mut cp_8: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_1(mut cp_6: Tstrata_types_State, mut cp_7: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_DomainEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_notice_in_5d135ff3_l_2(mut cp_3: Tstrata_types_State, mut cp_4: Tstrata_types_Principal, mut cp_5: Tstrata_types_Selector, mut a0: Tstrata_types_DomainEvent) -> Tstd_Option_01c4cef1 {
return k_strata_substrate_subscribe_notice_in_5d135ff3_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c(mut a0: Tstrata_types_State) -> Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_0(mut cp_19: Tstrata_types_State, mut a0: Tstrata_types_Principal) -> Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>> {
return { let __c0 = cp_19; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Selector| -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_1(mut cp_17: Tstrata_types_State, mut cp_18: Tstrata_types_Principal, mut a0: Tstrata_types_Selector) -> Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>> {
return { let __c0 = cp_17; let __c1 = cp_18; let __c2 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_Segment| -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_2(mut cp_14: Tstrata_types_State, mut cp_15: Tstrata_types_Principal, mut cp_16: Tstrata_types_Selector, mut a0: Tstrata_kernel_segments_Segment) -> Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>> {
return { let __c0 = cp_14; let __c1 = cp_15; let __c2 = cp_16; let __c3 = a0; (Arc::new(move |_a0: u64| -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1> { k_strata_substrate_subscribe_segment_notic_80936d0c_l_3(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), _a0) }) as Arc<dyn Fn(u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_3(mut cp_10: Tstrata_types_State, mut cp_11: Tstrata_types_Principal, mut cp_12: Tstrata_types_Selector, mut cp_13: Tstrata_kernel_segments_Segment, mut a0: u64) -> Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1> {
return { let __c0 = cp_10; let __c1 = cp_11; let __c2 = cp_12; let __c3 = cp_13; let __c4 = a0; (Arc::new(move |_a0: Tstrata_kernel_segments_SegmentEvent| -> Tstd_Option_01c4cef1 { k_strata_substrate_subscribe_segment_notic_80936d0c_l_4(__c0.clone(), __c1.clone(), __c2.clone(), __c3.clone(), __c4.clone(), _a0) }) as Arc<dyn Fn(Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1>) };
}

pub fn k_strata_substrate_subscribe_segment_notic_80936d0c_l_4(mut cp_5: Tstrata_types_State, mut cp_6: Tstrata_types_Principal, mut cp_7: Tstrata_types_Selector, mut cp_8: Tstrata_kernel_segments_Segment, mut cp_9: u64, mut a0: Tstrata_kernel_segments_SegmentEvent) -> Tstd_Option_01c4cef1 {
return k_strata_substrate_subscribe_segment_notic_80936d0c_u(cp_5, cp_6, cp_7, cp_8, cp_9, a0);
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0(mut a0: Tstrata_substrate_ui_Manifest) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_db508fe3 { k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3>) };
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(mut cp_1: Tstrata_substrate_ui_Manifest, mut a0: Arc<String>) -> Tstd_Option_db508fe3 {
return k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u(cp_1, a0);
}

pub fn k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_QueryId) -> u8 {
let mut r_1: u8;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0c3d9270::C0 => {
r_1 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
let mut v_0: Tstrata_substrate_ui_Viewer;
v_0 = __f0;
r_1 = k_strata_substrate_ui_Viewer_may_query_73c92737_u(v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut r_1: u8;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0c3d9270::C0 => {
r_1 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
let mut v_0: Tstrata_substrate_ui_Viewer;
v_0 = __f0;
r_1 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u(v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_UiErrorMessage) -> Tstd_Option_6aa346c5 {
let mut r_41: Tstd_Option_6aa346c5;
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0c3d9270::C0 => {
r_41 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(a1)) };
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_13: Arc<Vec<Arc<String>>>;
let mut x_14: Arc<Vec<Arc<String>>>;
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u8;
let mut t_18: u8;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u8;
let mut t_22: u8;
let mut r_40: Tstd_Option_6aa346c5;
t_1 = __nm_bofu((((a1.f_5.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_13 = a1.f_5.clone();
} else {
let mut t_12: Arc<dyn Fn(Arc<String>) -> u8>;
t_12 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
r_13 = k_std_array_filter_f106dbf4_u(t_12, a1.f_5.clone());
}
x_14 = r_13;
t_15 = __nm_bofu(((({a1.f_5}.len() as u64)) as u128));
t_16 = Big::S(0i64);
t_17 = __nm_beq(t_15, t_16);
t_18 = ((t_17) ^ (1u8));
t_19 = __nm_bofu((((x_14.len() as u64)) as u128));
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
t_22 = ((t_18) & (t_21));
if (t_22) != 0 {
r_40 = __nm_c53916020d075f7ef();
} else {
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u8;
let mut r_39: Tstd_Option_6aa346c5;
t_23 = __nm_bofu((((a1.f_1.len() as u64)) as u128));
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
let mut t_26: Tstrata_types_UiErrorMessage;
t_26 = Tstrata_types_UiErrorMessage { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4, f_5: x_14 };
r_39 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(t_26)) };
} else {
let mut t_32: Arc<dyn Fn(Arc<String>) -> u8>;
let mut x_33: Arc<Vec<Arc<String>>>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: u8;
let mut r_38: Tstd_Option_6aa346c5;
t_32 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
x_33 = k_std_array_filter_f106dbf4_u(t_32, a1.f_1);
t_34 = __nm_bofu((((x_33.len() as u64)) as u128));
t_35 = Big::S(0i64);
t_36 = __nm_beq(t_34, t_35);
if (t_36) != 0 {
r_38 = __nm_c53916020d075f7ef();
} else {
let mut t_37: Tstrata_types_UiErrorMessage;
t_37 = Tstrata_types_UiErrorMessage { f_0: a1.f_0, f_1: x_33, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4, f_5: x_14 };
r_38 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(t_37)) };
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
return r_41;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_27(mut cp_30: Tstrata_substrate_ui_Narrow, mut a0: Arc<String>) -> u8 {
let mut t_28: Tstd_Option_e247e6e2;
let mut r_31: u8;
t_28 = k_strata_substrate_ui_kind_object_b3016448(a0);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
let mut v_29: Tstrata_types_ObjectTypeId;
v_29 = __f0;
r_31 = k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(cp_30, v_29);
}
_ => {
__nm_trap();
}
}
}
return r_31;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_4(mut cp_5: Tstrata_substrate_ui_Narrow, mut a0: Arc<String>) -> u8 {
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_8: u8;
let mut t_10: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_11: u8;
t_7 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_6(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_8 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_5.clone(), t_7, a0.clone());
t_10 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_9(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_11 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_5, t_10, a0);
return ((t_8) | (t_11));
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_6(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_0;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_9(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_1;
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Kept {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Set_284063f7;
let mut t_2: Tstd_Set_284063f7;
let mut t_4: u64;
let mut t_5: u64;
let mut x_18: Tstd_Set_284063f7;
let mut t_19: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_20: Tstd_Set_284063f7;
let mut t_21: Tstd_Set_284063f7;
let mut t_23: u64;
let mut t_24: u64;
let mut x_41: Tstd_Set_284063f7;
let mut t_42: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_43: Tstd_Set_284063f7;
let mut t_44: Tstd_Set_284063f7;
let mut t_46: u64;
let mut t_47: u64;
let mut x_104: Tstd_Set_284063f7;
t_0 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_1 = k_std_set_empty_f00da84b();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
let mut t_3: Tstd_Tuple2_8c469107;
let mut r_17: Tstd_Set_284063f7;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_8: Tstrata_types_UiForm;
let mut t_9: Arc<String>;
let mut t_10: u8;
let mut r_12: Tstd_Set_284063f7;
v_8 = __f0;
t_9 = v_8.f_1.f_0;
t_10 = k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(a0.clone(), t_9);
if (t_10) != 0 {
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_12 = k_std_set_insert_9d1a40e7_u(t_11, t_2, t_3.f_0);
} else {
r_12 = t_2;
}
r_17 = r_12;
}
_ => {
r_17 = t_2;
}
}
}
t_2 = r_17;
t_4 = (t_4).wrapping_add(1u64);
}
x_18 = t_2;
t_19 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_20 = k_std_set_empty_f00da84b();
t_21 = t_20;
t_23 = 0u64;
t_24 = (t_19.len() as u64);
'l_L_25: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
let mut t_22: Tstd_Tuple2_8c469107;
let mut r_40: Tstd_Set_284063f7;
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
{ let __nm_s = t_22.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C2(__f0) => {
let mut v_28: Tstrata_types_UiAction;
v_28 = __f0.clone();
r_40 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u_o0(v_28, a0.clone(), x_18.clone(), t_21, t_22);
}
_ => {
r_40 = t_21;
}
}
}
t_21 = r_40;
t_23 = (t_23).wrapping_add(1u64);
}
x_41 = t_21;
t_42 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_43 = k_std_set_empty_f00da84b();
t_44 = t_43;
t_46 = 0u64;
t_47 = (t_42.len() as u64);
'l_L_48: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
let mut t_45: Tstd_Tuple2_8c469107;
let mut r_103: Tstd_Set_284063f7;
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_42[__nm_ix(t_46)].clone();
{ let __nm_s = t_45.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_49: Tstrata_types_UiScreen;
v_49 = __f0.clone();
r_103 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u_o1(a0.clone(), v_49, a1.clone(), t_45, x_18.clone(), x_41.clone(), t_44);
}
_ => {
r_103 = t_44;
}
}
}
t_44 = r_103;
t_46 = (t_46).wrapping_add(1u64);
}
x_104 = t_44;
return Tstrata_substrate_ui_Kept { f_0: x_18, f_1: x_41, f_2: x_104 };
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u_l_62(mut cp_63: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ViewSection) -> u8 {
return k_strata_substrate_ui_Viewer_may_query_73c92737_u(cp_63, a0.f_0);
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u_o0(mut v_28: Tstrata_types_UiAction, mut a0: Tstrata_substrate_ui_Viewer, mut x_18: Tstd_Set_284063f7, mut t_21: Tstd_Set_284063f7, mut t_22: Tstd_Tuple2_8c469107) -> Tstd_Set_284063f7 {
let mut t_29: Arc<String>;
let mut t_30: u8;
let mut r_33: u8;
let mut t_34: u8;
let mut r_36: Tstd_Set_284063f7;
let mut r_40: Tstd_Set_284063f7;
t_29 = v_28.f_2.f_0;
t_30 = k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(a0, t_29);
{ let __nm_s = v_28.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_33 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_33 = k_std_set_has_d3ea80de_u(t_32, x_18, v_31);
}
_ => {
__nm_trap();
}
}
}
t_34 = ((t_30) & (r_33));
if (t_34) != 0 {
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_36 = k_std_set_insert_9d1a40e7_u(t_35, t_21, t_22.f_0);
} else {
r_36 = t_21;
}
r_40 = r_36;
return r_40;
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u_o1(mut a0: Tstrata_substrate_ui_Viewer, mut v_49: Tstrata_types_UiScreen, mut a1: Tstrata_types_TenantSchema, mut t_45: Tstd_Tuple2_8c469107, mut x_18: Tstd_Set_284063f7, mut x_41: Tstd_Set_284063f7, mut t_44: Tstd_Set_284063f7) -> Tstd_Set_284063f7 {
let mut t_50: u8;
let mut r_97: Tstd_Set_284063f7;
let mut r_103: Tstd_Set_284063f7;
t_50 = k_strata_substrate_ui_Viewer_may_open_2f1aab62_u(a0.clone(), v_49.f_4);
if (t_50) != 0 {
let mut t_51: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_52: Tstd_Option_7596ef2f;
let mut r_54: Tstd_Option_e7b653d4;
let mut x_55: Tstd_Option_e7b653d4;
let mut r_59: u8;
let mut x_60: u8;
let mut r_66: u8;
let mut x_67: u8;
let mut t_68: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_69: Tstd_Tuple2_63fbd647;
let mut t_70: Tstd_Tuple2_63fbd647;
let mut t_72: u64;
let mut t_73: u64;
let mut x_92: Tstd_Tuple2_63fbd647;
let mut t_93: u8;
let mut t_94: u8;
let mut r_96: Tstd_Set_284063f7;
t_51 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_52 = k_std_map_get_da988c1c_u(t_51, a1.f_9.clone(), v_49.f_1);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_54 = __nm_c340b0e3c0ca04a22();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_53: Tstrata_types_ViewDef;
v_53 = __f0;
r_54 = Tstd_Option_e7b653d4 { v: Arc::new(__nm_Tstd_Option_e7b653d4::C1(v_53.f_3)) };
}
_ => {
__nm_trap();
}
}
}
x_55 = r_54;
{ let __nm_s = x_55.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e7b653d4::C0 => {
r_59 = 0u8;
}
__nm_Tstd_Option_e7b653d4::C1(__f0) => {
let mut v_56: Tstd_Map_fbadeb07;
let mut t_57: Big;
let mut t_58: Big;
v_56 = __f0.clone();
t_57 = Big::S(0i64);
t_58 = k_std_map_size_f1cf562f(v_56);
r_59 = __nm_blt(t_57, t_58);
}
_ => {
__nm_trap();
}
}
}
x_60 = r_59;
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e7b653d4::C0 => {
r_66 = 0u8;
}
__nm_Tstd_Option_e7b653d4::C1(__f0) => {
let mut v_61: Tstd_Map_fbadeb07;
let mut t_64: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>;
let mut t_65: Arc<Vec<Tstrata_types_ViewSection>>;
v_61 = __f0;
t_64 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_substrate_ui_Viewer_kept_30c56ee2_u_l_62(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
t_65 = k_std_map_values_20b7eab2(v_61);
r_66 = k_std_array_any_fafb3e2c_u(t_64, t_65);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = k_strata_kernel_ui_elements_69a404f6(a1);
t_69 = Tstd_Tuple2_63fbd647 { f_0: x_60, f_1: x_67 };
t_70 = t_69;
t_72 = 0u64;
t_73 = (t_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
let mut t_71: Tstd_Tuple2_8c469107;
let mut r_91: Tstd_Tuple2_63fbd647;
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = t_68[__nm_ix(t_72)].clone();
{ let __nm_s = t_71.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_76: Tstrata_types_UiForm;
let mut t_77: u8;
let mut r_81: Tstd_Tuple2_63fbd647;
v_76 = __f0;
t_77 = __nm_seq(&*{v_76.f_0}, &*{t_45.f_0.as_str()});
if (t_77) != 0 {
let mut t_78: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_79: u8;
let mut t_80: u8;
t_78 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_79 = k_std_set_has_d3ea80de_u(t_78, x_18.clone(), t_71.f_0);
t_80 = ((t_70.f_1) | (t_79));
r_81 = Tstd_Tuple2_63fbd647 { f_0: 1u8, f_1: t_80 };
} else {
r_81 = t_70;
}
r_91 = r_81;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
let mut v_82: Tstrata_types_UiAction;
let mut t_83: u8;
let mut r_87: Tstd_Tuple2_63fbd647;
v_82 = __f0;
t_83 = __nm_seq(&*{v_82.f_0}, &*{t_45.f_0.as_str()});
if (t_83) != 0 {
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: u8;
let mut t_86: u8;
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_set_has_d3ea80de_u(t_84, x_41.clone(), t_71.f_0);
t_86 = ((t_70.f_1) | (t_85));
r_87 = Tstd_Tuple2_63fbd647 { f_0: 1u8, f_1: t_86 };
} else {
r_87 = t_70;
}
r_91 = r_87;
}
_ => {
r_91 = t_70;
}
}
}
t_70 = r_91;
t_72 = (t_72).wrapping_add(1u64);
}
x_92 = t_70;
t_93 = ((x_92.f_0) ^ (1u8));
t_94 = ((x_92.f_1) | (t_93));
if (t_94) != 0 {
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_96 = k_std_set_insert_9d1a40e7_u(t_95, t_44, t_45.f_0);
} else {
r_96 = t_44;
}
r_97 = r_96;
} else {
r_97 = t_44;
}
r_103 = r_97;
return r_103;
}

pub fn k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Arc<String>) -> u8 {
let mut r_24: u8;
if (a0.f_2) != 0 {
let mut t_0: Tstrata_types_TenantSchema;
let mut r_15: u8;
let mut r_23: u8;
t_0 = a0.f_0.f_5.clone();
{ let __nm_s = t_0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_1: Tstd_Map_4319e4a8;
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_3: Tstrata_types_TenantOperationId;
let mut t_4: Tstd_Option_113152d7;
let mut r_14: u8;
v_1 = __f0;
t_2 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_3 = Tstrata_types_TenantOperationId { f_0: a1.clone() };
t_4 = k_std_map_get_086d788b_u(t_2, v_1, t_3);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_5: Tstrata_types_TenantOperationDef;
let mut t_6: u8;
let mut t_7: Big;
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_9: Tstd_Set_a4e5261e;
let mut t_10: Tstd_Set_a4e5261e;
let mut t_11: Tstd_Set_a4e5261e;
let mut t_12: Big;
let mut t_13: u8;
v_5 = __f0;
t_6 = v_5.f_3.f_0.clone();
t_7 = Big::S(0i64);
t_8 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_9 = v_5.f_3.f_1;
t_10 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0.clone(), a0.f_1);
t_11 = k_std_set_inter_a80d9909_u(t_8, t_9, t_10);
t_12 = k_std_set_size_906a4d9b(t_11);
t_13 = __nm_blt(t_7, t_12);
r_14 = ((t_6) | (t_13));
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
if (r_15) != 0 {
let mut r_22: u8;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_22 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_16: Tstrata_types_PrincipalId;
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8>;
let mut t_21: Arc<Vec<Tstd_Tuple2_075b27df>>;
v_16 = __f0;
t_20 = { let __c0 = a1; (Arc::new(move |_a0: Tstd_Tuple2_075b27df| -> u8 { k_strata_substrate_ui_Viewer_may_invoke_f9866706_u_l_17(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8>) };
t_21 = k_strata_kernel_agents_visible_operations_713587f8_u(a0.f_0, v_16);
r_22 = k_std_array_any_5f8b51ab_u(t_20, t_21);
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
} else {
r_23 = 0u8;
}
r_24 = r_23;
} else {
r_24 = 0u8;
}
return r_24;
}

pub fn k_strata_substrate_ui_Viewer_may_invoke_f9866706_u_l_17(mut cp_19: Arc<String>, mut a0: Tstd_Tuple2_075b27df) -> u8 {
let mut t_18: Arc<String>;
t_18 = a0.f_0.f_0;
return __nm_seq(&*{t_18}, &*{cp_19});
}

pub fn k_strata_substrate_ui_Viewer_may_open_2f1aab62_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_UiAuth) -> u8 {
let mut r_0: u8;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = 1u8;
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = a0.f_2;
}
_ => {
__nm_trap();
}
}
}
return r_0;
}

pub fn k_strata_substrate_ui_Viewer_may_query_73c92737(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_QueryId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_QueryId| -> u8 { k_strata_substrate_ui_Viewer_may_query_73c92737_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> u8>) };
}

pub fn k_strata_substrate_ui_Viewer_may_query_73c92737_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_QueryId) -> u8 {
return k_strata_substrate_ui_Viewer_may_query_73c92737_u(cp_1, a0);
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
return k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(cp_1, a0);
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut r_22: u8;
{ let __nm_s = a1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_22 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut x_1: Arc<String>;
let mut t_2: u8;
let mut t_3: u8;
let mut t_4: u8;
let mut t_5: u8;
let mut t_6: u8;
let mut t_7: u8;
let mut t_8: u8;
let mut r_21: u8;
v_0 = __f0;
x_1 = k_strata_kernel_json_str_types_Expr_b38783a3(v_0.clone());
t_2 = k_std_str_contains_d3ca5232_u(x_1.clone(), __nm_t37c21d16e3619723());
t_3 = k_std_str_contains_d3ca5232_u(x_1.clone(), __nm_t6632155433afdc90());
t_4 = k_std_str_contains_d3ca5232_u(x_1.clone(), __nm_tea0bef17aebc7063());
t_5 = k_std_str_contains_d3ca5232_u(x_1, __nm_t5b6c0817a60a0810());
t_6 = ((t_4) | (t_5));
t_7 = ((t_3) | (t_6));
t_8 = ((t_2) | (t_7));
if (t_8) != 0 {
r_21 = 1u8;
} else {
let mut x_9: Tstd_Set_a4e5261e;
let mut t_10: Tstd_Option_f8e46209;
let mut t_11: Tstd_Option_f8e46209;
let mut t_12: Tstd_Option_f8e46209;
let mut t_13: Tstd_Map_7ba94ddd;
let mut t_14: Tstrata_types_Timestamp;
let mut t_15: Tstd_Option_af2ab5ca;
let mut x_16: Tstrata_kernel_expr_Env;
let mut t_17: Tstrata_types_Result_f9bc265d;
let mut r_20: u8;
x_9 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0, a0.f_1.clone());
t_10 = __nm_c2ad431bdd3230290();
t_11 = __nm_c2ad431bdd3230290();
t_12 = __nm_c2ad431bdd3230290();
t_13 = k_std_map_empty_a5915e25();
t_14 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_15 = __nm_c748d5846b8237367();
x_16 = Tstrata_kernel_expr_Env { f_0: t_10, f_1: t_11, f_2: t_12, f_3: t_13, f_4: t_14, f_5: a0.f_1, f_6: x_9, f_7: t_15 };
t_17 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_0, x_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
let mut v_18: u8;
v_18 = __f0;
r_20 = v_18;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
r_20 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_21 = r_20;
}
r_22 = r_21;
}
_ => {
__nm_trap();
}
}
}
return r_22;
}

pub fn k_strata_substrate_ui_action_of_ec483613(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_action_of_ec483613_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_0(mut cp_8: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_action_of_ec483613_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_1(mut cp_6: Tstrata_types_TenantSchema, mut cp_7: Tstrata_substrate_ui_Narrow, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_action_of_ec483613_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_4: Tstrata_substrate_ui_Narrow, mut cp_5: Arc<String>, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
return k_strata_substrate_ui_action_of_ec483613_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_ui_action_of_ec483613_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_substrate_ui_Narrow, mut a2: Arc<String>, mut a3: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut r_17: Tstd_Option_48120f70;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C2(__f0) => {
let mut v_2: Tstrata_types_UiAction;
let mut t_4: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_5: u8;
let mut r_13: Tstd_Option_48120f70;
v_2 = __f0;
t_4 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_action_of_ec483613_u_l_3(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_5 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a1.clone(), t_4, a2);
if (t_5) != 0 {
let mut x_6: Tstrata_types_UiOutcome;
let mut x_7: Tstrata_types_UiAction;
let mut t_8: Arc<String>;
let mut x_9: Tstrata_types_Json;
let mut t_10: Tstrata_types_Json;
let mut t_11: Tstrata_types_Json;
let mut t_12: Tstd_Tuple2_10f8778a;
x_6 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u(a1.clone(), v_2.f_7);
x_7 = Tstrata_types_UiAction { f_0: v_2.f_0.clone(), f_1: v_2.f_1, f_2: v_2.f_2.clone(), f_3: v_2.f_3, f_4: v_2.f_4, f_5: v_2.f_5, f_6: v_2.f_6, f_7: x_6, f_8: v_2.f_8, f_9: v_2.f_9 };
t_8 = v_2.f_2.f_0;
x_9 = k_strata_substrate_ui_operation_shape_29c57a22_u(a0, t_8, a1);
t_10 = k_strata_kernel_json_types_UiAction_c921e25c(x_7);
t_11 = k_strata_substrate_ui_with_shape_67235d9d_u(t_10, x_9);
t_12 = Tstd_Tuple2_10f8778a { f_0: v_2.f_0, f_1: t_11 };
r_13 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_12)) };
} else {
r_13 = __nm_cffb5dd7679e12e82();
}
r_17 = r_13;
}
_ => {
r_17 = __nm_cffb5dd7679e12e82();
}
}
}
return r_17;
}

pub fn k_strata_substrate_ui_action_of_ec483613_u_l_3(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_1;
}

pub fn k_strata_substrate_ui_build_35c397a2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_substrate_ui_Narrow) -> Tstrata_substrate_ui_Definition {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_4: u64;
let mut t_5: u64;
let mut x_19: Tstd_Map_3e2222ea;
let mut t_20: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_21: Tstd_Tuple2_2187883f;
let mut t_22: Tstd_Tuple2_2187883f;
let mut t_24: u64;
let mut t_25: u64;
let mut t_82: Big;
let mut t_83: Big;
let mut t_84: u8;
let mut r_119: Tstrata_substrate_ui_Definition;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.build");
let mut t_3: Tstd_Tuple2_8c469107;
let mut r_18: Tstd_Map_3e2222ea;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C4(__f0) => {
let mut v_11: Tstrata_types_UiErrorMessage;
let mut t_12: Tstd_Option_6aa346c5;
let mut r_16: Tstd_Map_3e2222ea;
v_11 = __f0;
t_12 = k_strata_substrate_ui_Narrow_message_64f2611c_u(a1.clone(), v_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6aa346c5::C0 => {
r_16 = t_2;
}
__nm_Tstd_Option_6aa346c5::C1(__f0) => {
let mut v_13: Tstrata_types_UiErrorMessage;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstrata_types_Json;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(v_13);
r_16 = k_std_map_insert_a965dc39_u(t_14, t_2, t_3.f_0, t_15);
}
_ => {
__nm_trap();
}
}
}
r_18 = r_16;
}
_ => {
r_18 = t_2;
}
}
}
t_2 = r_18;
t_4 = (t_4).wrapping_add(1u64);
}
x_19 = t_2;
t_20 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_21 = k_strata_substrate_ui_build_35c397a2_u_kc56f3f08();
t_22 = t_21;
t_24 = 0u64;
t_25 = (t_20.len() as u64);
'l_L_26: loop {
__nm_tick("strata.substrate.ui.build");
let mut t_23: Tstd_Tuple2_8c469107;
let mut r_81: Tstd_Tuple2_2187883f;
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_23.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_27: Tstrata_types_UiScreen;
v_27 = __f0.clone();
r_81 = k_strata_substrate_ui_build_35c397a2_u_o0(a1.clone(), t_23, a0.clone(), v_27, t_22);
}
_ => {
r_81 = t_22;
}
}
}
t_22 = r_81;
t_24 = (t_24).wrapping_add(1u64);
}
t_82 = k_std_map_size_a9803e75(x_19.clone());
t_83 = Big::S(0i64);
t_84 = __nm_beq(t_82, t_83);
if (t_84) != 0 {
let mut x_85: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut x_86: Tstd_Map_3e2222ea;
let mut t_87: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>;
let mut t_88: Tstrata_types_Json;
let mut t_89: Arc<String>;
let mut t_90: u64;
let mut t_91: Tstrata_substrate_ui_Manifest;
x_85 = t_22.f_0;
x_86 = t_22.f_1;
t_87 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_88 = k_strata_kernel_json_array_1e416ad6_u(t_87, x_85.clone());
t_89 = k_strata_kernel_canon_hash_of_d98d0076(t_88);
t_90 = a0.f_0.f_0;
t_91 = Tstrata_substrate_ui_Manifest { f_0: t_89, f_1: t_90, f_2: x_85 };
r_119 = Tstrata_substrate_ui_Definition { f_0: t_91, f_1: x_86 };
} else {
r_119 = k_strata_substrate_ui_build_35c397a2_u_o1(x_19, t_22, a0);
}
return r_119;
}

fn k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t9515948451f1ed54())) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kd657187e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_build_35c397a2_u_kd657187e, k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init)) }

pub fn k_strata_substrate_ui_build_35c397a2_u_o0(mut a1: Tstrata_substrate_ui_Narrow, mut t_23: Tstd_Tuple2_8c469107, mut a0: Tstrata_types_TenantSchema, mut v_27: Tstrata_types_UiScreen, mut t_22: Tstd_Tuple2_2187883f) -> Tstd_Tuple2_2187883f {
let mut t_29: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_30: u8;
let mut r_75: Tstd_Tuple2_2187883f;
let mut r_81: Tstd_Tuple2_2187883f;
t_29 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_build_35c397a2_u_l_28(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_30 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a1.clone(), t_29, t_23.f_0.clone());
if (t_30) != 0 {
let mut x_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>;
let mut x_33: Tstd_Map_3e2222ea;
let mut t_34: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>;
let mut x_35: Tstd_Map_3e2222ea;
let mut t_36: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>;
let mut x_37: Tstd_Map_3e2222ea;
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_45: Tstd_Map_3e2222ea;
let mut t_46: Tstrata_types_Json;
let mut t_47: Tstd_Map_3e2222ea;
let mut t_48: Tstrata_types_Json;
let mut t_49: Tstd_Map_3e2222ea;
let mut t_50: Tstrata_types_Json;
let mut t_51: Tstd_Map_3e2222ea;
let mut t_52: Tstrata_types_Json;
let mut t_53: Tstd_Map_3e2222ea;
let mut t_54: Tstrata_types_Json;
let mut t_55: Tstd_Map_3e2222ea;
let mut t_56: Tstrata_types_Json;
let mut t_57: Tstd_Map_3e2222ea;
let mut t_58: Tstrata_types_Json;
let mut t_59: Tstd_Map_3e2222ea;
let mut x_60: Tstrata_types_Json;
let mut x_61: Arc<String>;
let mut x_62: Arc<String>;
let mut t_63: Tstd_Option_ac72a09a;
let mut t_64: Tstd_Option_ac72a09a;
let mut t_65: Tstd_Option_ac72a09a;
let mut t_66: Tstrata_types_Json;
let mut t_67: Tstd_Option_ac72a09a;
let mut t_68: Tstrata_types_Json;
let mut t_69: Tstd_Option_ac72a09a;
let mut t_70: Tstd_Option_fc93d43d;
let mut x_71: Tstrata_substrate_ui_ManifestEntry;
let mut t_72: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut t_73: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_74: Tstd_Map_3e2222ea;
x_31 = k_strata_substrate_ui_section_shapes_4580cc46_u(a0.clone(), v_27.f_1.clone(), a1.clone());
t_32 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_form_of_5b4182b5(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_33 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_23.f_0.clone(), a1.clone(), t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_action_of_ec483613(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_35 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_23.f_0.clone(), a1.clone(), t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_live_of_50d8820a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_37 = k_strata_substrate_ui_on_screen_885324c0_u(a0, t_23.f_0.clone(), a1, t_36);
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_42 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_std_map_empty_0cbb3f3c();
t_46 = k_strata_substrate_ui_build_35c397a2_u_k93f5dec3();
t_47 = k_std_map_insert_a965dc39_u(t_44, t_45, __nm_t08f0939b59186bba(), t_46);
t_48 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_23.f_0.clone())) };
t_49 = k_std_map_insert_a965dc39_u(t_43, t_47, __nm_tfde4253a55b7c4de(), t_48);
t_50 = k_strata_kernel_json_types_UiScreen_94ceb609(v_27.clone());
t_51 = k_std_map_insert_a965dc39_u(t_42, t_49, __nm_t1f80f27a94a67389(), t_50);
t_52 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_31)) };
t_53 = k_std_map_insert_a965dc39_u(t_41, t_51, __nm_taa009a244ca756a6(), t_52);
t_54 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
t_55 = k_std_map_insert_a965dc39_u(t_40, t_53, __nm_t7387539cbbc4e4bb(), t_54);
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_35)) };
t_57 = k_std_map_insert_a965dc39_u(t_39, t_55, __nm_t4eb20921f33ca459(), t_56);
t_58 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_37)) };
t_59 = k_std_map_insert_a965dc39_u(t_38, t_57, __nm_tf06c2ecf16ad0c70(), t_58);
x_60 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_59)) };
x_61 = k_strata_kernel_canon_hash_of_d98d0076(x_60.clone());
x_62 = v_27.f_1.f_0;
t_63 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_27.f_0)) };
t_64 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_62)) };
t_65 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_27.f_2)) };
t_66 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(v_27.f_3);
t_67 = k_strata_substrate_ui_text_of_b355fb82(t_66);
t_68 = k_strata_kernel_json_types_UiAuth_d0fd9064(v_27.f_4);
t_69 = k_strata_substrate_ui_text_of_b355fb82(t_68);
t_70 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(v_27.f_5)) };
x_71 = Tstrata_substrate_ui_ManifestEntry { f_0: __nm_t1f80f27a94a67389(), f_1: t_23.f_0, f_2: x_61.clone(), f_3: t_63, f_4: t_64, f_5: t_65, f_6: t_67, f_7: t_69, f_8: t_70 };
t_72 = { let mut __t = t_22.f_0; let __v = x_71; __nm_push("strata.substrate.ui.build", &mut __t, __v); __t };
t_73 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_74 = k_std_map_insert_a965dc39_u(t_73, t_22.f_1, x_61, x_60);
r_75 = Tstd_Tuple2_2187883f { f_0: t_72, f_1: t_74 };
} else {
r_75 = t_22;
}
r_81 = r_75;
return r_81;
}

pub fn k_strata_substrate_ui_build_35c397a2_u_o1(mut x_19: Tstd_Map_3e2222ea, mut t_22: Tstd_Tuple2_2187883f, mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_93: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_94: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_95: Tstd_Map_3e2222ea;
let mut t_96: Tstrata_types_Json;
let mut t_97: Tstd_Map_3e2222ea;
let mut t_98: Tstrata_types_Json;
let mut t_99: Tstd_Map_3e2222ea;
let mut t_100: Tstrata_types_Json;
let mut t_101: Tstd_Map_3e2222ea;
let mut x_102: Tstrata_types_Json;
let mut x_103: Arc<String>;
let mut t_104: Tstd_Option_ac72a09a;
let mut t_105: Tstd_Option_ac72a09a;
let mut t_106: Tstd_Option_ac72a09a;
let mut t_107: Tstd_Option_ac72a09a;
let mut t_108: Tstd_Option_ac72a09a;
let mut t_109: Tstd_Option_fc93d43d;
let mut x_110: Tstrata_substrate_ui_ManifestEntry;
let mut x_111: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_113: Tstd_Map_3e2222ea;
let mut t_114: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>;
let mut t_115: Tstrata_types_Json;
let mut t_116: Arc<String>;
let mut t_117: u64;
let mut t_118: Tstrata_substrate_ui_Manifest;
let mut r_119: Tstrata_substrate_ui_Definition;
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_93 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_94 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_95 = k_std_map_empty_0cbb3f3c();
t_96 = k_strata_substrate_ui_build_35c397a2_u_kd657187e();
t_97 = k_std_map_insert_a965dc39_u(t_94, t_95, __nm_t08f0939b59186bba(), t_96);
t_98 = k_strata_substrate_ui_build_35c397a2_u_kd657187e();
t_99 = k_std_map_insert_a965dc39_u(t_93, t_97, __nm_tfde4253a55b7c4de(), t_98);
t_100 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_101 = k_std_map_insert_a965dc39_u(t_92, t_99, __nm_tba85a7e78f79845b(), t_100);
x_102 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_101)) };
x_103 = k_strata_kernel_canon_hash_of_d98d0076(x_102.clone());
t_104 = __nm_ce976b50b3a22bcf2();
t_105 = __nm_ce976b50b3a22bcf2();
t_106 = __nm_ce976b50b3a22bcf2();
t_107 = __nm_ce976b50b3a22bcf2();
t_108 = __nm_ce976b50b3a22bcf2();
t_109 = __nm_c99d0c1fe876cd729();
x_110 = Tstrata_substrate_ui_ManifestEntry { f_0: __nm_t9515948451f1ed54(), f_1: __nm_t9515948451f1ed54(), f_2: x_103.clone(), f_3: t_104, f_4: t_105, f_5: t_106, f_6: t_107, f_7: t_108, f_8: t_109 };
x_111 = { let mut __t = t_22.f_0; let __v = x_110; __nm_push("strata.substrate.ui.build", &mut __t, __v); __t };
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_113 = k_std_map_insert_a965dc39_u(t_112, t_22.f_1, x_103, x_102);
t_114 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_115 = k_strata_kernel_json_array_1e416ad6_u(t_114, x_111.clone());
t_116 = k_strata_kernel_canon_hash_of_d98d0076(t_115);
t_117 = a0.f_0.f_0;
t_118 = Tstrata_substrate_ui_Manifest { f_0: t_116, f_1: t_117, f_2: x_111 };
r_119 = Tstrata_substrate_ui_Definition { f_0: t_118, f_1: x_113 };
return r_119;
}

pub fn k_strata_substrate_ui_definition_40f6d044(mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstd_Option_0c3d9270;
let mut t_1: Tstd_Option_91649729;
let mut t_2: Tstrata_substrate_ui_Narrow;
t_0 = __nm_c0d5c8910c10c79fb();
t_1 = __nm_ca703a342d7d11f44();
t_2 = Tstrata_substrate_ui_Narrow { f_0: t_0, f_1: t_1 };
return k_strata_substrate_ui_build_35c397a2_u(a0, t_2);
}

pub fn k_strata_substrate_ui_definition_for_3cf60eaf(mut a0: Tstrata_substrate_ui_Viewer) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstrata_types_TenantSchema;
let mut x_1: Tstrata_substrate_ui_Kept;
let mut t_2: Tstrata_types_TenantSchema;
let mut t_3: Tstd_Option_0c3d9270;
let mut t_4: Tstd_Option_91649729;
let mut t_5: Tstrata_substrate_ui_Narrow;
t_0 = a0.f_0.f_5.clone();
x_1 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(a0.clone(), t_0);
t_2 = a0.f_0.f_5.clone();
t_3 = Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C1(a0)) };
t_4 = Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C1(x_1)) };
t_5 = Tstrata_substrate_ui_Narrow { f_0: t_3, f_1: t_4 };
return k_strata_substrate_ui_build_35c397a2_u(t_2, t_5);
}

pub fn k_strata_substrate_ui_form_of_5b4182b5(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_form_of_5b4182b5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_0(mut cp_8: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_form_of_5b4182b5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_1(mut cp_6: Tstrata_types_TenantSchema, mut cp_7: Tstrata_substrate_ui_Narrow, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_form_of_5b4182b5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_4: Tstrata_substrate_ui_Narrow, mut cp_5: Arc<String>, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
return k_strata_substrate_ui_form_of_5b4182b5_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_substrate_ui_Narrow, mut a2: Arc<String>, mut a3: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut r_17: Tstd_Option_48120f70;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_1: Tstrata_types_UiForm;
let mut t_3: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_4: u8;
let mut r_12: Tstd_Option_48120f70;
v_1 = __f0;
t_3 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_form_of_5b4182b5_u_l_2(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_4 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a1.clone(), t_3, a2);
if (t_4) != 0 {
let mut x_5: Tstrata_types_UiOutcome;
let mut x_6: Tstrata_types_UiForm;
let mut t_7: Arc<String>;
let mut x_8: Tstrata_types_Json;
let mut t_9: Tstrata_types_Json;
let mut t_10: Tstrata_types_Json;
let mut t_11: Tstd_Tuple2_10f8778a;
x_5 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u(a1.clone(), v_1.f_4);
x_6 = Tstrata_types_UiForm { f_0: v_1.f_0.clone(), f_1: v_1.f_1.clone(), f_2: v_1.f_2, f_3: v_1.f_3, f_4: x_5, f_5: v_1.f_5, f_6: v_1.f_6 };
t_7 = v_1.f_1.f_0;
x_8 = k_strata_substrate_ui_operation_shape_29c57a22_u(a0, t_7, a1);
t_9 = k_strata_kernel_json_types_UiForm_3b7013e9(x_6);
t_10 = k_strata_substrate_ui_with_shape_67235d9d_u(t_9, x_8);
t_11 = Tstd_Tuple2_10f8778a { f_0: v_1.f_0, f_1: t_10 };
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_11)) };
} else {
r_12 = __nm_cffb5dd7679e12e82();
}
r_17 = r_12;
}
_ => {
r_17 = __nm_cffb5dd7679e12e82();
}
}
}
return r_17;
}

pub fn k_strata_substrate_ui_kind_object_b3016448(mut a0: Arc<String>) -> Tstd_Option_e247e6e2 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_24: Tstd_Option_e247e6e2;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t51426dc2863367d8());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_24 = __nm_c6a9e8e51cbb18f01();
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u64;
let mut x_11: Arc<String>;
let mut x_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_18: Arc<String>;
let mut x_19: Arc<String>;
let mut t_20: Tstrata_types_Result_7a93bc8b;
let mut r_23: Tstd_Option_e247e6e2;
t_3 = Big::S(1i64);
t_4 = __nm_badd(x_0.clone(), t_3);
t_5 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
t_6 = __nm_bsub(t_5, x_0);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{"str.slice: range out of bounds"});
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{a0.as_str()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.as_str()}, t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{"str.slice: not on character boundaries"});
} else {
}
x_11 = __nm_sslice(&*{a0}, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
x_12 = k_std_str_find_f01bda8b_u(x_11.clone(), __nm_t3a586aaa070548f1());
t_13 = Big::S(0i64);
t_14 = __nm_blt(x_12.clone(), t_13);
if (t_14) != 0 {
r_18 = x_11;
} else {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u64;
t_15 = Big::S(0i64);
t_16 = __nm_bofu(((__nm_sblen(&*{x_11.as_str()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(x_12.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_15.clone()), x_12.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(x_12.clone())) as u64));
if ((((((__nm_sbound(&*{x_11.as_str()}, ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_11.as_str()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{"str.slice: not on character boundaries"});
} else {
}
r_18 = __nm_sslice(&*{x_11}, ((__nm_btos(t_15)) as u64), ((__nm_btos(x_12)) as u64));
}
x_19 = r_18;
t_20 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(x_19);
{ let __nm_s = t_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_21: Tstrata_types_ObjectTypeId;
v_21 = __f0;
r_23 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_21)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
r_23 = __nm_c6a9e8e51cbb18f01();
}
_ => {
__nm_trap();
}
}
}
r_24 = r_23;
}
return r_24;
}

pub fn k_strata_substrate_ui_live_of_50d8820a(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_live_of_50d8820a_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_0(mut cp_8: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = cp_8; let __c1 = a0; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_live_of_50d8820a_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_1(mut cp_6: Tstrata_types_TenantSchema, mut cp_7: Tstrata_substrate_ui_Narrow, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_6; let __c1 = cp_7; let __c2 = a0; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_live_of_50d8820a_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_2(mut cp_3: Tstrata_types_TenantSchema, mut cp_4: Tstrata_substrate_ui_Narrow, mut cp_5: Arc<String>, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
return k_strata_substrate_ui_live_of_50d8820a_u(cp_3, cp_4, cp_5, a0);
}

pub fn k_strata_substrate_ui_live_of_50d8820a_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_substrate_ui_Narrow, mut a2: Arc<String>, mut a3: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut r_8: Tstd_Option_48120f70;
{ let __nm_s = a3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C3(__f0) => {
let mut v_3: Tstrata_types_UiLiveBinding;
let mut t_4: Tstrata_types_Json;
let mut t_5: Tstd_Tuple2_10f8778a;
v_3 = __f0;
t_4 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30(v_3.clone());
t_5 = Tstd_Tuple2_10f8778a { f_0: v_3.f_0, f_1: t_4 };
r_8 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_5)) };
}
_ => {
r_8 = __nm_cffb5dd7679e12e82();
}
}
}
return r_8;
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstrata_types_Json {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_deb6976a;
let mut r_4: Tstd_Option_ac72a09a;
let mut x_5: Tstd_Option_ac72a09a;
let mut x_6: Tstd_Option_414b82b7;
let mut r_8: Tstd_Option_e67dac91;
let mut x_9: Tstd_Option_e67dac91;
let mut r_11: Tstd_Option_e67dac91;
let mut x_12: Tstd_Option_e67dac91;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Tstd_Map_3e2222ea;
let mut r_19: Tstrata_types_Json;
let mut t_20: Tstd_Map_3e2222ea;
let mut t_21: Tstrata_types_Json;
let mut t_22: Tstd_Map_3e2222ea;
let mut r_24: Tstd_Option_ac72a09a;
let mut r_26: Tstrata_types_Json;
let mut t_27: Tstd_Map_3e2222ea;
let mut r_29: Tstd_Option_ac72a09a;
let mut r_31: Tstrata_types_Json;
let mut t_32: Tstd_Map_3e2222ea;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_4 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_2: Tstrata_types_QueryDef;
let mut t_3: Arc<String>;
v_2 = __f0;
t_3 = v_2.f_1.f_0;
r_4 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_3)) };
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
x_6 = k_strata_kernel_aggregates_section_aggrega_402e7555_u(a0, a1, a2.clone());
{ let __nm_s = x_6.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_8 = __nm_c7d08040f59e2978b();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_7: Tstrata_types_AggregateDef;
v_7 = __f0.clone();
r_8 = v_7.f_3;
}
_ => {
__nm_trap();
}
}
}
x_9 = r_8;
{ let __nm_s = x_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_414b82b7::C0 => {
r_11 = __nm_c7d08040f59e2978b();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
let mut v_10: Tstrata_types_AggregateDef;
v_10 = __f0;
r_11 = v_10.f_4;
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_std_map_empty_0cbb3f3c();
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_19 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_18: Arc<String>;
v_18 = __f0;
r_19 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_18)) };
}
_ => {
__nm_trap();
}
}
}
t_20 = k_std_map_insert_a965dc39_u(t_16, t_17, __nm_t4fedd35a5b9918c4(), r_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a2.f_0)) };
t_22 = k_std_map_insert_a965dc39_u(t_15, t_20, __nm_t6637f98eefd5393d(), t_21);
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_24 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_23: Tstrata_types_FieldId;
v_23 = __f0;
r_24 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_23.f_0)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_26 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_25: Arc<String>;
v_25 = __f0;
r_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_25)) };
}
_ => {
__nm_trap();
}
}
}
t_27 = k_std_map_insert_a965dc39_u(t_14, t_22, __nm_t7de66865b572c372(), r_26);
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_29 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_28: Tstrata_types_FieldId;
v_28 = __f0;
r_29 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_28.f_0)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_31 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_30)) };
}
_ => {
__nm_trap();
}
}
}
t_32 = k_std_map_insert_a965dc39_u(t_13, t_27, __nm_tf08a4150a5920381(), r_31);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_32)) };
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut x_0: Tstd_Option_15e9a4e0;
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_c840c1c2;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Tstrata_types_Json;
let mut x_6: Tstd_Map_3e2222ea;
let mut r_16: Tstd_Option_e67dac91;
let mut r_20: Tstd_Map_3e2222ea;
let mut x_21: Tstd_Map_3e2222ea;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut r_67: Arc<Vec<Tstrata_types_Json>>;
let mut t_68: Tstrata_types_Json;
x_0 = k_strata_kernel_ui_presentation_of_79e1ccba_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_72d7be2b_u(t_1, a0.f_1, a1.clone());
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1.f_0)) };
x_6 = k_std_map_insert_a965dc39_u(t_3, t_4, __nm_t4fedd35a5b9918c4(), t_5);
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_16 = __nm_c7d08040f59e2978b();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_7: Tstrata_types_ObjectTypeDef;
let mut x_8: Tstd_Option_e67dac91;
let mut r_15: Tstd_Option_e67dac91;
v_7 = __f0.clone();
x_8 = k_strata_substrate_project_title_field_ec951105_u(v_7.clone(), x_0.clone());
{ let __nm_s = x_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_15 = __nm_c7d08040f59e2978b();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_9: Tstrata_types_FieldId;
let mut t_10: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_0e9265c3;
let mut r_13: u8;
let mut r_14: Tstd_Option_e67dac91;
v_9 = __f0;
t_10 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_57f6cd71_u(t_10, v_7.f_2, v_9.clone());
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_13 = 1u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_12: Tstrata_types_FieldDef;
v_12 = __f0;
r_13 = k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(a2.clone(), v_12);
}
_ => {
__nm_trap();
}
}
}
if (r_13) != 0 {
r_14 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_9)) };
} else {
r_14 = __nm_c7d08040f59e2978b();
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_20 = x_6;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_17: Tstrata_types_FieldId;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Tstrata_types_Json;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_17.f_0)) };
r_20 = k_std_map_insert_a965dc39_u(t_18, x_6, __nm_tcc65a358ebe2d6d4(), t_19);
}
_ => {
__nm_trap();
}
}
}
x_21 = r_20;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_67 = k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
let mut v_23: Tstrata_types_ObjectTypeDef;
let mut t_26: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_27: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_28: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_62: Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>;
let mut t_63: Arc<Vec<Tstrata_types_Json>>;
let mut t_64: u64;
let mut t_65: u64;
v_23 = __f0;
t_26 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_substrate_ui_object_shape_e5001e25_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_27 = k_std_map_values_e3472a93(v_23.f_2);
t_28 = k_std_array_filter_429c75dc_u(t_26, t_27);
t_62 = { let __c0 = a2; let __c1 = x_0; (Arc::new(move |_a0: Tstrata_types_FieldDef| -> Tstrata_types_Json { k_strata_substrate_ui_object_shape_e5001e25_u_l_29(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>) };
t_63 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_64 = 0u64;
t_65 = (t_28.len() as u64);
'l_L_66: loop {
__nm_tick("strata.substrate.ui.object_shape");
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
{ let __v = (&*(t_62.clone()))(t_28[__nm_ix(t_64)].clone()); __nm_push("strata.substrate.ui.object_shape", &mut t_63, __v); }
t_64 = (t_64).wrapping_add(1u64);
}
r_67 = t_63;
}
_ => {
__nm_trap();
}
}
}
t_68 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(r_67)) };
return k_std_map_insert_a965dc39_u(t_22, x_21, __nm_tfb57c70901b14bad(), t_68);
}

fn k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c() -> Arc<Vec<Tstrata_types_Json>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c, k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c__nm_init)) }

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_l_24(mut cp_25: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(cp_25, a0);
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_l_29(mut cp_36: Tstrata_substrate_ui_Narrow, mut cp_43: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_FieldDef) -> Tstrata_types_Json {
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<String>;
let mut t_33: Tstrata_types_Json;
let mut x_34: Tstd_Map_3e2222ea;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Arc<String>;
let mut t_38: Tstrata_types_Json;
let mut x_39: Tstd_Map_3e2222ea;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Tstrata_types_Json;
let mut x_42: Tstd_Map_3e2222ea;
let mut r_46: Tstd_Option_502d9016;
let mut r_61: Tstd_Map_3e2222ea;
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_std_map_empty_0cbb3f3c();
t_32 = a0.f_0.f_0.clone();
t_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_32)) };
x_34 = k_std_map_insert_a965dc39_u(t_30, t_31, __nm_tfde4253a55b7c4de(), t_33);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = k_strata_substrate_ui_type_name_b2d3f04f_u(a0.f_2, cp_36);
t_38 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_37)) };
x_39 = k_std_map_insert_a965dc39_u(t_35, x_34, __nm_tfd54bc21bfb4e0e1(), t_38);
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0.f_3)) };
x_42 = k_std_map_insert_a965dc39_u(t_40, x_39, __nm_tbccf9675ddb4e96c(), t_41);
{ let __nm_s = cp_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_46 = __nm_cca4a86d84e9265b4();
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
let mut v_44: Tstrata_types_UiPresentation;
let mut t_45: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
v_44 = __f0;
t_45 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_46 = k_std_map_get_f9cf6093_u(t_45, v_44.f_2, a0.f_0);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_502d9016::C0 => {
r_61 = x_42;
}
__nm_Tstd_Option_502d9016::C1(__f0) => {
let mut v_47: Tstrata_types_UiFieldDisplay;
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Tstrata_types_Json;
let mut x_50: Tstd_Map_3e2222ea;
let mut r_60: Tstd_Map_3e2222ea;
v_47 = __f0;
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd(v_47.f_0);
x_50 = k_std_map_insert_a965dc39_u(t_48, x_42, __nm_t4d54f4973a3bbac5(), t_49);
{ let __nm_s = v_47.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_60 = x_50;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
let mut v_51: Tstd_Map_f7883c28;
let mut t_52: Big;
let mut t_53: Big;
let mut t_54: u8;
let mut r_59: Tstd_Map_3e2222ea;
v_51 = __f0;
t_52 = Big::S(0i64);
t_53 = k_std_map_size_a78ed819(v_51.clone());
t_54 = __nm_blt(t_52, t_53);
if (t_54) != 0 {
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_58: Tstrata_types_Json;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_58 = k_strata_kernel_json_map_d0e81648_u(t_56, t_57, v_51);
r_59 = k_std_map_insert_a965dc39_u(t_55, x_50, __nm_t68dc801a7b886e33(), t_58);
} else {
r_59 = x_50;
}
r_60 = r_59;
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
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_61)) };
}

pub fn k_strata_substrate_ui_on_screen_885324c0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_substrate_ui_Narrow, mut a3: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstd_Map_3e2222ea;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.on_screen");
let mut t_3: Tstd_Tuple2_8c469107;
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>;
let mut t_9: Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>;
let mut t_10: Tstd_Option_48120f70;
let mut r_15: Tstd_Map_3e2222ea;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = (&*(a3.clone()))(a0.clone());
t_8 = (&*(t_7))(a2.clone());
t_9 = (&*(t_8))(t_3.f_0.clone());
t_10 = (&*(t_9))(t_3.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_48120f70::C0 => {
r_15 = t_2;
}
__nm_Tstd_Option_48120f70::C1(__f0) => {
let mut v_11: Tstd_Tuple2_10f8778a;
let mut t_12: u8;
let mut r_14: Tstd_Map_3e2222ea;
v_11 = __f0;
t_12 = __nm_seq(&*{v_11.f_0}, &*{a1.as_str()});
if (t_12) != 0 {
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_14 = k_std_map_insert_a965dc39_u(t_13, t_2, t_3.f_0, v_11.f_1);
} else {
r_14 = t_2;
}
r_15 = r_14;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_15;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_substrate_ui_Narrow) -> Tstrata_types_Json {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Map_3e2222ea;
let mut t_2: Tstrata_types_Json;
let mut x_3: Tstd_Map_3e2222ea;
let mut r_36: Tstrata_types_Json;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1.clone())) };
x_3 = k_std_map_insert_a965dc39_u(t_0, t_1, __nm_t96f2c46d1f2c20ba(), t_2);
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_36 = k_strata_substrate_ui_fingerprinted_53114fbd(x_3);
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_4: Tstd_Map_4319e4a8;
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_6: Tstrata_types_TenantOperationId;
let mut t_7: Tstd_Option_113152d7;
let mut r_35: Tstrata_types_Json;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_6 = Tstrata_types_TenantOperationId { f_0: a1.clone() };
t_7 = k_std_map_get_086d788b_u(t_5, v_4, t_6);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_35 = k_strata_substrate_ui_fingerprinted_53114fbd(x_3);
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
let mut v_8: Tstrata_types_TenantOperationDef;
let mut t_22: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>;
let mut t_23: Arc<Vec<Tstrata_types_Json>>;
let mut t_24: u64;
let mut t_25: u64;
let mut x_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Tstd_Map_3e2222ea;
let mut t_31: Tstrata_types_Json;
let mut t_32: Tstd_Map_3e2222ea;
let mut t_33: Tstrata_types_Json;
let mut x_34: Tstd_Map_3e2222ea;
v_8 = __f0;
t_22 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_substrate_ui_operation_shape_29c57a22_u_l_9(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_23 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_24 = 0u64;
t_25 = (v_8.f_2.len() as u64);
'l_L_26: loop {
__nm_tick("strata.substrate.ui.operation_shape");
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
{ let __v = (&*(t_22.clone()))(v_8.f_2[__nm_ix(t_24)].clone()); __nm_push("strata.substrate.ui.operation_shape", &mut t_23, __v); }
t_24 = (t_24).wrapping_add(1u64);
}
x_27 = t_23;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_std_map_empty_0cbb3f3c();
t_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1)) };
t_32 = k_std_map_insert_a965dc39_u(t_29, t_30, __nm_t96f2c46d1f2c20ba(), t_31);
t_33 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(x_27)) };
x_34 = k_std_map_insert_a965dc39_u(t_28, t_32, __nm_t2b56ebfb59891868(), t_33);
r_35 = k_strata_substrate_ui_fingerprinted_53114fbd(x_34);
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

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_l_9(mut cp_16: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Map_3e2222ea;
let mut t_14: Tstrata_types_Json;
let mut t_15: Tstd_Map_3e2222ea;
let mut t_17: Arc<String>;
let mut t_18: Tstrata_types_Json;
let mut t_19: Tstd_Map_3e2222ea;
let mut t_20: Tstrata_types_Json;
let mut t_21: Tstd_Map_3e2222ea;
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_empty_0cbb3f3c();
t_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
t_15 = k_std_map_insert_a965dc39_u(t_12, t_13, __nm_tb3567205c278791d(), t_14);
t_17 = k_strata_substrate_ui_type_name_b2d3f04f_u(a0.f_1, cp_16);
t_18 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_17)) };
t_19 = k_std_map_insert_a965dc39_u(t_11, t_15, __nm_tfd54bc21bfb4e0e1(), t_18);
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0.f_2)) };
t_21 = k_std_map_insert_a965dc39_u(t_10, t_19, __nm_tbccf9675ddb4e96c(), t_20);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_21)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Option_e3f30334> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewId| -> Tstd_Option_e3f30334 { k_strata_substrate_ui_screen_view_access_087086f8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Option_e3f30334>) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
return k_strata_substrate_ui_screen_view_access_087086f8_u(cp_1, a0);
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_5: u64;
let mut t_6: u64;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut t_18: Tstrata_types_TenantSchema;
let mut x_19: Tstrata_substrate_ui_Kept;
let mut x_20: Tstd_Set_284063f7;
let mut t_21: Tstrata_types_TenantSchema;
let mut t_22: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_23: Tstd_Option_7596ef2f;
let mut r_25: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut x_26: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_27: Arc<Vec<Arc<String>>>;
let mut t_28: Arc<Vec<Arc<String>>>;
let mut t_30: u64;
let mut t_31: u64;
let mut x_36: Arc<Vec<Arc<String>>>;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: u8;
let mut r_49: Tstd_Option_e3f30334;
t_0 = a0.f_0.f_5.clone();
t_1 = k_strata_kernel_ui_elements_69a404f6(t_0);
t_2 = k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
let mut t_4: Tstd_Tuple2_8c469107;
let mut r_16: Arc<Vec<Arc<String>>>;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_8: Tstrata_types_UiScreen;
let mut t_9: u8;
let mut r_10: Arc<Vec<Arc<String>>>;
v_8 = __f0;
t_9 = k_strata_types_ViewId_eq_65b841fe_u(v_8.f_1, a1.clone());
if (t_9) != 0 {
r_10 = { let mut __t = t_3; let __v = t_4.f_0; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_10 = t_3;
}
r_16 = r_10;
}
_ => {
r_16 = t_3;
}
}
}
t_3 = r_16;
t_5 = (t_5).wrapping_add(1u64);
}
x_17 = t_3;
t_18 = a0.f_0.f_5.clone();
x_19 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(a0.clone(), t_18);
x_20 = x_19.f_2;
t_21 = a0.f_0.f_5.clone();
t_22 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_23 = k_std_map_get_da988c1c_u(t_22, t_21.f_9, a1);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_25 = k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_24: Tstrata_types_ViewDef;
v_24 = __f0;
r_25 = k_std_map_entries_c42aab45(v_24.f_3);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
t_27 = k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82();
t_28 = t_27;
t_30 = 0u64;
t_31 = (x_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
let mut t_29: Tstd_Tuple2_12d38a66;
let mut t_33: Tstrata_types_QueryId;
let mut t_34: u8;
let mut r_35: Arc<Vec<Arc<String>>>;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = x_26[__nm_ix(t_30)].clone();
t_33 = t_29.f_1.f_0;
t_34 = k_strata_substrate_ui_Viewer_may_query_73c92737_u(a0.clone(), t_33);
if (t_34) != 0 {
r_35 = { let mut __t = t_28; let __v = t_29.f_0; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_35 = t_28;
}
t_28 = r_35;
t_30 = (t_30).wrapping_add(1u64);
}
x_36 = t_28;
t_37 = __nm_bofu((((x_17.len() as u64)) as u128));
t_38 = Big::S(0i64);
t_39 = __nm_beq(t_37, t_38);
if (t_39) != 0 {
r_49 = __nm_cfb7bb8431c2b1e61();
} else {
let mut t_43: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_44: u8;
let mut r_48: Tstd_Option_e3f30334;
t_43 = { let __c0 = x_20; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_screen_view_access_087086f8_u_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_44 = k_std_array_any_2cbde623_u(t_43, x_17);
if (t_44) != 0 {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Set_284063f7;
let mut t_47: Tstd_Option_c8e7db2b;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_set_of_array_7ceb5b19_u(t_45, x_36);
t_47 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_46)) };
r_48 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_47)) };
} else {
r_48 = k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666();
}
r_49 = r_48;
}
return r_49;
}

fn k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82, k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82__nm_init)) }

fn k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666__nm_init() -> Tstd_Option_e3f30334 {
let mut t_0: Tstd_Option_c8e7db2b;
t_0 = __nm_c6c29b5aae6de8959();
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_0)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666() -> Tstd_Option_e3f30334 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666, k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666__nm_init)) }

fn k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd__nm_init() -> Arc<Vec<Tstd_Tuple2_12d38a66>> {
return Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd() -> Arc<Vec<Tstd_Tuple2_12d38a66>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd, k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd__nm_init)) }

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_l_40(mut cp_42: Tstd_Set_284063f7, mut a0: Arc<String>) -> u8 {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_41, cp_42, a0);
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ViewId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_7596ef2f;
let mut r_90: Tstd_Map_3e2222ea;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_da988c1c_u(t_0, a0.f_9.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_90 = k_std_map_empty_0cbb3f3c();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_2: Tstrata_types_ViewDef;
v_2 = __f0;
r_90 = k_strata_substrate_ui_section_shapes_4580cc46_u_o0(v_2, a2, a0);
}
_ => {
__nm_trap();
}
}
}
return r_90;
}

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t9dc9fd89e92834aa())) };
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e, k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e__nm_init)) }

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_o0(mut v_2: Tstrata_types_ViewDef, mut a2: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_3e2222ea {
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Tstd_Map_3e2222ea;
let mut t_7: u64;
let mut t_8: u64;
let mut r_90: Tstd_Map_3e2222ea;
t_3 = k_std_map_entries_c42aab45(v_2.f_3);
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.ui.section_shapes");
let mut t_6: Tstd_Tuple2_12d38a66;
let mut t_10: Tstrata_types_QueryId;
let mut t_11: u8;
let mut r_89: Tstd_Map_3e2222ea;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.f_0.clone();
t_11 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_10);
if (t_11) != 0 {
r_89 = k_strata_substrate_ui_section_shapes_4580cc46_u_o1(t_6, a0.clone(), t_5, a2.clone());
} else {
r_89 = t_5;
}
t_5 = r_89;
t_7 = (t_7).wrapping_add(1u64);
}
r_90 = t_5;
return r_90;
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_o1(mut t_6: Tstd_Tuple2_12d38a66, mut a0: Tstrata_types_TenantSchema, mut t_5: Tstd_Map_3e2222ea, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut t_12: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_13: Tstrata_types_QueryId;
let mut t_14: Tstd_Option_deb6976a;
let mut r_88: Tstd_Map_3e2222ea;
let mut r_89: Tstd_Map_3e2222ea;
t_12 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_13 = t_6.f_1.f_0.clone();
t_14 = k_std_map_get_44a7418e_u(t_12, a0.f_8.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_88 = t_5;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_15: Tstrata_types_QueryDef;
let mut x_16: Tstd_Map_3e2222ea;
let mut t_17: Tstd_Option_b8b0810d;
let mut r_23: Tstd_Map_3e2222ea;
let mut x_24: Tstd_Map_3e2222ea;
let mut r_28: Tstd_Map_3e2222ea;
let mut x_29: Tstd_Map_3e2222ea;
let mut t_30: Tstd_Option_cc8dbedf;
let mut r_52: Tstd_Map_3e2222ea;
let mut x_53: Tstd_Map_3e2222ea;
let mut t_54: Tstd_Option_6e9b9f74;
let mut r_76: Tstd_Map_3e2222ea;
let mut x_77: Tstd_Map_3e2222ea;
let mut x_78: Tstrata_types_Json;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_82: Tstd_Map_3e2222ea;
let mut t_83: u8;
let mut t_84: Tstrata_types_Json;
let mut t_85: Tstd_Map_3e2222ea;
let mut t_86: Tstd_Map_3e2222ea;
let mut t_87: Tstrata_types_Json;
v_15 = __f0;
x_16 = k_strata_substrate_ui_object_shape_e5001e25_u(a0.clone(), v_15.f_1, a2.clone());
t_17 = t_6.f_1.f_5.clone();
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_23 = x_16;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
let mut v_18: Tstrata_types_AggregateId;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Tstrata_types_Json;
let mut t_22: Tstd_Map_3e2222ea;
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_18.f_0)) };
t_22 = k_std_map_insert_a965dc39_u(t_20, x_16, __nm_t6637f98eefd5393d(), t_21);
r_23 = k_std_map_remove_4051ab66_u(t_19, t_22, __nm_tfb57c70901b14bad());
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
{ let __nm_s = v_15.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_28 = x_24;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Tstrata_types_Json;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e();
r_28 = k_std_map_insert_a965dc39_u(t_26, x_24, __nm_t3eb2cd34362f29f5(), t_27);
}
_ => {
__nm_trap();
}
}
}
x_29 = r_28;
t_30 = t_6.f_1.f_6.clone();
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_52 = x_29;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
let mut v_31: Tstd_Map_cca7c101;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u8;
let mut r_51: Tstd_Map_3e2222ea;
v_31 = __f0;
t_32 = k_std_map_size_b10a8f13(v_31.clone());
t_33 = Big::S(0i64);
t_34 = __nm_beq(t_32, t_33);
if (t_34) != 0 {
r_51 = x_29;
} else {
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Arc<Vec<Tstd_Tuple2_5e3756a3>>;
let mut t_37: Tstd_Map_3e2222ea;
let mut t_38: Tstd_Map_3e2222ea;
let mut t_40: u64;
let mut t_41: u64;
let mut t_50: Tstrata_types_Json;
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = k_std_map_entries_9d6fd27b(v_31);
t_37 = k_std_map_empty_0cbb3f3c();
t_38 = t_37;
t_40 = 0u64;
t_41 = (t_36.len() as u64);
'l_L_42: loop {
__nm_tick("strata.substrate.ui.section_shapes");
let mut t_39: Tstd_Tuple2_5e3756a3;
let mut t_43: Tstrata_types_QueryId;
let mut t_44: u8;
let mut r_49: Tstd_Map_3e2222ea;
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = t_36[__nm_ix(t_40)].clone();
t_43 = t_39.f_1.f_0.clone();
t_44 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_43);
if (t_44) != 0 {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstrata_types_QueryId;
let mut t_47: Tstrata_types_AggregateId;
let mut t_48: Tstrata_types_Json;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = t_39.f_1.f_0.clone();
t_47 = t_39.f_1.f_1;
t_48 = k_strata_substrate_ui_lookup_shape_562970b8_u(a0.clone(), t_46, t_47);
r_49 = k_std_map_insert_a965dc39_u(t_45, t_38, t_39.f_0, t_48);
} else {
r_49 = t_38;
}
t_38 = r_49;
t_40 = (t_40).wrapping_add(1u64);
}
t_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_38)) };
r_51 = k_std_map_insert_a965dc39_u(t_35, x_29, __nm_t49fb22fc436165b3(), t_50);
}
r_52 = r_51;
}
_ => {
__nm_trap();
}
}
}
x_53 = r_52;
t_54 = t_6.f_1.f_7.clone();
{ let __nm_s = t_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_76 = x_53;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
let mut v_55: Tstd_Map_55f0dfeb;
let mut t_56: Big;
let mut t_57: Big;
let mut t_58: u8;
let mut r_75: Tstd_Map_3e2222ea;
v_55 = __f0;
t_56 = k_std_map_size_5c380548(v_55.clone());
t_57 = Big::S(0i64);
t_58 = __nm_beq(t_56, t_57);
if (t_58) != 0 {
r_75 = x_53;
} else {
let mut t_59: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_60: Arc<Vec<Tstd_Tuple2_00fe6f7c>>;
let mut t_61: Tstd_Map_3e2222ea;
let mut t_62: Tstd_Map_3e2222ea;
let mut t_64: u64;
let mut t_65: u64;
let mut t_74: Tstrata_types_Json;
t_59 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_60 = k_std_map_entries_45c2102e(v_55);
t_61 = k_std_map_empty_0cbb3f3c();
t_62 = t_61;
t_64 = 0u64;
t_65 = (t_60.len() as u64);
'l_L_66: loop {
__nm_tick("strata.substrate.ui.section_shapes");
let mut t_63: Tstd_Tuple2_00fe6f7c;
let mut t_67: Tstrata_types_QueryId;
let mut t_68: u8;
let mut r_73: Tstd_Map_3e2222ea;
if ((((t_64) >= (t_65)) as u8)) != 0 {
break 'l_L_66;
} else {
}
t_63 = t_60[__nm_ix(t_64)].clone();
t_67 = t_63.f_1.f_0.clone();
t_68 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_67);
if (t_68) != 0 {
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_70: Tstrata_types_QueryId;
let mut t_71: Tstrata_types_AggregateId;
let mut t_72: Tstrata_types_Json;
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = t_63.f_1.f_0.clone();
t_71 = t_63.f_1.f_1;
t_72 = k_strata_substrate_ui_lookup_shape_562970b8_u(a0.clone(), t_70, t_71);
r_73 = k_std_map_insert_a965dc39_u(t_69, t_62, t_63.f_0, t_72);
} else {
r_73 = t_62;
}
t_62 = r_73;
t_64 = (t_64).wrapping_add(1u64);
}
t_74 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_62)) };
r_75 = k_std_map_insert_a965dc39_u(t_59, x_53, __nm_td9a955d19b38d96f(), t_74);
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
x_77 = r_76;
x_78 = k_strata_substrate_ui_fingerprinted_53114fbd(x_77);
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_std_map_empty_0cbb3f3c();
t_83 = t_6.f_1.f_4;
t_84 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_83)) };
t_85 = k_std_map_insert_a965dc39_u(t_81, t_82, __nm_tdaf93fff9c2ac2e5(), t_84);
t_86 = k_std_map_insert_a965dc39_u(t_80, t_85, __nm_teb1d117f80b63dd1(), x_78);
t_87 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_86)) };
r_88 = k_std_map_insert_a965dc39_u(t_79, t_5, t_6.f_0, t_87);
}
_ => {
__nm_trap();
}
}
}
r_89 = r_88;
return r_89;
}

pub fn k_strata_substrate_ui_text_of_b355fb82(mut a0: Tstrata_types_Json) -> Tstd_Option_ac72a09a {
let mut r_5: Tstd_Option_ac72a09a;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
_ => {
r_5 = __nm_ce976b50b3a22bcf2();
}
}
}
return r_5;
}

pub fn k_strata_substrate_ui_title_text_7650227e(mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Json) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<String> { k_strata_substrate_ui_title_text_7650227e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<String>>) };
}

pub fn k_strata_substrate_ui_title_text_7650227e_l_0(mut cp_1: Arc<String>, mut a0: Tstrata_types_Json) -> Arc<String> {
return k_strata_substrate_ui_title_text_7650227e_u(cp_1, a0);
}

pub fn k_strata_substrate_ui_title_text_7650227e_u(mut a0: Arc<String>, mut a1: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Tstd_Tuple2_c93ae201;
t_0 = Tstd_Tuple2_c93ae201 { f_0: __nm_t3776096e9733584b(), f_1: a0 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a1, t_0);
}

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u(mut a0: Tstrata_types_Json, mut a1: Tstd_Tuple2_c93ae201) -> Arc<String> {
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0");
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_48: Arc<String>;
x_0 = k_std_str_find_f01bda8b_u(a1.f_1.clone(), __nm_t6cbb580ddc7e08af());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_48 = __nm_cat(a1.f_0, &*{a1.f_1});
} else {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: u64;
let mut x_11: Arc<String>;
let mut x_12: Big;
let mut t_13: Big;
let mut t_14: u8;
let mut r_47: Arc<String>;
t_3 = Big::S(2i64);
t_4 = __nm_badd(x_0.clone(), t_3);
t_5 = __nm_bofu(((__nm_sblen(&*{a1.f_1.as_str()})) as u128));
t_6 = Big::S(2i64);
t_7 = __nm_badd(x_0.clone(), t_6);
t_8 = __nm_bsub(t_5, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a1.f_1.as_str()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.as_str()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.as_str()}, t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_11 = __nm_sslice(&*{a1.f_1.as_str()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
x_12 = k_std_str_find_f01bda8b_u(x_11, __nm_t26b4f4068c15591b());
t_13 = Big::S(0i64);
t_14 = __nm_blt(x_12.clone(), t_13);
if (t_14) != 0 {
r_47 = __nm_cat(a1.f_0, &*{a1.f_1});
} else {
let mut t_15: Big;
let mut t_16: Big;
let mut t_17: u64;
let mut t_18: Arc<String>;
let mut x_19: Arc<String>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u64;
let mut x_24: Arc<String>;
let mut t_25: Tstd_Tuple2_f5a56ca7;
let mut t_26: Tstrata_types_Json;
let mut r_32: Arc<String>;
let mut x_33: Arc<String>;
let mut t_34: Big;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: u64;
let mut x_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Tstd_Tuple2_c93ae201;
let mut tcp_a0: Tstrata_types_Json;
let mut tcp_a1: Tstd_Tuple2_c93ae201;
t_15 = Big::S(0i64);
t_16 = __nm_bofu(((__nm_sblen(&*{a1.f_1.as_str()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_15.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.as_str()}, ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.as_str()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
t_18 = __nm_sslice(&*{a1.f_1.as_str()}, ((__nm_btos(t_15)) as u64), ((__nm_btos(x_0.clone())) as u64));
x_19 = __nm_cat(a1.f_0, &*{t_18});
t_20 = Big::S(2i64);
t_21 = __nm_badd(x_0.clone(), t_20);
t_22 = __nm_bofu(((__nm_sblen(&*{a1.f_1.as_str()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(x_12.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_21.clone()), x_12.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_23 = (((__nm_btos(t_21.clone())) as u64)).wrapping_add(((__nm_btos(x_12.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.as_str()}, ((__nm_btos(t_21.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.as_str()}, t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_24 = __nm_sslice(&*{a1.f_1.as_str()}, ((__nm_btos(t_21)) as u64), ((__nm_btos(x_12.clone())) as u64));
t_25 = Tstd_Tuple2_f5a56ca7 { f_0: a0.clone(), f_1: x_24 };
t_26 = k_strata_substrate_ui_title_text_loop0_loo_4198c237(t_25);
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_28: Arc<String>;
v_28 = __f0;
r_32 = v_28;
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_32 = v_29;
}
_ => {
r_32 = __nm_t3776096e9733584b();
}
}
}
x_33 = r_32;
t_34 = Big::S(3i64);
t_35 = __nm_badd(x_0.clone(), t_34);
t_36 = __nm_badd(t_35, x_12.clone());
t_37 = __nm_bofu(((__nm_sblen(&*{a1.f_1.as_str()})) as u128));
t_38 = Big::S(3i64);
t_39 = __nm_badd(x_0, t_38);
t_40 = __nm_badd(t_39, x_12);
t_41 = __nm_bsub(t_37, t_40);
t_42 = __nm_bofu(((__nm_sblen(&*{a1.f_1.as_str()})) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_36.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_36.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_43 = (((__nm_btos(t_36.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.as_str()}, ((__nm_btos(t_36.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.as_str()}, t_43)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_44 = __nm_sslice(&*{a1.f_1}, ((__nm_btos(t_36)) as u64), ((__nm_btos(t_41)) as u64));
t_45 = __nm_cat(x_19, &*{x_33});
t_46 = Tstd_Tuple2_c93ae201 { f_0: t_45, f_1: x_44 };
tcp_a0 = a0;
tcp_a1 = t_46;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_48 = r_47;
}
return r_48;
}
}

pub fn k_strata_substrate_ui_title_text_loop0_loo_4198c237(mut a0: Tstd_Tuple2_f5a56ca7) -> Tstrata_types_Json {
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0/loop0");
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_37: Tstrata_types_Json;
x_0 = k_std_str_find_f01bda8b_u(a0.f_1.clone(), __nm_t3a586aaa070548f1());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
let mut r_12: Tstrata_types_Json;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_11: Tstrata_types_Json;
v_7 = __f0;
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, v_7, a0.f_1);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_11 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_10: Tstrata_types_Json;
v_10 = __f0;
r_11 = v_10;
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
}
_ => {
r_12 = __nm_c7d9f479e4b67435e();
}
}
}
r_37 = r_12;
} else {
let mut r_26: Tstrata_types_Json;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: u64;
let mut t_35: Arc<String>;
let mut t_36: Tstd_Tuple2_f5a56ca7;
let mut tcp_a0: Tstd_Tuple2_f5a56ca7;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_17: Tstd_Map_3e2222ea;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u64;
let mut t_22: Arc<String>;
let mut t_23: Tstd_Option_3ee93bd4;
let mut r_25: Tstrata_types_Json;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = Big::S(0i64);
t_20 = __nm_bofu(((__nm_sblen(&*{a0.f_1.as_str()})) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_19.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_21 = (((__nm_btos(t_19.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_1.as_str()}, ((__nm_btos(t_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_1.as_str()}, t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
t_22 = __nm_sslice(&*{a0.f_1.as_str()}, ((__nm_btos(t_19)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_23 = k_std_map_get_a108ffd7_u(t_18, v_17, t_22);
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_25 = __nm_c7d9f479e4b67435e();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_24: Tstrata_types_Json;
v_24 = __f0;
r_25 = v_24;
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
_ => {
r_26 = __nm_c7d9f479e4b67435e();
}
}
}
t_27 = Big::S(1i64);
t_28 = __nm_badd(x_0.clone(), t_27);
t_29 = __nm_bofu(((__nm_sblen(&*{a0.f_1.as_str()})) as u128));
t_30 = Big::S(1i64);
t_31 = __nm_badd(x_0, t_30);
t_32 = __nm_bsub(t_29, t_31);
t_33 = __nm_bofu(((__nm_sblen(&*{a0.f_1.as_str()})) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), t_28.clone())) | (__nm_blt(__nm_bsub(t_33.clone(), t_28.clone()), t_32.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_34 = (((__nm_btos(t_28.clone())) as u64)).wrapping_add(((__nm_btos(t_32.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_1.as_str()}, ((__nm_btos(t_28.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_1.as_str()}, t_34)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
t_35 = __nm_sslice(&*{a0.f_1}, ((__nm_btos(t_28)) as u64), ((__nm_btos(t_32)) as u64));
t_36 = Tstd_Tuple2_f5a56ca7 { f_0: r_26, f_1: t_35 };
tcp_a0 = t_36;
a0 = tcp_a0;
continue 'l_tail;
}
return r_37;
}
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_substrate_ui_Narrow) -> Arc<String> {
let mut r_11: Arc<String>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_11 = __nm_t72e17821cf34695f();
}
__nm_Tstrata_types_FieldType::C1 => {
r_11 = __nm_t9dc9fd89e92834aa();
}
__nm_Tstrata_types_FieldType::C2 => {
r_11 = __nm_t370f94ec1a1f27dc();
}
__nm_Tstrata_types_FieldType::C3 => {
r_11 = __nm_t516a6579558651cb();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_2: u8;
let mut r_4: Arc<String>;
v_0 = __f0;
t_2 = k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(a1, v_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<String>;
t_3 = __nm_cat(__nm_t082c2750ac56fed7(), &*{v_0.f_0});
r_4 = __nm_cat(t_3, &*{">"});
} else {
r_4 = __nm_t9e6ccf2bd40ccd73();
}
r_11 = r_4;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
let mut v_5: Tstrata_types_FieldType;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
v_5 = __f0;
t_6 = k_strata_substrate_ui_type_name_b2d3f04f_u(v_5, a1);
t_7 = __nm_cat(__nm_t43cdb33d3c416173(), &*{t_6});
r_11 = __nm_cat(t_7, &*{">"});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
r_11 = __nm_t001af81b3a657f43();
}
__nm_Tstrata_types_FieldType::C7 => {
r_11 = __nm_tcc2515fc048ddba2();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_substrate_ui_with_shape_67235d9d_u(mut a0: Tstrata_types_Json, mut a1: Tstrata_types_Json) -> Tstrata_types_Json {
let mut r_7: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_7 = __nm_c7d9f479e4b67435e();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
v_1 = __f0;
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(v_1)) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0;
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(v_3)) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Tstd_Map_3e2222ea;
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_std_map_insert_a965dc39_u(t_5, v_4, __nm_teb1d117f80b63dd1(), a1);
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

struct __nm_Ks {
__nm_c0d5c8910c10c79fb: std::cell::RefCell<Option<Tstd_Option_0c3d9270>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c340b0e3c0ca04a22: std::cell::RefCell<Option<Tstd_Option_e7b653d4>>,
__nm_c53916020d075f7ef: std::cell::RefCell<Option<Tstd_Option_6aa346c5>>,
__nm_c6a9e8e51cbb18f01: std::cell::RefCell<Option<Tstd_Option_e247e6e2>>,
__nm_c6c29b5aae6de8959: std::cell::RefCell<Option<Tstd_Option_c8e7db2b>>,
__nm_c748d5846b8237367: std::cell::RefCell<Option<Tstd_Option_af2ab5ca>>,
__nm_c7d08040f59e2978b: std::cell::RefCell<Option<Tstd_Option_e67dac91>>,
__nm_c7d9f479e4b67435e: std::cell::RefCell<Option<Tstrata_types_Json>>,
__nm_c99d0c1fe876cd729: std::cell::RefCell<Option<Tstd_Option_fc93d43d>>,
__nm_ca703a342d7d11f44: std::cell::RefCell<Option<Tstd_Option_91649729>>,
__nm_cca4a86d84e9265b4: std::cell::RefCell<Option<Tstd_Option_502d9016>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cfb7bb8431c2b1e61: std::cell::RefCell<Option<Tstd_Option_e3f30334>>,
__nm_cffb5dd7679e12e82: std::cell::RefCell<Option<Tstd_Option_48120f70>>,
__nm_t001af81b3a657f43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t082c2750ac56fed7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08f0939b59186bba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t17f257ef7a888b42: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1f80f27a94a67389: std::cell::RefCell<Option<Arc<String>>>,
__nm_t21a2543b386fef6a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t26b4f4068c15591b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b56ebfb59891868: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37c21d16e3619723: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a586aaa070548f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3eb2cd34362f29f5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t43cdb33d3c416173: std::cell::RefCell<Option<Arc<String>>>,
__nm_t49fb22fc436165b3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4d54f4973a3bbac5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4eb20921f33ca459: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fedd35a5b9918c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51426dc2863367d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t516a6579558651cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t550e117041cdb5e3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5b6c0817a60a0810: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6632155433afdc90: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6637f98eefd5393d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68dc801a7b886e33: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6cbb580ddc7e08af: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72e17821cf34695f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7387539cbbc4e4bb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7de66865b572c372: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87ccc4a815fc00ce: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95151d61bd33b1e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9515948451f1ed54: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96f2c46d1f2c20ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9e6ccf2bd40ccd73: std::cell::RefCell<Option<Arc<String>>>,
__nm_taa009a244ca756a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_tad999cb3595f2e29: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tba85a7e78f79845b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbccf9675ddb4e96c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc2515fc048ddba2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc65a358ebe2d6d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9a955d19b38d96f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaf93fff9c2ac2e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tea0bef17aebc7063: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb1d117f80b63dd1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf06c2ecf16ad0c70: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf08a4150a5920381: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb57c70901b14bad: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfd54bc21bfb4e0e1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfde4253a55b7c4de: std::cell::RefCell<Option<Arc<String>>>,
k_strata_substrate_ui_build_35c397a2_u_kd657187e: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Json>>>>,
k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666: std::cell::RefCell<Option<Tstd_Option_e3f30334>>,
k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_12d38a66>>>>,
k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e: std::cell::RefCell<Option<Tstrata_types_Json>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0d5c8910c10c79fb: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c340b0e3c0ca04a22: std::cell::RefCell::new(None), __nm_c53916020d075f7ef: std::cell::RefCell::new(None), __nm_c6a9e8e51cbb18f01: std::cell::RefCell::new(None), __nm_c6c29b5aae6de8959: std::cell::RefCell::new(None), __nm_c748d5846b8237367: std::cell::RefCell::new(None), __nm_c7d08040f59e2978b: std::cell::RefCell::new(None), __nm_c7d9f479e4b67435e: std::cell::RefCell::new(None), __nm_c99d0c1fe876cd729: std::cell::RefCell::new(None), __nm_ca703a342d7d11f44: std::cell::RefCell::new(None), __nm_cca4a86d84e9265b4: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cfb7bb8431c2b1e61: std::cell::RefCell::new(None), __nm_cffb5dd7679e12e82: std::cell::RefCell::new(None), __nm_t001af81b3a657f43: std::cell::RefCell::new(None), __nm_t082c2750ac56fed7: std::cell::RefCell::new(None), __nm_t08f0939b59186bba: std::cell::RefCell::new(None), __nm_t17f257ef7a888b42: std::cell::RefCell::new(None), __nm_t1f80f27a94a67389: std::cell::RefCell::new(None), __nm_t21a2543b386fef6a: std::cell::RefCell::new(None), __nm_t26b4f4068c15591b: std::cell::RefCell::new(None), __nm_t2b56ebfb59891868: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37c21d16e3619723: std::cell::RefCell::new(None), __nm_t3a586aaa070548f1: std::cell::RefCell::new(None), __nm_t3eb2cd34362f29f5: std::cell::RefCell::new(None), __nm_t43cdb33d3c416173: std::cell::RefCell::new(None), __nm_t49fb22fc436165b3: std::cell::RefCell::new(None), __nm_t4d54f4973a3bbac5: std::cell::RefCell::new(None), __nm_t4eb20921f33ca459: std::cell::RefCell::new(None), __nm_t4fedd35a5b9918c4: std::cell::RefCell::new(None), __nm_t51426dc2863367d8: std::cell::RefCell::new(None), __nm_t516a6579558651cb: std::cell::RefCell::new(None), __nm_t550e117041cdb5e3: std::cell::RefCell::new(None), __nm_t5b6c0817a60a0810: std::cell::RefCell::new(None), __nm_t6632155433afdc90: std::cell::RefCell::new(None), __nm_t6637f98eefd5393d: std::cell::RefCell::new(None), __nm_t68dc801a7b886e33: std::cell::RefCell::new(None), __nm_t6cbb580ddc7e08af: std::cell::RefCell::new(None), __nm_t72e17821cf34695f: std::cell::RefCell::new(None), __nm_t7387539cbbc4e4bb: std::cell::RefCell::new(None), __nm_t7de66865b572c372: std::cell::RefCell::new(None), __nm_t87ccc4a815fc00ce: std::cell::RefCell::new(None), __nm_t95151d61bd33b1e6: std::cell::RefCell::new(None), __nm_t9515948451f1ed54: std::cell::RefCell::new(None), __nm_t96f2c46d1f2c20ba: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_t9e6ccf2bd40ccd73: std::cell::RefCell::new(None), __nm_taa009a244ca756a6: std::cell::RefCell::new(None), __nm_tad999cb3595f2e29: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tba85a7e78f79845b: std::cell::RefCell::new(None), __nm_tbccf9675ddb4e96c: std::cell::RefCell::new(None), __nm_tcc2515fc048ddba2: std::cell::RefCell::new(None), __nm_tcc65a358ebe2d6d4: std::cell::RefCell::new(None), __nm_td9a955d19b38d96f: std::cell::RefCell::new(None), __nm_tdaf93fff9c2ac2e5: std::cell::RefCell::new(None), __nm_tea0bef17aebc7063: std::cell::RefCell::new(None), __nm_teb1d117f80b63dd1: std::cell::RefCell::new(None), __nm_tf06c2ecf16ad0c70: std::cell::RefCell::new(None), __nm_tf08a4150a5920381: std::cell::RefCell::new(None), __nm_tfb57c70901b14bad: std::cell::RefCell::new(None), __nm_tfd54bc21bfb4e0e1: std::cell::RefCell::new(None), __nm_tfde4253a55b7c4de: std::cell::RefCell::new(None), k_strata_substrate_ui_build_35c397a2_u_kd657187e: std::cell::RefCell::new(None), k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd: std::cell::RefCell::new(None), k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0d5c8910c10c79fb() -> Tstd_Option_0c3d9270 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0d5c8910c10c79fb, || Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c340b0e3c0ca04a22() -> Tstd_Option_e7b653d4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c340b0e3c0ca04a22, || Tstd_Option_e7b653d4 { v: Arc::new(__nm_Tstd_Option_e7b653d4::C0) })) }
#[inline]
fn __nm_c53916020d075f7ef() -> Tstd_Option_6aa346c5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c53916020d075f7ef, || Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C0) })) }
#[inline]
fn __nm_c6a9e8e51cbb18f01() -> Tstd_Option_e247e6e2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a9e8e51cbb18f01, || Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) })) }
#[inline]
fn __nm_c6c29b5aae6de8959() -> Tstd_Option_c8e7db2b { __NM_KS.with(|k| __nm_kget(&k.__nm_c6c29b5aae6de8959, || Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) })) }
#[inline]
fn __nm_c748d5846b8237367() -> Tstd_Option_af2ab5ca { __NM_KS.with(|k| __nm_kget(&k.__nm_c748d5846b8237367, || Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) })) }
#[inline]
fn __nm_c7d08040f59e2978b() -> Tstd_Option_e67dac91 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d08040f59e2978b, || Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) })) }
#[inline]
fn __nm_c7d9f479e4b67435e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d9f479e4b67435e, || Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) })) }
#[inline]
fn __nm_c99d0c1fe876cd729() -> Tstd_Option_fc93d43d { __NM_KS.with(|k| __nm_kget(&k.__nm_c99d0c1fe876cd729, || Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) })) }
#[inline]
fn __nm_ca703a342d7d11f44() -> Tstd_Option_91649729 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca703a342d7d11f44, || Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) })) }
#[inline]
fn __nm_cca4a86d84e9265b4() -> Tstd_Option_502d9016 { __NM_KS.with(|k| __nm_kget(&k.__nm_cca4a86d84e9265b4, || Tstd_Option_502d9016 { v: Arc::new(__nm_Tstd_Option_502d9016::C0) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cfb7bb8431c2b1e61() -> Tstd_Option_e3f30334 { __NM_KS.with(|k| __nm_kget(&k.__nm_cfb7bb8431c2b1e61, || Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C0) })) }
#[inline]
fn __nm_cffb5dd7679e12e82() -> Tstd_Option_48120f70 { __NM_KS.with(|k| __nm_kget(&k.__nm_cffb5dd7679e12e82, || Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) })) }
#[inline]
fn __nm_t001af81b3a657f43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t001af81b3a657f43, || Arc::new(String::from("file")))) }
#[inline]
fn __nm_t082c2750ac56fed7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t082c2750ac56fed7, || Arc::new(String::from("ref<")))) }
#[inline]
fn __nm_t08f0939b59186bba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08f0939b59186bba, || Arc::new(String::from("kind")))) }
#[inline]
fn __nm_t17f257ef7a888b42() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t17f257ef7a888b42, || Arc::new(String::from("query")))) }
#[inline]
fn __nm_t1f80f27a94a67389() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1f80f27a94a67389, || Arc::new(String::from("screen")))) }
#[inline]
fn __nm_t21a2543b386fef6a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t21a2543b386fef6a, || Arc::new(String::from("auth")))) }
#[inline]
fn __nm_t26b4f4068c15591b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26b4f4068c15591b, || Arc::new(String::from("}")))) }
#[inline]
fn __nm_t2b56ebfb59891868() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b56ebfb59891868, || Arc::new(String::from("inputs")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37c21d16e3619723() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37c21d16e3619723, || Arc::new(String::from("\"Var\"")))) }
#[inline]
fn __nm_t3a586aaa070548f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a586aaa070548f1, || Arc::new(String::from(".")))) }
#[inline]
fn __nm_t3eb2cd34362f29f5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3eb2cd34362f29f5, || Arc::new(String::from("depth")))) }
#[inline]
fn __nm_t43cdb33d3c416173() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t43cdb33d3c416173, || Arc::new(String::from("list<")))) }
#[inline]
fn __nm_t49fb22fc436165b3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t49fb22fc436165b3, || Arc::new(String::from("marks")))) }
#[inline]
fn __nm_t4d54f4973a3bbac5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4d54f4973a3bbac5, || Arc::new(String::from("displayType")))) }
#[inline]
fn __nm_t4eb20921f33ca459() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4eb20921f33ca459, || Arc::new(String::from("actions")))) }
#[inline]
fn __nm_t4fedd35a5b9918c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fedd35a5b9918c4, || Arc::new(String::from("object")))) }
#[inline]
fn __nm_t51426dc2863367d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51426dc2863367d8, || Arc::new(String::from(":")))) }
#[inline]
fn __nm_t516a6579558651cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t516a6579558651cb, || Arc::new(String::from("time")))) }
#[inline]
fn __nm_t550e117041cdb5e3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t550e117041cdb5e3, || Arc::new(String::from("layout")))) }
#[inline]
fn __nm_t5b6c0817a60a0810() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5b6c0817a60a0810, || Arc::new(String::from("\"Now\"")))) }
#[inline]
fn __nm_t6632155433afdc90() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6632155433afdc90, || Arc::new(String::from("\"Through\"")))) }
#[inline]
fn __nm_t6637f98eefd5393d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6637f98eefd5393d, || Arc::new(String::from("aggregate")))) }
#[inline]
fn __nm_t68dc801a7b886e33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68dc801a7b886e33, || Arc::new(String::from("props")))) }
#[inline]
fn __nm_t6cbb580ddc7e08af() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6cbb580ddc7e08af, || Arc::new(String::from("${")))) }
#[inline]
fn __nm_t72e17821cf34695f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72e17821cf34695f, || Arc::new(String::from("str")))) }
#[inline]
fn __nm_t7387539cbbc4e4bb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7387539cbbc4e4bb, || Arc::new(String::from("forms")))) }
#[inline]
fn __nm_t7de66865b572c372() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7de66865b572c372, || Arc::new(String::from("key")))) }
#[inline]
fn __nm_t87ccc4a815fc00ce() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87ccc4a815fc00ce, || Arc::new(String::from("hash")))) }
#[inline]
fn __nm_t95151d61bd33b1e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95151d61bd33b1e6, || Arc::new(String::from("view")))) }
#[inline]
fn __nm_t9515948451f1ed54() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9515948451f1ed54, || Arc::new(String::from("errors")))) }
#[inline]
fn __nm_t96f2c46d1f2c20ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96f2c46d1f2c20ba, || Arc::new(String::from("operation")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_t9e6ccf2bd40ccd73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9e6ccf2bd40ccd73, || Arc::new(String::from("ref")))) }
#[inline]
fn __nm_taa009a244ca756a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taa009a244ca756a6, || Arc::new(String::from("sections")))) }
#[inline]
fn __nm_tad999cb3595f2e29() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tad999cb3595f2e29, || Arc::new(String::from("route")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tba85a7e78f79845b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tba85a7e78f79845b, || Arc::new(String::from("messages")))) }
#[inline]
fn __nm_tbccf9675ddb4e96c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbccf9675ddb4e96c, || Arc::new(String::from("required")))) }
#[inline]
fn __nm_tcc2515fc048ddba2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc2515fc048ddba2, || Arc::new(String::from("language")))) }
#[inline]
fn __nm_tcc65a358ebe2d6d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc65a358ebe2d6d4, || Arc::new(String::from("title")))) }
#[inline]
fn __nm_td9a955d19b38d96f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9a955d19b38d96f, || Arc::new(String::from("joins")))) }
#[inline]
fn __nm_tdaf93fff9c2ac2e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaf93fff9c2ac2e5, || Arc::new(String::from("single")))) }
#[inline]
fn __nm_tea0bef17aebc7063() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tea0bef17aebc7063, || Arc::new(String::from("\"Param\"")))) }
#[inline]
fn __nm_teb1d117f80b63dd1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb1d117f80b63dd1, || Arc::new(String::from("shape")))) }
#[inline]
fn __nm_tf06c2ecf16ad0c70() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf06c2ecf16ad0c70, || Arc::new(String::from("live")))) }
#[inline]
fn __nm_tf08a4150a5920381() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf08a4150a5920381, || Arc::new(String::from("second")))) }
#[inline]
fn __nm_tfb57c70901b14bad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb57c70901b14bad, || Arc::new(String::from("fields")))) }
#[inline]
fn __nm_tfd54bc21bfb4e0e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfd54bc21bfb4e0e1, || Arc::new(String::from("type")))) }
#[inline]
fn __nm_tfde4253a55b7c4de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde4253a55b7c4de, || Arc::new(String::from("id")))) }

