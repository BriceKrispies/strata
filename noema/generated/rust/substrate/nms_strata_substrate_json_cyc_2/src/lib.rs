#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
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
use nms_strata_kernel_json_de_types_4::*;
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
use nms_strata_kernel_segments::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_kernel_ui::*;
use nms_strata_substrate_bundle::*;
use nms_strata_substrate_json_cyc_1::*;
use nms_strata_substrate_product::*;
use nms_strata_substrate_project::*;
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
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstrata_types_Json;
let mut x_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstrata_types_Json;
let mut x_12: Tstd_Map_3e2222ea;
let mut r_17: Tstd_Map_3e2222ea;
let mut x_18: Tstd_Map_3e2222ea;
let mut r_23: Tstd_Map_3e2222ea;
let mut x_24: Tstd_Map_3e2222ea;
let mut r_29: Tstd_Map_3e2222ea;
let mut x_30: Tstd_Map_3e2222ea;
let mut r_35: Tstd_Map_3e2222ea;
let mut x_36: Tstd_Map_3e2222ea;
let mut r_41: Tstd_Map_3e2222ea;
let mut x_42: Tstd_Map_3e2222ea;
let mut r_48: Tstd_Map_3e2222ea;
let mut x_49: Tstd_Map_3e2222ea;
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2c2c7aaf();
t_3 = k_strata_kernel_json_str_a5e0b490(a0.f_0);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, t_2, t_3);
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke13abd04();
t_7 = k_strata_kernel_json_str_a5e0b490(a0.f_1);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, t_6, t_7);
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k40ad3c71();
t_11 = k_strata_kernel_json_str_a5e0b490(a0.f_2);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, t_10, t_11);
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_13: Arc<String>;
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
v_13 = __f0;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2041bfa1();
t_16 = k_strata_kernel_json_str_a5e0b490(v_13);
r_17 = k_std_map_insert_a965dc39_u(t_14, x_12, t_15, t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_19: Arc<String>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Json;
v_19 = __f0;
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke8fc7424();
t_22 = k_strata_kernel_json_str_a5e0b490(v_19);
r_23 = k_std_map_insert_a965dc39_u(t_20, x_18, t_21, t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
{ let __nm_s = a0.f_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_29 = x_24;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_25: Arc<String>;
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_types_Json;
v_25 = __f0;
t_26 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_27 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k381bf349();
t_28 = k_strata_kernel_json_str_a5e0b490(v_25);
r_29 = k_std_map_insert_a965dc39_u(t_26, x_24, t_27, t_28);
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<String>;
let mut t_34: Tstrata_types_Json;
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k382e9879();
t_34 = k_strata_kernel_json_str_a5e0b490(v_31);
r_35 = k_std_map_insert_a965dc39_u(t_32, x_30, t_33, t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
{ let __nm_s = a0.f_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = x_36;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_37: Arc<String>;
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_39: Arc<String>;
let mut t_40: Tstrata_types_Json;
v_37 = __f0;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k6a0a465a();
t_40 = k_strata_kernel_json_str_a5e0b490(v_37);
r_41 = k_std_map_insert_a965dc39_u(t_38, x_36, t_39, t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
{ let __nm_s = a0.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fc93d43d::C0 => {
r_48 = x_42;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
let mut v_43: Arc<Vec<Arc<String>>>;
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_45: Arc<String>;
let mut t_46: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_47: Tstrata_types_Json;
v_43 = __f0;
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_keaea3897();
t_46 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_47 = k_strata_kernel_json_array_fdd6fec1_u(t_46, v_43);
r_48 = k_std_map_insert_a965dc39_u(t_44, x_42, t_45, t_47);
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_49)) };
}

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2041bfa1__nm_init() -> Arc<String> {
return Arc::new(String::from("route"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2041bfa1() -> Arc<String> { __nm_konst(206432517626480221u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2041bfa1", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2041bfa1__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2c2c7aaf__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2c2c7aaf() -> Arc<String> { __nm_konst(16008695916158607369u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2c2c7aaf", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k2c2c7aaf__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k381bf349__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k381bf349() -> Arc<String> { __nm_konst(7055681745192122907u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k381bf349", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k381bf349__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k382e9879__nm_init() -> Arc<String> {
return Arc::new(String::from("layout"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k382e9879() -> Arc<String> { __nm_konst(1074036030457513117u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k382e9879", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k382e9879__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k40ad3c71__nm_init() -> Arc<String> {
return Arc::new(String::from("hash"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k40ad3c71() -> Arc<String> { __nm_konst(6700854422608534118u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k40ad3c71", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k40ad3c71__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k6a0a465a__nm_init() -> Arc<String> {
return Arc::new(String::from("auth"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k6a0a465a() -> Arc<String> { __nm_konst(17981974604867446168u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k6a0a465a", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_k6a0a465a__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke13abd04__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke13abd04() -> Arc<String> { __nm_konst(14641022709681093576u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke13abd04", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke13abd04__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke8fc7424__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke8fc7424() -> Arc<String> { __nm_konst(6199213229959306367u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke8fc7424", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_ke8fc7424__nm_init) }

fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_keaea3897__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_keaea3897() -> Arc<String> { __nm_konst(7497881287214827153u64, "k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_keaea3897", k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a_keaea3897__nm_init) }

pub fn k_strata_substrate_product_SegmentChanges__1df6d540(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<Vec<Tstrata_types_SegmentId>> { k_strata_substrate_product_SegmentChanges__1df6d540_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>>) };
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>;
let mut t_5: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_6: u64;
let mut t_7: u64;
t_4 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_substrate_product_SegmentChanges__1df6d540_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
t_5 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_6 = 0u64;
t_7 = (cp_1.f_1.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.product.SegmentChanges.removals");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
{ let __v = (&*(t_4.clone()))(cp_1.f_1[__nm_ix(t_6)].clone()); __nm_push("strata.substrate.product.SegmentChanges.removals", &mut t_5, __v); }
t_6 = (t_6).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_l_2(mut cp_3: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_3, a0);
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Result_71c52d90 { k_strata_substrate_product_SegmentChanges__e45e6091_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90>) };
}

fn k_strata_substrate_product_SegmentChanges__e45e6091_k66e90932__nm_init() -> Arc<String> {
return Arc::new(String::from("\": "));
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_k66e90932() -> Arc<String> { __nm_konst(10995354137147500572u64, "k_strata_substrate_product_SegmentChanges__e45e6091_k66e90932", k_strata_substrate_product_SegmentChanges__e45e6091_k66e90932__nm_init) }

fn k_strata_substrate_product_SegmentChanges__e45e6091_k7ea5b23d__nm_init() -> Arc<String> {
return Arc::new(String::from("the segment \""));
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_k7ea5b23d() -> Arc<String> { __nm_konst(16343630393100825487u64, "k_strata_substrate_product_SegmentChanges__e45e6091_k7ea5b23d", k_strata_substrate_product_SegmentChanges__e45e6091_k7ea5b23d__nm_init) }

fn k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe__nm_init() -> Tstrata_types_Result_71c52d90 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Definition>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
return Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_0)) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe() -> Tstrata_types_Result_71c52d90 { __nm_konst(6308720093709772056u64, "k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe", k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe__nm_init) }

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
let mut t_2: Tstrata_types_Result_71c52d90;
let mut t_3: Tstrata_types_Result_71c52d90;
let mut t_5: u64;
let mut t_6: u64;
t_2 = k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe();
t_3 = t_2;
t_5 = 0u64;
t_6 = (cp_1.f_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.product.SegmentChanges.definitions");
let mut t_4: Tstd_Tuple2_f973412c;
let mut r_27: Tstrata_types_Result_71c52d90;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = cp_1.f_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_71c52d90::C0(__f0) => {
let mut v_8: Arc<Vec<Tstrata_kernel_segments_Definition>>;
let mut t_9: Tstd_Option_eb5e3c8e;
let mut r_11: u8;
let mut x_12: u8;
let mut t_13: Tstd_Option_e67dac91;
let mut t_14: Tstrata_types_Result_c4b92de2;
let mut r_25: Tstrata_types_Result_71c52d90;
v_8 = __f0.clone();
t_9 = t_4.f_1.f_5.clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_10: u8;
v_10 = __f0;
r_11 = v_10;
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = t_4.f_1.f_4.clone();
t_14 = k_strata_kernel_segments_from_decl_aa20516d_u(a0.clone(), t_4.f_0.clone(), t_4.f_1, t_13, x_12);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4b92de2::C0(__f0) => {
let mut v_15: Tstrata_kernel_segments_Definition;
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Definition>>;
v_15 = __f0;
t_16 = { let mut __t = v_8; let __v = v_15; __nm_push("strata.substrate.product.SegmentChanges.definitions", &mut __t, __v); __t };
r_25 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_16)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_substrate_product_BundleError;
v_17 = __f0;
t_18 = k_strata_substrate_product_SegmentChanges__e45e6091_k7ea5b23d();
t_19 = t_4.f_0.f_0;
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_substrate_product_SegmentChanges__e45e6091_k66e90932();
t_22 = __nm_cat(t_20, &*{t_21});
t_23 = __nm_cat(t_22, &*{v_17});
t_24 = k_strata_substrate_product_BundleError_inv_c219b889(t_23);
r_25 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C1(t_24)) };
}
_ => {
__nm_trap();
}
}
}
r_27 = r_25;
}
__nm_Tstrata_types_Result_71c52d90::C1(__f0) => {
r_27 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_27;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0(mut a0: Tstrata_substrate_ui_Manifest) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_db508fe3 { k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3>) };
}

fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54__nm_init() -> Tstd_Option_db508fe3 {
return Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54() -> Tstd_Option_db508fe3 { __nm_konst(17476516752304512354u64, "k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54", k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54__nm_init) }

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(mut cp_1: Tstrata_substrate_ui_Manifest, mut a0: Arc<String>) -> Tstd_Option_db508fe3 {
let mut t_2: Tstd_Option_db508fe3;
let mut t_3: Tstd_Option_db508fe3;
let mut t_5: u64;
let mut t_6: u64;
t_2 = k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54();
t_3 = t_2;
t_5 = 0u64;
t_6 = (cp_1.f_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.ui.Manifest.screen_of_view");
let mut t_4: Tstrata_substrate_ui_ManifestEntry;
let mut r_15: Tstd_Option_db508fe3;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = cp_1.f_2[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db508fe3::C0 => {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_11: u8;
let mut t_12: u8;
let mut r_13: Tstd_Option_db508fe3;
t_8 = k_strata_substrate_ui_SCREEN_PART_c8bc6f79(0u8);
t_9 = __nm_seq(&*{t_4.f_0.clone()}, &*{t_8});
{ let __nm_s = t_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_10: Arc<String>;
v_10 = __f0.clone();
r_11 = __nm_seq(&*{v_10}, &*{a0.clone()});
}
_ => {
__nm_trap();
}
}
}
t_12 = ((t_9) & (r_11));
if (t_12) != 0 {
r_13 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C1(t_4)) };
} else {
r_13 = k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54();
}
r_15 = r_13;
}
__nm_Tstd_Option_db508fe3::C1(__f0) => {
r_15 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_15;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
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
r_40 = k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d();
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
r_38 = k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d();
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

fn k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d__nm_init() -> Tstd_Option_6aa346c5 {
return Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C0) };
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d() -> Tstd_Option_6aa346c5 { __nm_konst(10659215344512076156u64, "k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d", k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d__nm_init) }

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

fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u_k76f6d364__nm_init() -> Tstd_Option_e7b653d4 {
return Tstd_Option_e7b653d4 { v: Arc::new(__nm_Tstd_Option_e7b653d4::C0) };
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u_k76f6d364() -> Tstd_Option_e7b653d4 { __nm_konst(1661800809763148849u64, "k_strata_substrate_ui_Viewer_kept_30c56ee2_u_k76f6d364", k_strata_substrate_ui_Viewer_kept_30c56ee2_u_k76f6d364__nm_init) }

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
r_54 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u_k76f6d364();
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
t_77 = __nm_seq(&*{v_76.f_0}, &*{t_45.f_0.clone()});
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
t_83 = __nm_seq(&*{v_82.f_0}, &*{t_45.f_0.clone()});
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
let mut t_2: Tstrata_types_TenantSchema;
let mut t_3: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_4: Tstd_Option_deb6976a;
let mut r_6: u8;
t_2 = cp_1.f_0.f_5.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_44a7418e_u(t_3, t_2.f_8, a0);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_5: Tstrata_types_QueryDef;
v_5 = __f0;
r_6 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(cp_1, v_5.f_1);
}
_ => {
__nm_trap();
}
}
}
return r_6;
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7() -> Tstrata_types_Action { __nm_konst(14257262527443814149u64, "k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7", k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7__nm_init) }

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut x_7: Arc<dyn Fn(Tstrata_types_Principal) -> u8>;
let mut t_8: u8;
let mut r_12: u8;
x_7 = { let __c0 = cp_1.f_0; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
t_8 = (&*(x_7.clone()))(cp_1.f_1);
if (t_8) != 0 {
let mut r_11: u8;
{ let __nm_s = cp_1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_9: Tstrata_types_PrincipalId;
let mut t_10: Tstrata_types_Principal;
v_9 = __f0;
t_10 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_9)) };
r_11 = (&*(x_7))(t_10);
}
_ => {
__nm_trap();
}
}
}
r_12 = r_11;
} else {
r_12 = 0u8;
}
return r_12;
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_5: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Principal) -> u8 {
let mut t_4: Tstrata_types_Action;
let mut t_6: Tstrata_types_Resource;
t_4 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7();
t_6 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_5)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_3, a0, t_4, t_6);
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
let mut t_90: Big;
let mut t_91: Big;
let mut t_92: u8;
let mut r_132: Tstrata_substrate_ui_Definition;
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
let mut r_89: Tstd_Tuple2_2187883f;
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
r_89 = k_strata_substrate_ui_build_35c397a2_u_o0(a1.clone(), t_23, a0.clone(), v_27, t_22);
}
_ => {
r_89 = t_22;
}
}
}
t_22 = r_89;
t_24 = (t_24).wrapping_add(1u64);
}
t_90 = k_std_map_size_a9803e75(x_19.clone());
t_91 = Big::S(0i64);
t_92 = __nm_beq(t_90, t_91);
if (t_92) != 0 {
let mut x_93: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut x_94: Tstd_Map_3e2222ea;
let mut t_95: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>;
let mut t_96: Tstrata_types_Json;
let mut t_97: Arc<String>;
let mut t_98: u64;
let mut t_99: Tstrata_substrate_ui_Manifest;
x_93 = t_22.f_0;
x_94 = t_22.f_1;
t_95 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_96 = k_strata_kernel_json_array_1e416ad6_u(t_95, x_93.clone());
t_97 = k_strata_kernel_canon_hash_of_d98d0076(t_96);
t_98 = a0.f_0.f_0;
t_99 = Tstrata_substrate_ui_Manifest { f_0: t_97, f_1: t_98, f_2: x_93 };
r_132 = Tstrata_substrate_ui_Definition { f_0: t_99, f_1: x_94 };
} else {
r_132 = k_strata_substrate_ui_build_35c397a2_u_o1(x_19, t_22, a0);
}
return r_132;
}

fn k_strata_substrate_ui_build_35c397a2_u_k66a11dec__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k66a11dec() -> Tstd_Option_ac72a09a { __nm_konst(5553614882490454537u64, "k_strata_substrate_ui_build_35c397a2_u_k66a11dec", k_strata_substrate_ui_build_35c397a2_u_k66a11dec__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k8e5b5078__nm_init() -> Arc<String> {
return Arc::new(String::from("errors"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k8e5b5078() -> Arc<String> { __nm_konst(17307720863545673413u64, "k_strata_substrate_ui_build_35c397a2_u_k8e5b5078", k_strata_substrate_ui_build_35c397a2_u_k8e5b5078__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("errors")))) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kd657187e() -> Tstrata_types_Json { __nm_konst(2355969430619780831u64, "k_strata_substrate_ui_build_35c397a2_u_kd657187e", k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2__nm_init() -> Arc<String> {
return Arc::new(String::from("messages"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2() -> Arc<String> { __nm_konst(13586189790378590779u64, "k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2", k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10__nm_init() -> Tstd_Option_fc93d43d {
return Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10() -> Tstd_Option_fc93d43d { __nm_konst(5566722830543568078u64, "k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10", k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10__nm_init) }

pub fn k_strata_substrate_ui_build_35c397a2_u_o0(mut a1: Tstrata_substrate_ui_Narrow, mut t_23: Tstd_Tuple2_8c469107, mut a0: Tstrata_types_TenantSchema, mut v_27: Tstrata_types_UiScreen, mut t_22: Tstd_Tuple2_2187883f) -> Tstd_Tuple2_2187883f {
let mut t_29: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_30: u8;
let mut r_83: Tstd_Tuple2_2187883f;
let mut r_89: Tstd_Tuple2_2187883f;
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
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Json;
let mut t_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<String>;
let mut t_50: Tstrata_types_Json;
let mut t_51: Tstd_Map_3e2222ea;
let mut t_52: Arc<String>;
let mut t_53: Tstrata_types_Json;
let mut t_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<String>;
let mut t_56: Tstrata_types_Json;
let mut t_57: Tstd_Map_3e2222ea;
let mut t_58: Arc<String>;
let mut t_59: Tstrata_types_Json;
let mut t_60: Tstd_Map_3e2222ea;
let mut t_61: Arc<String>;
let mut t_62: Tstrata_types_Json;
let mut t_63: Tstd_Map_3e2222ea;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_types_Json;
let mut t_66: Tstd_Map_3e2222ea;
let mut x_67: Tstrata_types_Json;
let mut x_68: Arc<String>;
let mut x_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Tstd_Option_ac72a09a;
let mut t_72: Tstd_Option_ac72a09a;
let mut t_73: Tstd_Option_ac72a09a;
let mut t_74: Tstrata_types_Json;
let mut t_75: Tstd_Option_ac72a09a;
let mut t_76: Tstrata_types_Json;
let mut t_77: Tstd_Option_ac72a09a;
let mut t_78: Tstd_Option_fc93d43d;
let mut x_79: Tstrata_substrate_ui_ManifestEntry;
let mut t_80: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_82: Tstd_Map_3e2222ea;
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
t_46 = k_strata_substrate_ui_build_35c397a2_u_ke584baac();
t_47 = k_strata_substrate_ui_build_35c397a2_u_k93f5dec3();
t_48 = k_std_map_insert_a965dc39_u(t_44, t_45, t_46, t_47);
t_49 = k_strata_substrate_ui_build_35c397a2_u_ke64df44a();
t_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_23.f_0.clone())) };
t_51 = k_std_map_insert_a965dc39_u(t_43, t_48, t_49, t_50);
t_52 = k_strata_substrate_ui_build_35c397a2_u_k8f6d12da();
t_53 = k_strata_kernel_json_types_UiScreen_94ceb609(v_27.clone());
t_54 = k_std_map_insert_a965dc39_u(t_42, t_51, t_52, t_53);
t_55 = k_strata_substrate_ui_build_35c397a2_u_k1455df4f();
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_31)) };
t_57 = k_std_map_insert_a965dc39_u(t_41, t_54, t_55, t_56);
t_58 = k_strata_substrate_ui_build_35c397a2_u_kfb1de580();
t_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_33)) };
t_60 = k_std_map_insert_a965dc39_u(t_40, t_57, t_58, t_59);
t_61 = k_strata_substrate_ui_build_35c397a2_u_k215e9e78();
t_62 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_35)) };
t_63 = k_std_map_insert_a965dc39_u(t_39, t_60, t_61, t_62);
t_64 = k_strata_substrate_ui_build_35c397a2_u_kce58da7c();
t_65 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_37)) };
t_66 = k_std_map_insert_a965dc39_u(t_38, t_63, t_64, t_65);
x_67 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_66)) };
x_68 = k_strata_kernel_canon_hash_of_d98d0076(x_67.clone());
x_69 = v_27.f_1.f_0;
t_70 = k_strata_substrate_ui_build_35c397a2_u_k8f6d12da();
t_71 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_27.f_0)) };
t_72 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_69)) };
t_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_27.f_2)) };
t_74 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(v_27.f_3);
t_75 = k_strata_substrate_ui_text_of_b355fb82(t_74);
t_76 = k_strata_kernel_json_types_UiAuth_d0fd9064(v_27.f_4);
t_77 = k_strata_substrate_ui_text_of_b355fb82(t_76);
t_78 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(v_27.f_5)) };
x_79 = Tstrata_substrate_ui_ManifestEntry { f_0: t_70, f_1: t_23.f_0, f_2: x_68.clone(), f_3: t_71, f_4: t_72, f_5: t_73, f_6: t_75, f_7: t_77, f_8: t_78 };
t_80 = { let mut __t = t_22.f_0; let __v = x_79; __nm_push("strata.substrate.ui.build", &mut __t, __v); __t };
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_std_map_insert_a965dc39_u(t_81, t_22.f_1, x_68, x_67);
r_83 = Tstd_Tuple2_2187883f { f_0: t_80, f_1: t_82 };
} else {
r_83 = t_22;
}
r_89 = r_83;
return r_89;
}

pub fn k_strata_substrate_ui_build_35c397a2_u_o1(mut x_19: Tstd_Map_3e2222ea, mut t_22: Tstd_Tuple2_2187883f, mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
let mut t_100: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_102: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_103: Tstd_Map_3e2222ea;
let mut t_104: Arc<String>;
let mut t_105: Tstrata_types_Json;
let mut t_106: Tstd_Map_3e2222ea;
let mut t_107: Arc<String>;
let mut t_108: Tstrata_types_Json;
let mut t_109: Tstd_Map_3e2222ea;
let mut t_110: Arc<String>;
let mut t_111: Tstrata_types_Json;
let mut t_112: Tstd_Map_3e2222ea;
let mut x_113: Tstrata_types_Json;
let mut x_114: Arc<String>;
let mut t_115: Arc<String>;
let mut t_116: Arc<String>;
let mut t_117: Tstd_Option_ac72a09a;
let mut t_118: Tstd_Option_ac72a09a;
let mut t_119: Tstd_Option_ac72a09a;
let mut t_120: Tstd_Option_ac72a09a;
let mut t_121: Tstd_Option_ac72a09a;
let mut t_122: Tstd_Option_fc93d43d;
let mut x_123: Tstrata_substrate_ui_ManifestEntry;
let mut x_124: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_126: Tstd_Map_3e2222ea;
let mut t_127: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>;
let mut t_128: Tstrata_types_Json;
let mut t_129: Arc<String>;
let mut t_130: u64;
let mut t_131: Tstrata_substrate_ui_Manifest;
let mut r_132: Tstrata_substrate_ui_Definition;
t_100 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_101 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_102 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_103 = k_std_map_empty_0cbb3f3c();
t_104 = k_strata_substrate_ui_build_35c397a2_u_ke584baac();
t_105 = k_strata_substrate_ui_build_35c397a2_u_kd657187e();
t_106 = k_std_map_insert_a965dc39_u(t_102, t_103, t_104, t_105);
t_107 = k_strata_substrate_ui_build_35c397a2_u_ke64df44a();
t_108 = k_strata_substrate_ui_build_35c397a2_u_kd657187e();
t_109 = k_std_map_insert_a965dc39_u(t_101, t_106, t_107, t_108);
t_110 = k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2();
t_111 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_19)) };
t_112 = k_std_map_insert_a965dc39_u(t_100, t_109, t_110, t_111);
x_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_112)) };
x_114 = k_strata_kernel_canon_hash_of_d98d0076(x_113.clone());
t_115 = k_strata_substrate_ui_build_35c397a2_u_k8e5b5078();
t_116 = k_strata_substrate_ui_build_35c397a2_u_k8e5b5078();
t_117 = k_strata_substrate_ui_build_35c397a2_u_k66a11dec();
t_118 = k_strata_substrate_ui_build_35c397a2_u_k66a11dec();
t_119 = k_strata_substrate_ui_build_35c397a2_u_k66a11dec();
t_120 = k_strata_substrate_ui_build_35c397a2_u_k66a11dec();
t_121 = k_strata_substrate_ui_build_35c397a2_u_k66a11dec();
t_122 = k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10();
x_123 = Tstrata_substrate_ui_ManifestEntry { f_0: t_115, f_1: t_116, f_2: x_114.clone(), f_3: t_117, f_4: t_118, f_5: t_119, f_6: t_120, f_7: t_121, f_8: t_122 };
x_124 = { let mut __t = t_22.f_0; let __v = x_123; __nm_push("strata.substrate.ui.build", &mut __t, __v); __t };
t_125 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_126 = k_std_map_insert_a965dc39_u(t_125, t_22.f_1, x_114, x_113);
t_127 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_128 = k_strata_kernel_json_array_1e416ad6_u(t_127, x_124.clone());
t_129 = k_strata_kernel_canon_hash_of_d98d0076(t_128);
t_130 = a0.f_0.f_0;
t_131 = Tstrata_substrate_ui_Manifest { f_0: t_129, f_1: t_130, f_2: x_124 };
r_132 = Tstrata_substrate_ui_Definition { f_0: t_131, f_1: x_126 };
return r_132;
}

pub fn k_strata_substrate_ui_definition_40f6d044(mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstrata_substrate_ui_Narrow;
t_0 = k_strata_substrate_ui_definition_40f6d044_k4dafa6f0();
return k_strata_substrate_ui_build_35c397a2_u(a0, t_0);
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

pub fn k_strata_substrate_ui_kind_object_b3016448(mut a0: Arc<String>) -> Tstd_Option_e247e6e2 {
let mut t_0: Arc<String>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_26: Tstd_Option_e247e6e2;
t_0 = k_strata_substrate_ui_kind_object_b3016448_k106f9faa();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_26 = k_strata_substrate_ui_kind_object_b3016448_kbbf917a4();
} else {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u64;
let mut x_12: Arc<String>;
let mut t_13: Arc<String>;
let mut x_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_20: Arc<String>;
let mut x_21: Arc<String>;
let mut t_22: Tstrata_types_Result_7a93bc8b;
let mut r_25: Tstd_Option_e247e6e2;
t_4 = Big::S(1i64);
t_5 = __nm_badd(x_1.clone(), t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_7 = __nm_bsub(t_6, x_1);
t_8 = Big::S(1i64);
t_9 = __nm_bsub(t_7, t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_5.clone()), t_9.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_11 = (((__nm_btos(t_5.clone())) as u64)).wrapping_add(((__nm_btos(t_9.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_5.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_11)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_12 = __nm_sslice(&*{a0}, ((__nm_btos(t_5)) as u64), ((__nm_btos(t_9)) as u64));
t_13 = k_strata_substrate_ui_kind_object_b3016448_k65de9515();
x_14 = k_std_str_find_f01bda8b_u(x_12.clone(), t_13);
t_15 = Big::S(0i64);
t_16 = __nm_blt(x_14.clone(), t_15);
if (t_16) != 0 {
r_20 = x_12;
} else {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u64;
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{x_12.clone()})) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(x_14.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_18.clone(), t_17.clone()), x_14.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_19 = (((__nm_btos(t_17.clone())) as u64)).wrapping_add(((__nm_btos(x_14.clone())) as u64));
if ((((((__nm_sbound(&*{x_12.clone()}, ((__nm_btos(t_17.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_12.clone()}, t_19)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
r_20 = __nm_sslice(&*{x_12}, ((__nm_btos(t_17)) as u64), ((__nm_btos(x_14)) as u64));
}
x_21 = r_20;
t_22 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(x_21);
{ let __nm_s = t_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
let mut v_23: Tstrata_types_ObjectTypeId;
v_23 = __f0;
r_25 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_23)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
r_25 = k_strata_substrate_ui_kind_object_b3016448_kbbf917a4();
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
return r_26;
}

fn k_strata_substrate_ui_kind_object_b3016448_k106f9faa__nm_init() -> Arc<String> {
return Arc::new(String::from(":"));
}

pub fn k_strata_substrate_ui_kind_object_b3016448_k106f9faa() -> Arc<String> { __nm_konst(10375426369787253577u64, "k_strata_substrate_ui_kind_object_b3016448_k106f9faa", k_strata_substrate_ui_kind_object_b3016448_k106f9faa__nm_init) }

fn k_strata_substrate_ui_kind_object_b3016448_k65de9515__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_ui_kind_object_b3016448_k65de9515() -> Arc<String> { __nm_konst(13053891101699431583u64, "k_strata_substrate_ui_kind_object_b3016448_k65de9515", k_strata_substrate_ui_kind_object_b3016448_k65de9515__nm_init) }

fn k_strata_substrate_ui_kind_object_b3016448_kbbf917a4__nm_init() -> Tstd_Option_e247e6e2 {
return Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
}

pub fn k_strata_substrate_ui_kind_object_b3016448_kbbf917a4() -> Tstd_Option_e247e6e2 { __nm_konst(2334262887243065841u64, "k_strata_substrate_ui_kind_object_b3016448_kbbf917a4", k_strata_substrate_ui_kind_object_b3016448_kbbf917a4__nm_init) }

pub fn k_strata_substrate_ui_screen_view_access_087086f8(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Option_e3f30334> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewId| -> Tstd_Option_e3f30334 { k_strata_substrate_ui_screen_view_access_087086f8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Option_e3f30334>) };
}

fn k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42__nm_init() -> Arc<Vec<Tstd_Tuple2_12d38a66>> {
return Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42() -> Arc<Vec<Tstd_Tuple2_12d38a66>> { __nm_konst(4981576253732744876u64, "k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42", k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_ka41979fa__nm_init() -> Tstd_Option_e3f30334 {
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C0) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_ka41979fa() -> Tstd_Option_e3f30334 { __nm_konst(15965437023822770373u64, "k_strata_substrate_ui_screen_view_access_087086f8_ka41979fa", k_strata_substrate_ui_screen_view_access_087086f8_ka41979fa__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b__nm_init() -> Tstd_Option_e3f30334 {
let mut t_0: Tstd_Option_c8e7db2b;
t_0 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_0)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b() -> Tstd_Option_e3f30334 { __nm_konst(1937495893488090682u64, "k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b", k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_kdbead212__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_kdbead212() -> Arc<Vec<Arc<String>>> { __nm_konst(6364850162871727166u64, "k_strata_substrate_ui_screen_view_access_087086f8_kdbead212", k_strata_substrate_ui_screen_view_access_087086f8_kdbead212__nm_init) }

pub fn k_strata_substrate_ui_screen_view_access_087086f8_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
let mut t_2: Tstrata_types_TenantSchema;
let mut t_3: Arc<Vec<Tstd_Tuple2_8c469107>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_7: u64;
let mut t_8: u64;
let mut x_19: Arc<Vec<Arc<String>>>;
let mut t_20: Tstrata_types_TenantSchema;
let mut x_21: Tstrata_substrate_ui_Kept;
let mut x_22: Tstd_Set_284063f7;
let mut t_23: Tstrata_types_TenantSchema;
let mut t_24: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_25: Tstd_Option_7596ef2f;
let mut r_27: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut x_28: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_29: Arc<Vec<Arc<String>>>;
let mut t_30: Arc<Vec<Arc<String>>>;
let mut t_32: u64;
let mut t_33: u64;
let mut x_38: Arc<Vec<Arc<String>>>;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: u8;
let mut r_51: Tstd_Option_e3f30334;
t_2 = cp_1.f_0.f_5.clone();
t_3 = k_strata_kernel_ui_elements_69a404f6(t_2);
t_4 = k_strata_substrate_ui_screen_view_access_087086f8_kdbead212();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
let mut t_6: Tstd_Tuple2_8c469107;
let mut r_18: Arc<Vec<Arc<String>>>;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
let mut v_10: Tstrata_types_UiScreen;
let mut t_11: u8;
let mut r_12: Arc<Vec<Arc<String>>>;
v_10 = __f0;
t_11 = k_strata_types_ViewId_eq_65b841fe_u(v_10.f_1, a0.clone());
if (t_11) != 0 {
r_12 = { let mut __t = t_5; let __v = t_6.f_0; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_12 = t_5;
}
r_18 = r_12;
}
_ => {
r_18 = t_5;
}
}
}
t_5 = r_18;
t_7 = (t_7).wrapping_add(1u64);
}
x_19 = t_5;
t_20 = cp_1.f_0.f_5.clone();
x_21 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(cp_1.clone(), t_20);
x_22 = x_21.f_2;
t_23 = cp_1.f_0.f_5.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_25 = k_std_map_get_da988c1c_u(t_24, t_23.f_9, a0);
{ let __nm_s = t_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_27 = k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_26: Tstrata_types_ViewDef;
v_26 = __f0;
r_27 = k_std_map_entries_c42aab45(v_26.f_3);
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = k_strata_substrate_ui_screen_view_access_087086f8_kdbead212();
t_30 = t_29;
t_32 = 0u64;
t_33 = (x_28.len() as u64);
'l_L_34: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
let mut t_31: Tstd_Tuple2_12d38a66;
let mut t_35: Tstrata_types_QueryId;
let mut t_36: u8;
let mut r_37: Arc<Vec<Arc<String>>>;
if ((((t_32) >= (t_33)) as u8)) != 0 {
break 'l_L_34;
} else {
}
t_31 = x_28[__nm_ix(t_32)].clone();
t_35 = t_31.f_1.f_0;
t_36 = k_strata_substrate_ui_Viewer_may_query_73c92737_u(cp_1.clone(), t_35);
if (t_36) != 0 {
r_37 = { let mut __t = t_30; let __v = t_31.f_0; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_37 = t_30;
}
t_30 = r_37;
t_32 = (t_32).wrapping_add(1u64);
}
x_38 = t_30;
t_39 = __nm_bofu((((x_19.len() as u64)) as u128));
t_40 = Big::S(0i64);
t_41 = __nm_beq(t_39, t_40);
if (t_41) != 0 {
r_51 = k_strata_substrate_ui_screen_view_access_087086f8_ka41979fa();
} else {
let mut t_45: Arc<dyn Fn(Arc<String>) -> u8>;
let mut t_46: u8;
let mut r_50: Tstd_Option_e3f30334;
t_45 = { let __c0 = x_22; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_screen_view_access_087086f8_l_42(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_46 = k_std_array_any_2cbde623_u(t_45, x_19);
if (t_46) != 0 {
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Tstd_Set_284063f7;
let mut t_49: Tstd_Option_c8e7db2b;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_std_set_of_array_7ceb5b19_u(t_47, x_38);
t_49 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_48)) };
r_50 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_49)) };
} else {
r_50 = k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b();
}
r_51 = r_50;
}
return r_51;
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_l_42(mut cp_44: Tstd_Set_284063f7, mut a0: Arc<String>) -> u8 {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_43, cp_44, a0);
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
r_49 = k_strata_substrate_ui_screen_view_access_087086f8_u_kaaaff113();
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

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82() -> Arc<Vec<Arc<String>>> { __nm_konst(6317632186140994471u64, "k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82", k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666__nm_init() -> Tstd_Option_e3f30334 {
let mut t_0: Tstd_Option_c8e7db2b;
t_0 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_0)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666() -> Tstd_Option_e3f30334 { __nm_konst(12907969562578316684u64, "k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666", k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_u_kaaaff113__nm_init() -> Tstd_Option_e3f30334 {
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C0) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_kaaaff113() -> Tstd_Option_e3f30334 { __nm_konst(15321695562618137099u64, "k_strata_substrate_ui_screen_view_access_087086f8_u_kaaaff113", k_strata_substrate_ui_screen_view_access_087086f8_u_kaaaff113__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd__nm_init() -> Arc<Vec<Tstd_Tuple2_12d38a66>> {
return Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd() -> Arc<Vec<Tstd_Tuple2_12d38a66>> { __nm_konst(16803157978159960697u64, "k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd", k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd__nm_init) }

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_l_40(mut cp_42: Tstd_Set_284063f7, mut a0: Arc<String>) -> u8 {
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_41, cp_42, a0);
}

pub fn k_strata_substrate_ui_title_text_7650227e(mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Json) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<String> { k_strata_substrate_ui_title_text_7650227e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<String>>) };
}

fn k_strata_substrate_ui_title_text_7650227e_ke922a8dc__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_ui_title_text_7650227e_ke922a8dc() -> Arc<String> { __nm_konst(1193127112233523246u64, "k_strata_substrate_ui_title_text_7650227e_ke922a8dc", k_strata_substrate_ui_title_text_7650227e_ke922a8dc__nm_init) }

pub fn k_strata_substrate_ui_title_text_7650227e_l_0(mut cp_2: Arc<String>, mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_1: Arc<String>;
let mut t_3: Tstd_Tuple2_c93ae201;
t_1 = k_strata_substrate_ui_title_text_7650227e_ke922a8dc();
t_3 = Tstd_Tuple2_c93ae201 { f_0: t_1, f_1: cp_2 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a0, t_3);
}

pub fn k_strata_substrate_ui_title_text_7650227e_u(mut a0: Arc<String>, mut a1: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<String>;
let mut t_1: Tstd_Tuple2_c93ae201;
t_0 = k_strata_substrate_ui_title_text_7650227e_u_k2bb21160();
t_1 = Tstd_Tuple2_c93ae201 { f_0: t_0, f_1: a0 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a1, t_1);
}

fn k_strata_substrate_ui_title_text_7650227e_u_k2bb21160__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_ui_title_text_7650227e_u_k2bb21160() -> Arc<String> { __nm_konst(12002156216634490011u64, "k_strata_substrate_ui_title_text_7650227e_u_k2bb21160", k_strata_substrate_ui_title_text_7650227e_u_k2bb21160__nm_init) }

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u(mut a0: Tstrata_types_Json, mut a1: Tstd_Tuple2_c93ae201) -> Arc<String> {
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0");
let mut t_0: Arc<String>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_50: Arc<String>;
t_0 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_kc2751021();
x_1 = k_std_str_find_f01bda8b_u(a1.f_1.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_50 = __nm_cat(a1.f_0, &*{a1.f_1});
} else {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: u64;
let mut x_12: Arc<String>;
let mut t_13: Arc<String>;
let mut x_14: Big;
let mut t_15: Big;
let mut t_16: u8;
let mut r_49: Arc<String>;
t_4 = Big::S(2i64);
t_5 = __nm_badd(x_1.clone(), t_4);
t_6 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
t_7 = Big::S(2i64);
t_8 = __nm_badd(x_1.clone(), t_7);
t_9 = __nm_bsub(t_6, t_8);
t_10 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), t_5.clone()), t_9.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_11 = (((__nm_btos(t_5.clone())) as u64)).wrapping_add(((__nm_btos(t_9.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_5.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_11)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_12 = __nm_sslice(&*{a1.f_1.clone()}, ((__nm_btos(t_5)) as u64), ((__nm_btos(t_9)) as u64));
t_13 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_kdd594199();
x_14 = k_std_str_find_f01bda8b_u(x_12, t_13);
t_15 = Big::S(0i64);
t_16 = __nm_blt(x_14.clone(), t_15);
if (t_16) != 0 {
r_49 = __nm_cat(a1.f_0, &*{a1.f_1});
} else {
let mut t_17: Big;
let mut t_18: Big;
let mut t_19: u64;
let mut t_20: Arc<String>;
let mut x_21: Arc<String>;
let mut t_22: Big;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: u64;
let mut x_26: Arc<String>;
let mut t_27: Tstd_Tuple2_f5a56ca7;
let mut t_28: Tstrata_types_Json;
let mut r_34: Arc<String>;
let mut x_35: Arc<String>;
let mut t_36: Big;
let mut t_37: Big;
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: Big;
let mut t_41: Big;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: u64;
let mut x_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Tstd_Tuple2_c93ae201;
let mut tcp_a0: Tstrata_types_Json;
let mut tcp_a1: Tstd_Tuple2_c93ae201;
t_17 = Big::S(0i64);
t_18 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_17.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_18.clone(), t_17.clone())) | (__nm_blt(__nm_bsub(t_18.clone(), t_17.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_19 = (((__nm_btos(t_17.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_17.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_19)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_20 = __nm_sslice(&*{a1.f_1.clone()}, ((__nm_btos(t_17)) as u64), ((__nm_btos(x_1.clone())) as u64));
x_21 = __nm_cat(a1.f_0, &*{t_20});
t_22 = Big::S(2i64);
t_23 = __nm_badd(x_1.clone(), t_22);
t_24 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_23.clone(), Big::S(0i64))) | (((__nm_blt(x_14.clone(), Big::S(0i64))) | (((__nm_blt(t_24.clone(), t_23.clone())) | (__nm_blt(__nm_bsub(t_24.clone(), t_23.clone()), x_14.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_25 = (((__nm_btos(t_23.clone())) as u64)).wrapping_add(((__nm_btos(x_14.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_23.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_25)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_26 = __nm_sslice(&*{a1.f_1.clone()}, ((__nm_btos(t_23)) as u64), ((__nm_btos(x_14.clone())) as u64));
t_27 = Tstd_Tuple2_f5a56ca7 { f_0: a0.clone(), f_1: x_26 };
t_28 = k_strata_substrate_ui_title_text_loop0_loo_4198c237(t_27);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_34 = v_30;
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_34 = v_31;
}
_ => {
r_34 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1();
}
}
}
x_35 = r_34;
t_36 = Big::S(3i64);
t_37 = __nm_badd(x_1.clone(), t_36);
t_38 = __nm_badd(t_37, x_14.clone());
t_39 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
t_40 = Big::S(3i64);
t_41 = __nm_badd(x_1, t_40);
t_42 = __nm_badd(t_41, x_14);
t_43 = __nm_bsub(t_39, t_42);
t_44 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_44.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_44.clone(), t_38.clone()), t_43.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_45 = (((__nm_btos(t_38.clone())) as u64)).wrapping_add(((__nm_btos(t_43.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_38.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_45)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
x_46 = __nm_sslice(&*{a1.f_1}, ((__nm_btos(t_38)) as u64), ((__nm_btos(t_43)) as u64));
t_47 = __nm_cat(x_21, &*{x_35});
t_48 = Tstd_Tuple2_c93ae201 { f_0: t_47, f_1: x_46 };
tcp_a0 = a0;
tcp_a1 = t_48;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_50 = r_49;
}
return r_50;
}
}

fn k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1() -> Arc<String> { __nm_konst(18322305100217341915u64, "k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1", k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1__nm_init) }

fn k_strata_substrate_ui_title_text_loop0_1105fe05_u_kc2751021__nm_init() -> Arc<String> {
return Arc::new(String::from("${"));
}

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u_kc2751021() -> Arc<String> { __nm_konst(4380752633258535204u64, "k_strata_substrate_ui_title_text_loop0_1105fe05_u_kc2751021", k_strata_substrate_ui_title_text_loop0_1105fe05_u_kc2751021__nm_init) }

fn k_strata_substrate_ui_title_text_loop0_1105fe05_u_kdd594199__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u_kdd594199() -> Arc<String> { __nm_konst(7428455323317126371u64, "k_strata_substrate_ui_title_text_loop0_1105fe05_u_kdd594199", k_strata_substrate_ui_title_text_loop0_1105fe05_u_kdd594199__nm_init) }

pub fn k_strata_substrate_ui_title_text_loop0_loo_4198c237(mut a0: Tstd_Tuple2_f5a56ca7) -> Tstrata_types_Json {
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0/loop0");
let mut t_0: Arc<String>;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_38: Tstrata_types_Json;
t_0 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k9ddfae59();
x_1 = k_std_str_find_f01bda8b_u(a0.f_1.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
let mut r_13: Tstrata_types_Json;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_8: Tstd_Map_3e2222ea;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Tstd_Option_3ee93bd4;
let mut r_12: Tstrata_types_Json;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_a108ffd7_u(t_9, v_8, a0.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_12 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
v_11 = __f0;
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
r_13 = r_12;
}
_ => {
r_13 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
}
}
r_38 = r_13;
} else {
let mut r_27: Tstrata_types_Json;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Big;
let mut t_31: Big;
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: u64;
let mut t_36: Arc<String>;
let mut t_37: Tstd_Tuple2_f5a56ca7;
let mut tcp_a0: Tstd_Tuple2_f5a56ca7;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_18: Tstd_Map_3e2222ea;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: u64;
let mut t_23: Arc<String>;
let mut t_24: Tstd_Option_3ee93bd4;
let mut r_26: Tstrata_types_Json;
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = Big::S(0i64);
t_21 = __nm_bofu(((__nm_sblen(&*{a0.f_1.clone()})) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_21.clone(), t_20.clone())) | (__nm_blt(__nm_bsub(t_21.clone(), t_20.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_22 = (((__nm_btos(t_20.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_1.clone()}, ((__nm_btos(t_20.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_1.clone()}, t_22)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_23 = __nm_sslice(&*{a0.f_1.clone()}, ((__nm_btos(t_20)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_24 = k_std_map_get_a108ffd7_u(t_19, v_18, t_23);
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_26 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_25: Tstrata_types_Json;
v_25 = __f0;
r_26 = v_25;
}
_ => {
__nm_trap();
}
}
}
r_27 = r_26;
}
_ => {
r_27 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
}
}
t_28 = Big::S(1i64);
t_29 = __nm_badd(x_1.clone(), t_28);
t_30 = __nm_bofu(((__nm_sblen(&*{a0.f_1.clone()})) as u128));
t_31 = Big::S(1i64);
t_32 = __nm_badd(x_1, t_31);
t_33 = __nm_bsub(t_30, t_32);
t_34 = __nm_bofu(((__nm_sblen(&*{a0.f_1.clone()})) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), Big::S(0i64))) | (((__nm_blt(t_34.clone(), t_29.clone())) | (__nm_blt(__nm_bsub(t_34.clone(), t_29.clone()), t_33.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{Arc::new(String::from("str.slice: range out of bounds"))});
} else {
}
t_35 = (((__nm_btos(t_29.clone())) as u64)).wrapping_add(((__nm_btos(t_33.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_1.clone()}, ((__nm_btos(t_29.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_1.clone()}, t_35)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{Arc::new(String::from("str.slice: not on character boundaries"))});
} else {
}
t_36 = __nm_sslice(&*{a0.f_1}, ((__nm_btos(t_29)) as u64), ((__nm_btos(t_33)) as u64));
t_37 = Tstd_Tuple2_f5a56ca7 { f_0: r_27, f_1: t_36 };
tcp_a0 = t_37;
a0 = tcp_a0;
continue 'l_tail;
}
return r_38;
}
}

fn k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943() -> Tstrata_types_Json { __nm_konst(17348993456789779728u64, "k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943", k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943__nm_init) }

fn k_strata_substrate_ui_title_text_loop0_loo_4198c237_k9ddfae59__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_ui_title_text_loop0_loo_4198c237_k9ddfae59() -> Arc<String> { __nm_konst(2707862147449185652u64, "k_strata_substrate_ui_title_text_loop0_loo_4198c237_k9ddfae59", k_strata_substrate_ui_title_text_loop0_loo_4198c237_k9ddfae59__nm_init) }

