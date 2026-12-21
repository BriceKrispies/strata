#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nmkp_rt::*;
use nmkp_std::*;
use nmkp_std_array::*;
use nmkp_std_char_cyc_1::*;
use nmkp_std_char_cyc_2::*;
use nmkp_std_cmp::*;
use nmkp_std_eq::*;
use nmkp_std_set::*;
use nmkp_std_utf8::*;
use nmkp_strata_kernel_debug_cyc::*;
use nmkp_strata_kernel_model::*;
use nmkp_strata_kernel_ui::*;
use nmkp_strata_types_1::*;
use nmkp_strata_types_2::*;

pub fn k_strata_kernel_products_BUNDLE_INSTALL_83de7545(mut a0: u8) -> Arc<String> {
return __nm_t0fb710b07809f247();
}

pub fn k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(mut a0: u8) -> Arc<String> {
return __nm_tab74ddec6d4a4bfe();
}

pub fn k_strata_kernel_products_apply_ae07703d_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_SchemaChange) -> Tstd_Tuple2_19b4253f {
let mut r_304: Tstd_Tuple2_19b4253f;
{ let __nm_s = a1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut v_210: Tstrata_types_InstalledProduct;
let mut t_211: Arc<String>;
let mut t_212: Arc<String>;
let mut t_213: Arc<String>;
let mut t_214: Arc<String>;
let mut t_215: Tstrata_types_Result_bf59562b;
let mut r_222: Tstd_Option_7acb0ed7;
let mut t_223: Tstrata_types_TenantSchema;
v_210 = __f0.clone();
t_211 = v_210.f_0.f_0.clone();
t_212 = __nm_cat(__nm_t3997640d2cfc8295(), &*{t_211});
t_213 = __nm_cat(t_212, &*{" "});
t_214 = __nm_cat(t_213, &*{v_210.f_1.as_str()});
t_215 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_214)) };
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
let mut t_216: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut t_217: Tstd_Map_876041ad;
let mut t_218: Tstd_Map_876041ad;
t_216 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_217 = k_std_map_empty_f80e6202();
t_218 = k_std_map_insert_282c3bd8_u(t_216, t_217, v_210.f_0.clone(), v_210.clone());
r_222 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(t_218)) };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_219: Tstd_Map_876041ad;
let mut t_220: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut t_221: Tstd_Map_876041ad;
v_219 = __f0;
t_220 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_221 = k_std_map_insert_282c3bd8_u(t_220, v_219, v_210.f_0.clone(), v_210.clone());
r_222 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(t_221)) };
}
_ => {
__nm_trap();
}
}
}
t_223 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: r_222, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_304 = Tstd_Tuple2_19b4253f { f_0: t_215, f_1: t_223 };
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut v_224: Tstrata_types_ProductId;
let mut r_243: Tstd_Tuple2_19b4253f;
v_224 = __f0.clone();
{ let __nm_s = a0.f_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
let mut t_225: Arc<String>;
let mut t_226: Tstrata_types_Result_bf59562b;
t_225 = __nm_cat(__nm_tee35c52cafe7bcd5(), &*{v_224.f_0});
t_226 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_225)) };
r_243 = Tstd_Tuple2_19b4253f { f_0: t_226, f_1: a0 };
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_227: Tstd_Map_876041ad;
let mut t_228: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut t_229: Tstd_Option_a250239d;
let mut r_242: Tstd_Tuple2_19b4253f;
v_227 = __f0.clone();
t_228 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_229 = k_std_map_get_a13c5efa_u(t_228, v_227.clone(), v_224.clone());
{ let __nm_s = t_229;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a250239d::C0 => {
let mut t_230: Arc<String>;
let mut t_231: Tstrata_types_Result_bf59562b;
t_230 = __nm_cat(__nm_tee35c52cafe7bcd5(), &*{v_224.f_0});
t_231 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_230)) };
r_242 = Tstd_Tuple2_19b4253f { f_0: t_231, f_1: a0 };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
let mut t_233: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut x_234: Tstd_Map_876041ad;
let mut t_235: Arc<String>;
let mut t_236: Tstrata_types_Result_bf59562b;
let mut t_237: Big;
let mut t_238: Big;
let mut t_239: u8;
let mut r_240: Tstd_Option_7acb0ed7;
let mut t_241: Tstrata_types_TenantSchema;
t_233 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
x_234 = k_std_map_remove_19f6969d_u(t_233, v_227, v_224.clone());
t_235 = __nm_cat(__nm_t3ee8ae3ded5a9ef8(), &*{v_224.f_0});
t_236 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_235)) };
t_237 = k_std_map_size_aff80e60(x_234.clone());
t_238 = Big::S(0i64);
t_239 = __nm_beq(t_237, t_238);
if (t_239) != 0 {
r_240 = __nm_cb255a237de8ebed4();
} else {
r_240 = Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C1(x_234)) };
}
t_241 = Tstrata_types_TenantSchema { f_0: a0.f_0, f_1: a0.f_1, f_2: a0.f_2, f_3: a0.f_3, f_4: a0.f_4, f_5: a0.f_5, f_6: a0.f_6, f_7: a0.f_7, f_8: a0.f_8, f_9: a0.f_9, f_10: a0.f_10, f_11: a0.f_11, f_12: a0.f_12, f_13: a0.f_13, f_14: a0.f_14, f_15: a0.f_15, f_16: a0.f_16, f_17: a0.f_17, f_18: a0.f_18, f_19: r_240, f_20: a0.f_20, f_21: a0.f_21, f_22: a0.f_22, f_23: a0.f_23, f_24: a0.f_24 };
r_242 = Tstd_Tuple2_19b4253f { f_0: t_236, f_1: t_241 };
}
_ => {
__nm_trap();
}
}
}
r_243 = r_242;
}
_ => {
__nm_trap();
}
}
}
r_304 = r_243;
}
_ => {
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Result_bf59562b;
t_2 = k_strata_kernel_debug_types_SchemaChange_c4a6de9e(a1);
t_3 = __nm_cat(t_2, &*{" is not a change of a product record"});
t_4 = Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(t_3)) };
r_304 = Tstd_Tuple2_19b4253f { f_0: t_4, f_1: a0 };
}
}
}
return r_304;
}

pub fn k_strata_kernel_products_entity_14ddafbe_u(mut a0: Tstrata_types_EntityKind, mut a1: Arc<String>) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_0: Arc<Vec<Tstrata_types_EntityRef>>;
let mut t_1: Tstrata_types_EntityRef;
t_0 = k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e();
t_1 = Tstrata_types_EntityRef { f_0: a0, f_1: a1 };
return { let mut __t = t_0; let __v = t_1; __nm_push("strata.kernel.products.entity", &mut __t, __v); __t };
}

fn k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e__nm_init() -> Arc<Vec<Tstrata_types_EntityRef>> {
return Arc::new(Vec::<Tstrata_types_EntityRef>::new());
}

pub fn k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e() -> Arc<Vec<Tstrata_types_EntityRef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e, k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e__nm_init)) }

pub fn k_strata_kernel_products_exists_61b212e0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_EntityRef) -> Tstd_Option_eb5e3c8e {
let mut r_95: Tstd_Option_eb5e3c8e;
{ let __nm_s = a1.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_EntityKind::C0 => {
let mut t_0: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_1: Tstrata_types_ObjectTypeId;
let mut t_2: u8;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_1 = Tstrata_types_ObjectTypeId { f_0: a1.f_1 };
t_2 = k_std_map_has_603daa88_u(t_0, a0.f_1, t_1);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_2)) };
}
__nm_Tstrata_types_EntityKind::C1 => {
let mut t_3: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_4: Tstrata_types_RoleId;
let mut t_5: u8;
t_3 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_4 = Tstrata_types_RoleId { f_0: a1.f_1 };
t_5 = k_std_map_has_17017063_u(t_3, a0.f_2, t_4);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_5)) };
}
__nm_Tstrata_types_EntityKind::C2 => {
let mut r_9: u8;
{ let __nm_s = a0.f_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_036c948e::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_036c948e::C1(__f0) => {
let mut v_6: Tstd_Map_d4f4b733;
let mut t_7: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut t_8: Tstrata_types_CapabilityName;
v_6 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_8 = Tstrata_types_CapabilityName { f_0: a1.f_1 };
r_9 = k_std_map_has_0c120a9d_u(t_7, v_6, t_8);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_9)) };
}
__nm_Tstrata_types_EntityKind::C3 => {
let mut t_10: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_11: Tstrata_types_PolicyId;
let mut t_12: u8;
t_10 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_11 = Tstrata_types_PolicyId { f_0: a1.f_1 };
t_12 = k_std_map_has_de378564_u(t_10, a0.f_6, t_11);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_12)) };
}
__nm_Tstrata_types_EntityKind::C4 => {
let mut t_13: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_14: Tstrata_types_WorkflowId;
let mut t_15: u8;
t_13 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_14 = Tstrata_types_WorkflowId { f_0: a1.f_1 };
t_15 = k_std_map_has_7cb01060_u(t_13, a0.f_7, t_14);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_15)) };
}
__nm_Tstrata_types_EntityKind::C5 => {
let mut t_16: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_17: Tstrata_types_QueryId;
let mut t_18: u8;
t_16 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_17 = Tstrata_types_QueryId { f_0: a1.f_1 };
t_18 = k_std_map_has_68c960c3_u(t_16, a0.f_8, t_17);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_18)) };
}
__nm_Tstrata_types_EntityKind::C6 => {
let mut t_19: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_20: Tstrata_types_ViewId;
let mut t_21: u8;
t_19 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_20 = Tstrata_types_ViewId { f_0: a1.f_1 };
t_21 = k_std_map_has_eacd6021_u(t_19, a0.f_9, t_20);
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(t_21)) };
}
__nm_Tstrata_types_EntityKind::C7 => {
r_95 = __nm_c55222d24c48abbd7();
}
__nm_Tstrata_types_EntityKind::C8 => {
let mut r_25: u8;
{ let __nm_s = a0.f_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_d569fa66::C0 => {
r_25 = 0u8;
}
__nm_Tstd_Option_d569fa66::C1(__f0) => {
let mut v_22: Tstd_Map_ca3cda9c;
let mut t_23: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_24: Tstrata_types_SettingId;
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_24 = Tstrata_types_SettingId { f_0: a1.f_1 };
r_25 = k_std_map_has_cfe66c13_u(t_23, v_22, t_24);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_25)) };
}
__nm_Tstrata_types_EntityKind::C9 => {
let mut r_29: u8;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_29 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_26: Tstrata_types_LedgerDeclarations;
let mut t_27: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_28: Tstrata_types_LedgerUnit;
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_28 = Tstrata_types_LedgerUnit { f_0: a1.f_1 };
r_29 = k_std_map_has_cccebae6_u(t_27, v_26.f_0, t_28);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_29)) };
}
__nm_Tstrata_types_EntityKind::C10 => {
let mut r_33: u8;
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_33 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_30: Tstrata_types_LedgerDeclarations;
let mut t_31: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
let mut t_32: Tstrata_types_LedgerPoolName;
v_30 = __f0;
t_31 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_32 = Tstrata_types_LedgerPoolName { f_0: a1.f_1 };
r_33 = k_std_map_has_b0354769_u(t_31, v_30.f_1, t_32);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_33)) };
}
__nm_Tstrata_types_EntityKind::C11 => {
r_95 = k_strata_kernel_products_exists_61b212e0_u_o0(a1, a0);
}
__nm_Tstrata_types_EntityKind::C12 => {
let mut r_64: u8;
{ let __nm_s = a0.f_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4aadd276::C0 => {
r_64 = 0u8;
}
__nm_Tstd_Option_4aadd276::C1(__f0) => {
let mut v_61: Tstd_Map_89c59361;
let mut t_62: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut t_63: Tstrata_types_TemplateId;
v_61 = __f0;
t_62 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_63 = Tstrata_types_TemplateId { f_0: a1.f_1 };
r_64 = k_std_map_has_5bd37e71_u(t_62, v_61, t_63);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_64)) };
}
__nm_Tstrata_types_EntityKind::C13 => {
let mut r_68: u8;
{ let __nm_s = a0.f_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_08182db2::C0 => {
r_68 = 0u8;
}
__nm_Tstd_Option_08182db2::C1(__f0) => {
let mut v_65: Tstd_Map_6067714f;
let mut t_66: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut t_67: Tstrata_types_TemplateId;
v_65 = __f0;
t_66 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_67 = Tstrata_types_TemplateId { f_0: a1.f_1 };
r_68 = k_std_map_has_ed48918e_u(t_66, v_65, t_67);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_68)) };
}
__nm_Tstrata_types_EntityKind::C14 => {
let mut r_71: u8;
{ let __nm_s = a0.f_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b7b7d024::C0 => {
r_71 = 0u8;
}
__nm_Tstd_Option_b7b7d024::C1(__f0) => {
let mut v_69: Tstd_Map_19a9c94d;
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
v_69 = __f0;
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_71 = k_std_map_has_e04d1dcc_u(t_70, v_69, a1.f_1);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_71)) };
}
__nm_Tstrata_types_EntityKind::C15 => {
let mut r_75: u8;
{ let __nm_s = a0.f_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ebc7eed1::C0 => {
r_75 = 0u8;
}
__nm_Tstd_Option_ebc7eed1::C1(__f0) => {
let mut v_72: Tstd_Map_a25d6b91;
let mut t_73: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_74: Tstrata_types_TriggerId;
v_72 = __f0;
t_73 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_74 = Tstrata_types_TriggerId { f_0: a1.f_1 };
r_75 = k_std_map_has_652e82ba_u(t_73, v_72, t_74);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_75)) };
}
__nm_Tstrata_types_EntityKind::C16 => {
let mut r_79: u8;
{ let __nm_s = a0.f_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cd1e9084::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_cd1e9084::C1(__f0) => {
let mut v_76: Tstd_Map_2d8a65c3;
let mut t_77: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_78: Tstrata_types_WorkflowId;
v_76 = __f0;
t_77 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_78 = Tstrata_types_WorkflowId { f_0: a1.f_1 };
r_79 = k_std_map_has_c4ce051a_u(t_77, v_76, t_78);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_79)) };
}
__nm_Tstrata_types_EntityKind::C17 => {
let mut r_83: u8;
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_83 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
let mut v_80: Tstd_Map_4319e4a8;
let mut t_81: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_82: Tstrata_types_TenantOperationId;
v_80 = __f0;
t_81 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_82 = Tstrata_types_TenantOperationId { f_0: a1.f_1 };
r_83 = k_std_map_has_62d58222_u(t_81, v_80, t_82);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_83)) };
}
__nm_Tstrata_types_EntityKind::C18 => {
let mut t_84: Tstd_Option_1fb2d2eb;
let mut r_86: u8;
t_84 = k_strata_kernel_ui_element_745b5b04_u(a0, a1.f_1);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1fb2d2eb::C0 => {
r_86 = 0u8;
}
__nm_Tstd_Option_1fb2d2eb::C1(__f0) => {
r_86 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_86)) };
}
__nm_Tstrata_types_EntityKind::C19 => {
let mut r_90: u8;
{ let __nm_s = a0.f_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ad3387a8::C0 => {
r_90 = 0u8;
}
__nm_Tstd_Option_ad3387a8::C1(__f0) => {
let mut v_87: Tstd_Map_b34b1416;
let mut t_88: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>;
let mut t_89: Tstrata_types_HoldRuleId;
v_87 = __f0;
t_88 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
t_89 = Tstrata_types_HoldRuleId { f_0: a1.f_1 };
r_90 = k_std_map_has_549458a0_u(t_88, v_87, t_89);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_90)) };
}
__nm_Tstrata_types_EntityKind::C20 => {
let mut r_94: u8;
{ let __nm_s = a0.f_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a89b1db4::C0 => {
r_94 = 0u8;
}
__nm_Tstd_Option_a89b1db4::C1(__f0) => {
let mut v_91: Tstd_Map_f76c967d;
let mut t_92: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>;
let mut t_93: Tstrata_types_SeparationId;
v_91 = __f0;
t_92 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_93 = Tstrata_types_SeparationId { f_0: a1.f_1 };
r_94 = k_std_map_has_9bc28bfd_u(t_92, v_91, t_93);
}
_ => {
__nm_trap();
}
}
}
r_95 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_94)) };
}
_ => {
__nm_trap();
}
}
}
return r_95;
}

fn k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b__nm_init() -> Tstd_Option_eb5e3c8e {
return Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(0u8)) };
}

pub fn k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b, k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b__nm_init)) }

pub fn k_strata_kernel_products_exists_61b212e0_u_l_44(mut cp_45: Tstrata_types_LedgerUnit, mut cp_51: Arc<String>, mut a0: Tstrata_types_LedgerLimit) -> u8 {
let mut t_46: u8;
let mut r_48: u8;
let mut r_50: Arc<String>;
let mut t_52: u8;
let mut t_53: u8;
t_46 = k_strata_types_LedgerUnit_eq_f08e7539_u(a0.f_0, cp_45);
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_48 = 1u8;
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
r_48 = 0u8;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_50 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_49: Tstrata_types_LedgerScope;
v_49 = __f0;
r_50 = v_49.f_0;
}
_ => {
__nm_trap();
}
}
}
t_52 = __nm_seq(&*{r_50}, &*{cp_51});
t_53 = ((r_48) & (t_52));
return ((t_46) & (t_53));
}

pub fn k_strata_kernel_products_exists_61b212e0_u_o0(mut a1: Tstrata_types_EntityRef, mut a0: Tstrata_types_TenantSchema) -> Tstd_Option_eb5e3c8e {
let mut t_34: Tstd_Option_1b021e91;
let mut r_60: Tstd_Option_eb5e3c8e;
let mut r_95: Tstd_Option_eb5e3c8e;
t_34 = k_strata_kernel_products_ledger_limit_ref_2f7296c7(a1.f_1);
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1b021e91::C0 => {
r_60 = k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b();
}
__nm_Tstd_Option_1b021e91::C1(__f0) => {
let mut v_35: Tstrata_types_LedgerDefinitionRef;
let mut r_59: Tstd_Option_eb5e3c8e;
v_35 = __f0;
{ let __nm_s = v_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
let mut v_38: Tstrata_types_LedgerUnit;
let mut v_39: Tstd_Option_fa0a2375;
let mut v_40: Tstd_Option_19a690c6;
let mut r_58: Tstd_Option_eb5e3c8e;
v_38 = __f0;
v_39 = __f1;
v_40 = __f2;
{ let __nm_s = v_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
let mut r_42: Arc<String>;
let mut x_43: Arc<String>;
let mut x_54: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>;
let mut r_56: u8;
{ let __nm_s = v_40;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_42 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_41: Tstrata_types_LedgerScope;
v_41 = __f0;
r_42 = v_41.f_0;
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
x_54 = { let __c0 = v_38; let __c1 = x_43; (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> u8 { k_strata_kernel_products_exists_61b212e0_u_l_44(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> u8>) };
{ let __nm_s = a0.f_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_65b8b3a0::C0 => {
r_56 = 0u8;
}
__nm_Tstd_Option_65b8b3a0::C1(__f0) => {
let mut v_55: Tstrata_types_LedgerDeclarations;
v_55 = __f0;
r_56 = k_std_array_any_b535d3c4_u(x_54, v_55.f_2);
}
_ => {
__nm_trap();
}
}
}
r_58 = Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C1(r_56)) };
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
r_58 = __nm_c55222d24c48abbd7();
}
_ => {
__nm_trap();
}
}
}
r_59 = r_58;
}
_ => {
r_59 = k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b();
}
}
}
r_60 = r_59;
}
_ => {
__nm_trap();
}
}
}
r_95 = r_60;
return r_95;
}

pub fn k_strata_kernel_products_foreign_change_01e81e35_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Tstrata_types_SchemaChange>>) -> Tstd_Option_ac72a09a {
let mut t_0: Tstd_Option_ac72a09a;
let mut t_1: Tstd_Set_25cfe336;
let mut t_2: Tstd_Tuple2_978c4f4b;
let mut t_3: Tstd_Tuple2_978c4f4b;
let mut t_5: u64;
let mut t_6: u64;
let mut r_212: Tstd_Option_ac72a09a;
t_0 = __nm_ce976b50b3a22bcf2();
t_1 = k_std_set_empty_c03e4919();
t_2 = Tstd_Tuple2_978c4f4b { f_0: t_0, f_1: t_1 };
t_3 = t_2;
t_5 = 0u64;
t_6 = (a1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.kernel.products.foreign_change");
let mut t_4: Tstrata_types_SchemaChange;
let mut r_180: Tstd_Tuple2_978c4f4b;
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = a1[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut r_178: Tstd_Tuple2_978c4f4b;
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
let mut v_122: Tstrata_types_InstalledProduct;
let mut t_123: Tstd_Option_a250239d;
let mut r_137: Tstd_Tuple2_978c4f4b;
v_122 = __f0;
t_123 = k_strata_kernel_products_get_a404526c_u(a0.clone(), v_122.f_0.clone());
{ let __nm_s = t_123;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a250239d::C0 => {
let mut t_124: Tstd_Option_ac72a09a;
t_124 = __nm_ce976b50b3a22bcf2();
r_137 = Tstd_Tuple2_978c4f4b { f_0: t_124, f_1: t_3.f_1 };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
let mut v_125: Tstrata_types_InstalledProduct;
let mut t_126: u8;
let mut r_136: Tstd_Tuple2_978c4f4b;
v_125 = __f0;
t_126 = __nm_seq(&*{v_125.f_1}, &*{v_122.f_1.as_str()});
if (t_126) != 0 {
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Tstd_Option_ac72a09a;
t_127 = v_122.f_0.f_0;
t_128 = __nm_cat(__nm_t377b2a06b3850e35(), &*{t_127});
t_129 = __nm_cat(t_128, &*{" at version "});
t_130 = __nm_cat(t_129, &*{v_122.f_1});
t_131 = __nm_cat(t_130, &*{" is already installed; only an upgrade to another version replaces it"});
t_132 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_131)) };
r_136 = Tstd_Tuple2_978c4f4b { f_0: t_132, f_1: t_3.f_1 };
} else {
let mut t_133: Tstd_Option_ac72a09a;
let mut t_134: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut t_135: Tstd_Set_25cfe336;
t_133 = __nm_ce976b50b3a22bcf2();
t_134 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_135 = k_std_set_insert_69d37aac_u(t_134, t_3.f_1, v_122.f_0);
r_136 = Tstd_Tuple2_978c4f4b { f_0: t_133, f_1: t_135 };
}
r_137 = r_136;
}
_ => {
__nm_trap();
}
}
}
r_178 = r_137;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
let mut v_138: Tstrata_types_ProductId;
let mut t_139: Tstd_Option_ac72a09a;
let mut t_140: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut t_141: Tstd_Set_25cfe336;
v_138 = __f0;
t_139 = __nm_ce976b50b3a22bcf2();
t_140 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_141 = k_std_set_insert_69d37aac_u(t_140, t_3.f_1, v_138);
r_178 = Tstd_Tuple2_978c4f4b { f_0: t_139, f_1: t_141 };
}
_ => {
let mut t_10: Tstd_Option_ac72a09a;
t_10 = __nm_ce976b50b3a22bcf2();
r_178 = Tstd_Tuple2_978c4f4b { f_0: t_10, f_1: t_3.f_1 };
}
}
}
r_180 = r_178;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_180 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_180;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_181: Tstd_Option_ac72a09a;
let mut t_182: Tstd_Option_ac72a09a;
let mut t_184: u64;
let mut t_185: u64;
t_181 = __nm_ce976b50b3a22bcf2();
t_182 = t_181;
t_184 = 0u64;
t_185 = (a1.len() as u64);
'l_L_186: loop {
__nm_tick("strata.kernel.products.foreign_change");
let mut t_183: Tstrata_types_SchemaChange;
let mut r_210: Tstd_Option_ac72a09a;
if ((((t_184) >= (t_185)) as u8)) != 0 {
break 'l_L_186;
} else {
}
t_183 = a1[__nm_ix(t_184)].clone();
{ let __nm_s = t_182.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_187: Arc<Vec<Tstrata_types_EntityRef>>;
let mut t_188: Tstd_Option_ac72a09a;
let mut t_189: Tstd_Option_ac72a09a;
let mut t_191: u64;
let mut t_192: u64;
t_187 = k_strata_kernel_products_touched_d4ac2451(t_183);
t_188 = __nm_ce976b50b3a22bcf2();
t_189 = t_188;
t_191 = 0u64;
t_192 = (t_187.len() as u64);
'l_L_193: loop {
__nm_tick("strata.kernel.products.foreign_change");
let mut t_190: Tstrata_types_EntityRef;
let mut r_208: Tstd_Option_ac72a09a;
if ((((t_191) >= (t_192)) as u8)) != 0 {
break 'l_L_193;
} else {
}
t_190 = t_187[__nm_ix(t_191)].clone();
{ let __nm_s = t_189.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_194: Tstd_Option_3c059af0;
let mut r_206: Tstd_Option_ac72a09a;
t_194 = k_strata_kernel_products_owner_of_3c88b598_u(a0.clone(), t_190.f_0.clone(), t_190.f_1.clone());
{ let __nm_s = t_194;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3c059af0::C0 => {
r_206 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
let mut v_195: Tstrata_types_ProductId;
let mut t_196: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
let mut t_197: u8;
let mut r_205: Tstd_Option_ac72a09a;
v_195 = __f0;
t_196 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
t_197 = k_std_set_has_ad8573f0_u(t_196, t_3.f_1.clone(), v_195.clone());
if (t_197) != 0 {
r_205 = __nm_ce976b50b3a22bcf2();
} else {
let mut r_198: Arc<String>;
let mut t_199: Arc<String>;
let mut t_200: Arc<String>;
let mut t_201: Arc<String>;
let mut t_202: Arc<String>;
let mut t_203: Arc<String>;
let mut t_204: Arc<String>;
{ let __nm_s = t_190.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_EntityKind::C0 => {
r_198 = __nm_t4fedd35a5b9918c4();
}
__nm_Tstrata_types_EntityKind::C1 => {
r_198 = __nm_t2553fbc59d76041a();
}
__nm_Tstrata_types_EntityKind::C2 => {
r_198 = __nm_t0f9b60e279381ca3();
}
__nm_Tstrata_types_EntityKind::C3 => {
r_198 = __nm_ta8824932f32aa1f1();
}
__nm_Tstrata_types_EntityKind::C4 => {
r_198 = __nm_t4968a4c1a451d9fc();
}
__nm_Tstrata_types_EntityKind::C5 => {
r_198 = __nm_t17f257ef7a888b42();
}
__nm_Tstrata_types_EntityKind::C6 => {
r_198 = __nm_t95151d61bd33b1e6();
}
__nm_Tstrata_types_EntityKind::C7 => {
r_198 = __nm_t0280cf22e7cc2887();
}
__nm_Tstrata_types_EntityKind::C8 => {
r_198 = __nm_td90bd83ef2471fff();
}
__nm_Tstrata_types_EntityKind::C9 => {
r_198 = __nm_t8605c56e3988a4ea();
}
__nm_Tstrata_types_EntityKind::C10 => {
r_198 = __nm_tb318dd5d555b0fb0();
}
__nm_Tstrata_types_EntityKind::C11 => {
r_198 = __nm_t4e43e06f6fc93f63();
}
__nm_Tstrata_types_EntityKind::C12 => {
r_198 = __nm_t295c19849ef537e8();
}
__nm_Tstrata_types_EntityKind::C13 => {
r_198 = __nm_tacf738d031360b07();
}
__nm_Tstrata_types_EntityKind::C14 => {
r_198 = __nm_t5ccb4b8e97be617f();
}
__nm_Tstrata_types_EntityKind::C15 => {
r_198 = __nm_t927c616c5defc80b();
}
__nm_Tstrata_types_EntityKind::C16 => {
r_198 = __nm_t71f4453f0227ea54();
}
__nm_Tstrata_types_EntityKind::C17 => {
r_198 = __nm_t96f2c46d1f2c20ba();
}
__nm_Tstrata_types_EntityKind::C18 => {
r_198 = __nm_t29b55092db1e4b4d();
}
__nm_Tstrata_types_EntityKind::C19 => {
r_198 = __nm_te502e96061479931();
}
__nm_Tstrata_types_EntityKind::C20 => {
r_198 = __nm_t4667e13649dfb11e();
}
_ => {
__nm_trap();
}
}
}
t_199 = __nm_cat(__nm_tccc752a99d0c5d93(), &*{r_198});
t_200 = __nm_cat(t_199, &*{" "});
t_201 = __nm_cat(t_200, &*{t_190.f_1});
t_202 = __nm_cat(t_201, &*{" is owned by the product "});
t_203 = __nm_cat(t_202, &*{v_195.f_0});
t_204 = __nm_cat(t_203, &*{"; it changes only through that product's upgrade or removal"});
r_205 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_204)) };
}
r_206 = r_205;
}
_ => {
__nm_trap();
}
}
}
r_208 = r_206;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_208 = t_189;
}
_ => {
__nm_trap();
}
}
}
t_189 = r_208;
t_191 = (t_191).wrapping_add(1u64);
}
r_210 = t_189;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_210 = t_182;
}
_ => {
__nm_trap();
}
}
}
t_182 = r_210;
t_184 = (t_184).wrapping_add(1u64);
}
r_212 = t_182;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_212 = t_3.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_212;
}

pub fn k_strata_kernel_products_get_a404526c_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ProductId) -> Tstd_Option_a250239d {
let mut r_2: Tstd_Option_a250239d;
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_2 = __nm_c42125d62ed727c68();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_0: Tstd_Map_876041ad;
let mut t_1: Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>;
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Tstrata_types_ProductId| -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering> { k_strata_types_ProductId_cmp_4ebbee3e(_a0) }) as Arc<dyn Fn(Tstrata_types_ProductId) -> Arc<dyn Fn(Tstrata_types_ProductId) -> Tstd_Ordering>>) };
r_2 = k_std_map_get_a13c5efa_u(t_1, v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_kernel_products_is_product_change_25453d2b(mut a0: Tstrata_types_SchemaChange) -> u8 {
let mut r_92: u8;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C48(__f0) => {
r_92 = 1u8;
}
__nm_Tstrata_types_SchemaChange::C49(__f0) => {
r_92 = 1u8;
}
_ => {
r_92 = 0u8;
}
}
}
return r_92;
}

pub fn k_strata_kernel_products_is_staging_role_7ec0bfc5(mut a0: Arc<String>) -> u8 {
let mut t_0: Arc<String>;
t_0 = k_strata_kernel_products_STAGING_ROLE_SUFF_8ceaa307(0u8);
return k_std_str_ends_with_8b272ed6_u(a0, t_0);
}

pub fn k_strata_kernel_products_ledger_limit_id_935b7f60_u(mut a0: Tstrata_types_LedgerUnit, mut a1: Tstd_Option_fa0a2375, mut a2: Tstd_Option_19a690c6) -> Arc<String> {
let mut r_4: Arc<String>;
let mut x_5: Arc<String>;
let mut r_7: Arc<String>;
let mut x_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
{ let __nm_s = a1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_fa0a2375::C0 => {
r_4 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_fa0a2375::C1(__f0) => {
let mut v_0: Tstrata_types_LedgerOwner;
let mut r_3: Arc<String>;
v_0 = __f0;
{ let __nm_s = v_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerOwner::C0(__f0) => {
let mut v_1: Tstrata_types_PrincipalId;
v_1 = __f0;
r_3 = __nm_cat(__nm_t8fdd342d9ccd7e56(), &*{v_1.f_0});
}
__nm_Tstrata_types_LedgerOwner::C1(__f0) => {
let mut v_2: Tstrata_types_LedgerPoolName;
v_2 = __f0;
r_3 = __nm_cat(__nm_t8032d2daa86a44df(), &*{v_2.f_0});
}
_ => {
__nm_trap();
}
}
}
r_4 = r_3;
}
_ => {
__nm_trap();
}
}
}
x_5 = r_4;
{ let __nm_s = a2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_19a690c6::C0 => {
r_7 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_19a690c6::C1(__f0) => {
let mut v_6: Tstrata_types_LedgerScope;
v_6 = __f0;
r_7 = v_6.f_0;
}
_ => {
__nm_trap();
}
}
}
x_8 = r_7;
t_9 = __nm_cat(a0.f_0, &*{"#"});
t_10 = __nm_cat(t_9, &*{x_5});
t_11 = __nm_cat(t_10, &*{"#"});
return __nm_cat(t_11, &*{x_8});
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7(mut a0: Arc<String>) -> Tstd_Option_1b021e91 {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_84: Tstd_Option_1b021e91;
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), __nm_t35a775124da7c412());
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_84 = __nm_cba1e7500023b09bf();
} else {
r_84 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_o0(a0, x_0);
}
return r_84;
}

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a__nm_init() -> Tstd_Option_f24e2c45 {
let mut t_0: Tstd_Option_fa0a2375;
t_0 = __nm_c239b28cdd2cf68a0();
return Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_0)) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a() -> Tstd_Option_f24e2c45 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a, k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a__nm_init)) }

fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65__nm_init() -> Tstd_Option_4e85f490 {
let mut t_0: Tstd_Option_19a690c6;
t_0 = __nm_c034dd81fc0ce8f0a();
return Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C1(t_0)) };
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65() -> Tstd_Option_4e85f490 { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65, k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65__nm_init)) }

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_o0(mut a0: Arc<String>, mut x_0: Big) -> Tstd_Option_1b021e91 {
let mut t_3: Big;
let mut t_4: Big;
let mut t_5: u64;
let mut x_6: Arc<String>;
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Big;
let mut t_14: u64;
let mut x_15: Arc<String>;
let mut x_16: Big;
let mut t_17: Big;
let mut t_18: u8;
let mut r_83: Tstd_Option_1b021e91;
let mut r_84: Tstd_Option_1b021e91;
t_3 = Big::S(0i64);
t_4 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
if (((__nm_blt(t_3.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_4.clone(), t_3.clone())) | (__nm_blt(__nm_bsub(t_4.clone(), t_3.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: range out of bounds"});
} else {
}
t_5 = (((__nm_btos(t_3.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a0.as_str()}, ((__nm_btos(t_3.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.as_str()}, t_5)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: not on character boundaries"});
} else {
}
x_6 = __nm_sslice(&*{a0.as_str()}, ((__nm_btos(t_3)) as u64), ((__nm_btos(x_0.clone())) as u64));
t_7 = Big::S(1i64);
t_8 = __nm_badd(x_0.clone(), t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
t_10 = Big::S(1i64);
t_11 = __nm_badd(x_0, t_10);
t_12 = __nm_bsub(t_9, t_11);
t_13 = __nm_bofu(((__nm_sblen(&*{a0.as_str()})) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_12.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_13.clone(), t_8.clone()), t_12.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: range out of bounds"});
} else {
}
t_14 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_12.clone())) as u64));
if ((((((__nm_sbound(&*{a0.as_str()}, ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.as_str()}, t_14)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: not on character boundaries"});
} else {
}
x_15 = __nm_sslice(&*{a0}, ((__nm_btos(t_8)) as u64), ((__nm_btos(t_12)) as u64));
x_16 = k_std_str_find_f01bda8b_u(x_15.clone(), __nm_t35a775124da7c412());
t_17 = Big::S(0i64);
t_18 = __nm_blt(x_16.clone(), t_17);
if (t_18) != 0 {
r_83 = __nm_cba1e7500023b09bf();
} else {
r_83 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_o1(x_15, x_16, x_6);
}
r_84 = r_83;
return r_84;
}

pub fn k_strata_kernel_products_ledger_limit_ref_2f7296c7_o1(mut x_15: Arc<String>, mut x_16: Big, mut x_6: Arc<String>) -> Tstd_Option_1b021e91 {
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: u64;
let mut x_22: Arc<String>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Big;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: u64;
let mut x_31: Arc<String>;
let mut t_32: Tstrata_types_Result_46ef12a2;
let mut r_82: Tstd_Option_1b021e91;
let mut r_83: Tstd_Option_1b021e91;
t_19 = Big::S(0i64);
t_20 = __nm_bofu(((__nm_sblen(&*{x_15.as_str()})) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(x_16.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_19.clone()), x_16.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: range out of bounds"});
} else {
}
t_21 = (((__nm_btos(t_19.clone())) as u64)).wrapping_add(((__nm_btos(x_16.clone())) as u64));
if ((((((__nm_sbound(&*{x_15.as_str()}, ((__nm_btos(t_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_15.as_str()}, t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: not on character boundaries"});
} else {
}
x_22 = __nm_sslice(&*{x_15.as_str()}, ((__nm_btos(t_19)) as u64), ((__nm_btos(x_16.clone())) as u64));
t_23 = Big::S(1i64);
t_24 = __nm_badd(x_16.clone(), t_23);
t_25 = __nm_bofu(((__nm_sblen(&*{x_15.as_str()})) as u128));
t_26 = Big::S(1i64);
t_27 = __nm_badd(x_16, t_26);
t_28 = __nm_bsub(t_25, t_27);
t_29 = __nm_bofu(((__nm_sblen(&*{x_15.as_str()})) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(t_29.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_29.clone(), t_24.clone()), t_28.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: range out of bounds"});
} else {
}
t_30 = (((__nm_btos(t_24.clone())) as u64)).wrapping_add(((__nm_btos(t_28.clone())) as u64));
if ((((((__nm_sbound(&*{x_15.as_str()}, ((__nm_btos(t_24.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_15.as_str()}, t_30)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: not on character boundaries"});
} else {
}
x_31 = __nm_sslice(&*{x_15}, ((__nm_btos(t_24)) as u64), ((__nm_btos(t_28)) as u64));
t_32 = k_strata_kernel_model_LedgerUnit_new_c8a82c08(x_6);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_46ef12a2::C0(__f0) => {
let mut v_33: Tstrata_types_LedgerUnit;
let mut t_34: u8;
let mut r_68: Tstd_Option_f24e2c45;
let mut r_80: Tstd_Option_1b021e91;
v_33 = __f0;
t_34 = __nm_seq(&*{x_22.as_str()}, &*{""});
if (t_34) != 0 {
r_68 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a();
} else {
let mut x_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_67: Tstd_Option_f24e2c45;
x_35 = k_std_str_find_f01bda8b_u(x_22.clone(), __nm_t51426dc2863367d8());
t_36 = Big::S(0i64);
t_37 = __nm_blt(x_35.clone(), t_36);
if (t_37) != 0 {
r_67 = __nm_ced49dec4196176ad();
} else {
let mut t_38: Big;
let mut t_39: Big;
let mut t_40: u64;
let mut x_41: Arc<String>;
let mut t_42: Big;
let mut t_43: Big;
let mut t_44: Big;
let mut t_45: Big;
let mut t_46: Big;
let mut t_47: Big;
let mut t_48: Big;
let mut t_49: u64;
let mut x_50: Arc<String>;
let mut t_51: u8;
let mut r_66: Tstd_Option_f24e2c45;
t_38 = Big::S(0i64);
t_39 = __nm_bofu(((__nm_sblen(&*{x_22.as_str()})) as u128));
if (((__nm_blt(t_38.clone(), Big::S(0i64))) | (((__nm_blt(x_35.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), t_38.clone())) | (__nm_blt(__nm_bsub(t_39.clone(), t_38.clone()), x_35.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: range out of bounds"});
} else {
}
t_40 = (((__nm_btos(t_38.clone())) as u64)).wrapping_add(((__nm_btos(x_35.clone())) as u64));
if ((((((__nm_sbound(&*{x_22.as_str()}, ((__nm_btos(t_38.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_22.as_str()}, t_40)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: not on character boundaries"});
} else {
}
x_41 = __nm_sslice(&*{x_22.as_str()}, ((__nm_btos(t_38)) as u64), ((__nm_btos(x_35.clone())) as u64));
t_42 = Big::S(1i64);
t_43 = __nm_badd(x_35.clone(), t_42);
t_44 = __nm_bofu(((__nm_sblen(&*{x_22.as_str()})) as u128));
t_45 = Big::S(1i64);
t_46 = __nm_badd(x_35, t_45);
t_47 = __nm_bsub(t_44, t_46);
t_48 = __nm_bofu(((__nm_sblen(&*{x_22.as_str()})) as u128));
if (((__nm_blt(t_43.clone(), Big::S(0i64))) | (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_48.clone(), t_43.clone())) | (__nm_blt(__nm_bsub(t_48.clone(), t_43.clone()), t_47.clone())))))))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: range out of bounds"});
} else {
}
t_49 = (((__nm_btos(t_43.clone())) as u64)).wrapping_add(((__nm_btos(t_47.clone())) as u64));
if ((((((__nm_sbound(&*{x_22.as_str()}, ((__nm_btos(t_43.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_22.as_str()}, t_49)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.kernel.products.ledger_limit_ref", &*{"str.slice: not on character boundaries"});
} else {
}
x_50 = __nm_sslice(&*{x_22}, ((__nm_btos(t_43)) as u64), ((__nm_btos(t_47)) as u64));
t_51 = __nm_seq(&*{x_41.as_str()}, &*{"principal"});
if (t_51) != 0 {
let mut t_52: Tstrata_types_Result_a974e693;
let mut r_57: Tstd_Option_f24e2c45;
t_52 = k_strata_kernel_model_PrincipalId_new_005520f9(x_50);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a974e693::C0(__f0) => {
let mut v_53: Tstrata_types_PrincipalId;
let mut t_54: Tstrata_types_LedgerOwner;
let mut t_55: Tstd_Option_fa0a2375;
v_53 = __f0;
t_54 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C0(v_53)) };
t_55 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_54)) };
r_57 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_55)) };
}
__nm_Tstrata_types_Result_a974e693::C1(__f0) => {
r_57 = __nm_ced49dec4196176ad();
}
_ => {
__nm_trap();
}
}
}
r_66 = r_57;
} else {
let mut t_58: u8;
let mut r_65: Tstd_Option_f24e2c45;
t_58 = __nm_seq(&*{x_41}, &*{"pool"});
if (t_58) != 0 {
let mut t_59: Tstrata_types_Result_6fd7a52f;
let mut r_64: Tstd_Option_f24e2c45;
t_59 = k_strata_kernel_model_LedgerPoolName_new_6ca8aa04(x_50);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6fd7a52f::C0(__f0) => {
let mut v_60: Tstrata_types_LedgerPoolName;
let mut t_61: Tstrata_types_LedgerOwner;
let mut t_62: Tstd_Option_fa0a2375;
v_60 = __f0;
t_61 = Tstrata_types_LedgerOwner { v: Arc::new(__nm_Tstrata_types_LedgerOwner::C1(v_60)) };
t_62 = Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C1(t_61)) };
r_64 = Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C1(t_62)) };
}
__nm_Tstrata_types_Result_6fd7a52f::C1(__f0) => {
r_64 = __nm_ced49dec4196176ad();
}
_ => {
__nm_trap();
}
}
}
r_65 = r_64;
} else {
r_65 = __nm_ced49dec4196176ad();
}
r_66 = r_65;
}
r_67 = r_66;
}
r_68 = r_67;
}
{ let __nm_s = r_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f24e2c45::C0 => {
r_80 = __nm_cba1e7500023b09bf();
}
__nm_Tstd_Option_f24e2c45::C1(__f0) => {
let mut v_69: Tstd_Option_fa0a2375;
let mut t_70: u8;
let mut r_76: Tstd_Option_4e85f490;
let mut r_79: Tstd_Option_1b021e91;
v_69 = __f0;
t_70 = __nm_seq(&*{x_31.as_str()}, &*{""});
if (t_70) != 0 {
r_76 = k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65();
} else {
let mut t_71: Tstrata_types_Result_58c12546;
let mut r_75: Tstd_Option_4e85f490;
t_71 = k_strata_kernel_model_LedgerScope_new_ffa48cef(x_31);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_58c12546::C0(__f0) => {
let mut v_72: Tstrata_types_LedgerScope;
let mut t_73: Tstd_Option_19a690c6;
v_72 = __f0;
t_73 = Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C1(v_72)) };
r_75 = Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C1(t_73)) };
}
__nm_Tstrata_types_Result_58c12546::C1(__f0) => {
r_75 = __nm_c5e61563fba39bf2a();
}
_ => {
__nm_trap();
}
}
}
r_76 = r_75;
}
{ let __nm_s = r_76;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_4e85f490::C0 => {
r_79 = __nm_cba1e7500023b09bf();
}
__nm_Tstd_Option_4e85f490::C1(__f0) => {
let mut v_77: Tstd_Option_19a690c6;
let mut t_78: Tstrata_types_LedgerDefinitionRef;
v_77 = __f0;
t_78 = Tstrata_types_LedgerDefinitionRef { v: Arc::new(__nm_Tstrata_types_LedgerDefinitionRef::C2(v_33, v_69, v_77)) };
r_79 = Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C1(t_78)) };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_79;
}
_ => {
__nm_trap();
}
}
}
r_82 = r_80;
}
__nm_Tstrata_types_Result_46ef12a2::C1(__f0) => {
r_82 = __nm_cba1e7500023b09bf();
}
_ => {
__nm_trap();
}
}
}
r_83 = r_82;
return r_83;
}

pub fn k_strata_kernel_products_list_1dc62269(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_types_InstalledProduct>> {
let mut r_1: Arc<Vec<Tstrata_types_InstalledProduct>>;
{ let __nm_s = a0.f_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_1 = k_strata_kernel_products_list_1dc62269_k54eb41b3();
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_0: Tstd_Map_876041ad;
v_0 = __f0;
r_1 = k_std_map_values_9b75d126(v_0);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

fn k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init() -> Arc<Vec<Tstrata_types_InstalledProduct>> {
return Arc::new(Vec::<Tstrata_types_InstalledProduct>::new());
}

pub fn k_strata_kernel_products_list_1dc62269_k54eb41b3() -> Arc<Vec<Tstrata_types_InstalledProduct>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_list_1dc62269_k54eb41b3, k_strata_kernel_products_list_1dc62269_k54eb41b3__nm_init)) }

pub fn k_strata_kernel_products_owner_of_3c88b598_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_EntityKind, mut a2: Arc<String>) -> Tstd_Option_3c059af0 {
let mut t_0: Arc<Vec<Tstrata_types_InstalledProduct>>;
let mut t_1: Tstd_Option_3c059af0;
let mut t_2: Tstd_Option_3c059af0;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_products_list_1dc62269(a0);
t_1 = __nm_cde4340c1c9893ec4();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.kernel.products.owner_of");
let mut t_3: Tstrata_types_InstalledProduct;
let mut r_16: Tstd_Option_3c059af0;
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_3c059af0::C0 => {
let mut t_12: Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>;
let mut t_13: u8;
let mut r_14: Tstd_Option_3c059af0;
t_12 = { let __c0 = a1.clone(); let __c1 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_EntityRef| -> u8 { k_strata_kernel_products_owner_of_3c88b598_u_l_7(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> u8>) };
t_13 = k_std_array_any_0985f0ca_u(t_12, t_3.f_3);
if (t_13) != 0 {
r_14 = Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C1(t_3.f_0)) };
} else {
r_14 = __nm_cde4340c1c9893ec4();
}
r_16 = r_14;
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
r_16 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_16;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_kernel_products_owner_of_3c88b598_u_l_7(mut cp_8: Tstrata_types_EntityKind, mut cp_10: Arc<String>, mut a0: Tstrata_types_EntityRef) -> u8 {
let mut t_9: u8;
let mut t_11: u8;
t_9 = k_strata_types_EntityKind_eq_74ebbaa8_u(a0.f_0, cp_8);
t_11 = __nm_seq(&*{a0.f_1}, &*{cp_10});
return ((t_9) & (t_11));
}

pub fn k_strata_kernel_products_problems_8aa5d983_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<Vec<Arc<String>>>) -> Arc<Vec<Arc<String>>> {
let mut r_93: Arc<Vec<Arc<String>>>;
{ let __nm_s = a0.f_19.clone();
match &*__nm_s.v {
__nm_Tstd_Option_7acb0ed7::C0 => {
r_93 = a1;
}
__nm_Tstd_Option_7acb0ed7::C1(__f0) => {
let mut v_0: Tstd_Map_876041ad;
let mut t_1: Arc<Vec<Tstd_Tuple2_e24709cc>>;
let mut t_2: Tstd_Map_acf448c6;
let mut t_3: Tstd_Set_4996b1f3;
let mut t_4: Tstd_Tuple2_9ba059f0;
let mut t_5: Tstd_Tuple2_fcc24a67;
let mut t_6: Tstd_Tuple2_fcc24a67;
let mut t_8: u64;
let mut t_9: u64;
v_0 = __f0.clone();
t_1 = k_std_map_entries_eae4229a(v_0);
t_2 = k_std_map_empty_8ca60ae6();
t_3 = k_std_set_empty_09761b0d();
t_4 = Tstd_Tuple2_9ba059f0 { f_0: t_2, f_1: t_3 };
t_5 = Tstd_Tuple2_fcc24a67 { f_0: a1, f_1: t_4 };
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_1.len() as u64);
'l_L_10: loop {
__nm_tick("strata.kernel.products.problems");
let mut t_7: Tstd_Tuple2_e24709cc;
let mut t_11: Tstrata_types_ProductId;
let mut t_12: u8;
let mut t_13: u8;
let mut r_23: Tstd_Tuple2_fcc24a67;
let mut x_24: Tstd_Tuple2_fcc24a67;
let mut t_25: Arc<Vec<Tstrata_types_EntityRef>>;
let mut t_26: Tstd_Tuple2_fcc24a67;
let mut t_28: u64;
let mut t_29: u64;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_1[__nm_ix(t_8)].clone();
t_11 = t_7.f_1.f_0.clone();
t_12 = k_strata_types_ProductId_eq_ff61118b_u(t_7.f_0.clone(), t_11);
t_13 = ((t_12) ^ (1u8));
if (t_13) != 0 {
let mut t_14: Arc<String>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Tstrata_types_ProductId;
let mut t_18: Arc<String>;
let mut t_19: Arc<Vec<Arc<String>>>;
let mut t_20: Tstd_Map_acf448c6;
let mut t_21: Tstd_Set_4996b1f3;
let mut t_22: Tstd_Tuple2_9ba059f0;
t_14 = t_7.f_0.f_0.clone();
t_15 = __nm_cat(__nm_tdda4e01519e87e79(), &*{t_14});
t_16 = __nm_cat(t_15, &*{": is stored under another id, "});
t_17 = t_7.f_1.f_0.clone();
t_18 = __nm_cat(t_16, &*{t_17.f_0});
t_19 = { let mut __t = t_6.f_0; let __v = t_18; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_20 = t_6.f_1.f_0.clone();
t_21 = t_6.f_1.f_1;
t_22 = Tstd_Tuple2_9ba059f0 { f_0: t_20, f_1: t_21 };
r_23 = Tstd_Tuple2_fcc24a67 { f_0: t_19, f_1: t_22 };
} else {
r_23 = t_6;
}
x_24 = r_23;
t_25 = t_7.f_1.f_3;
t_26 = x_24;
t_28 = 0u64;
t_29 = (t_25.len() as u64);
'l_L_30: loop {
__nm_tick("strata.kernel.products.problems");
let mut t_27: Tstrata_types_EntityRef;
let mut t_31: Arc<String>;
let mut x_32: Tstd_Tuple2_c93ae201;
let mut t_33: Tstd_Option_eb5e3c8e;
let mut r_35: u8;
let mut r_48: Tstd_Tuple2_fcc24a67;
let mut x_49: Tstd_Tuple2_fcc24a67;
let mut t_50: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_51: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>;
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>;
let mut t_54: Tstd_Map_acf448c6;
let mut x_55: Tstd_Option_3c059af0;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>;
let mut t_60: Tstd_Map_acf448c6;
let mut x_61: Tstd_Map_acf448c6;
let mut r_92: Tstd_Tuple2_fcc24a67;
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_25[__nm_ix(t_28)].clone();
t_31 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_27.f_0.clone());
x_32 = Tstd_Tuple2_c93ae201 { f_0: t_31, f_1: t_27.f_1.clone() };
t_33 = k_strata_kernel_products_exists_61b212e0_u(a0.clone(), t_27.clone());
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_35 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_34: u8;
v_34 = __f0;
r_35 = ((v_34) ^ (1u8));
}
_ => {
__nm_trap();
}
}
}
if (r_35) != 0 {
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<Vec<Arc<String>>>;
let mut t_45: Tstd_Map_acf448c6;
let mut t_46: Tstd_Set_4996b1f3;
let mut t_47: Tstd_Tuple2_9ba059f0;
t_36 = t_7.f_0.f_0.clone();
t_37 = __nm_cat(__nm_tdda4e01519e87e79(), &*{t_36});
t_38 = __nm_cat(t_37, &*{": owns the "});
t_39 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_27.f_0.clone());
t_40 = __nm_cat(t_38, &*{t_39});
t_41 = __nm_cat(t_40, &*{" "});
t_42 = __nm_cat(t_41, &*{t_27.f_1.as_str()});
t_43 = __nm_cat(t_42, &*{", which does not exist"});
t_44 = { let mut __t = t_26.f_0; let __v = t_43; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_45 = t_26.f_1.f_0.clone();
t_46 = t_26.f_1.f_1;
t_47 = Tstd_Tuple2_9ba059f0 { f_0: t_45, f_1: t_46 };
r_48 = Tstd_Tuple2_fcc24a67 { f_0: t_44, f_1: t_47 };
} else {
r_48 = t_26;
}
x_49 = r_48;
t_50 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_51 = k_std_Tuple2_cmp_9527f18c(t_50);
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = (&*(t_51))(t_52);
t_54 = x_49.f_1.f_0.clone();
x_55 = k_std_map_get_ce899a96_u(t_53, t_54, x_32.clone());
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_std_Tuple2_cmp_9527f18c(t_56);
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = (&*(t_57))(t_58);
t_60 = x_49.f_1.f_0.clone();
x_61 = k_std_map_insert_9b10113e_u(t_59, t_60, x_32.clone(), t_7.f_0.clone());
{ let __nm_s = x_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3c059af0::C0 => {
let mut t_62: Tstd_Set_4996b1f3;
let mut t_63: Tstd_Tuple2_9ba059f0;
t_62 = x_49.f_1.f_1;
t_63 = Tstd_Tuple2_9ba059f0 { f_0: x_61, f_1: t_62 };
r_92 = Tstd_Tuple2_fcc24a67 { f_0: x_49.f_0, f_1: t_63 };
}
__nm_Tstd_Option_3c059af0::C1(__f0) => {
let mut v_64: Tstrata_types_ProductId;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_68: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>;
let mut t_69: Tstd_Set_4996b1f3;
let mut t_70: u8;
let mut t_71: u8;
let mut r_91: Tstd_Tuple2_fcc24a67;
v_64 = __f0;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_Tuple2_cmp_9527f18c(t_65);
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = (&*(t_66))(t_67);
t_69 = x_49.f_1.f_1.clone();
t_70 = k_std_set_has_4479a490_u(t_68, t_69, x_32.clone());
t_71 = ((t_70) ^ (1u8));
if (t_71) != 0 {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<Vec<Arc<String>>>;
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Arc<dyn Fn(Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>>;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Arc<dyn Fn(Tstd_Tuple2_c93ae201) -> Tstd_Ordering>>;
let mut t_86: Tstd_Set_4996b1f3;
let mut t_87: Tstd_Set_4996b1f3;
let mut t_88: Tstd_Tuple2_9ba059f0;
t_72 = k_strata_kernel_debug_types_EntityKind_f389e27d(t_27.f_0);
t_73 = k_std_str_lower_ascii_e68674d5(t_72);
t_74 = __nm_cat(t_73, &*{" "});
t_75 = __nm_cat(t_74, &*{t_27.f_1});
t_76 = __nm_cat(t_75, &*{" is owned by both "});
t_77 = __nm_cat(t_76, &*{v_64.f_0});
t_78 = __nm_cat(t_77, &*{" and "});
t_79 = t_7.f_0.f_0.clone();
t_80 = __nm_cat(t_78, &*{t_79});
t_81 = { let mut __t = x_49.f_0; let __v = t_80; __nm_push("strata.kernel.products.problems", &mut __t, __v); __t };
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_std_Tuple2_cmp_9527f18c(t_82);
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = (&*(t_83))(t_84);
t_86 = x_49.f_1.f_1;
t_87 = k_std_set_insert_01dbc49e_u(t_85, t_86, x_32);
t_88 = Tstd_Tuple2_9ba059f0 { f_0: x_61, f_1: t_87 };
r_91 = Tstd_Tuple2_fcc24a67 { f_0: t_81, f_1: t_88 };
} else {
let mut t_89: Tstd_Set_4996b1f3;
let mut t_90: Tstd_Tuple2_9ba059f0;
t_89 = x_49.f_1.f_1;
t_90 = Tstd_Tuple2_9ba059f0 { f_0: x_61, f_1: t_89 };
r_91 = Tstd_Tuple2_fcc24a67 { f_0: x_49.f_0, f_1: t_90 };
}
r_92 = r_91;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_92;
t_28 = (t_28).wrapping_add(1u64);
}
t_6 = t_26;
t_8 = (t_8).wrapping_add(1u64);
}
r_93 = t_6.f_0;
}
_ => {
__nm_trap();
}
}
}
return r_93;
}

pub fn k_strata_kernel_products_touched_d4ac2451(mut a0: Tstrata_types_SchemaChange) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_SchemaChange::C0(__f0, __f1) => {
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_2: Tstrata_types_EntityKind;
v_0 = __f0;
t_2 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_2, v_0.f_0);
}
__nm_Tstrata_types_SchemaChange::C1(__f0, __f1) => {
let mut v_3: Tstrata_types_ObjectTypeId;
let mut t_5: Tstrata_types_EntityKind;
v_3 = __f0;
t_5 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_5, v_3.f_0);
}
__nm_Tstrata_types_SchemaChange::C2(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_6: Tstrata_types_ObjectTypeId;
let mut t_12: Tstrata_types_EntityKind;
v_6 = __f0;
t_12 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_12, v_6.f_0);
}
__nm_Tstrata_types_SchemaChange::C3(__f0, __f1) => {
let mut v_13: Tstrata_types_ObjectTypeId;
let mut t_15: Tstrata_types_EntityKind;
v_13 = __f0;
t_15 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_15, v_13.f_0);
}
__nm_Tstrata_types_SchemaChange::C4(__f0, __f1) => {
let mut v_16: Tstrata_types_ObjectTypeId;
let mut t_18: Tstrata_types_EntityKind;
v_16 = __f0;
t_18 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_18, v_16.f_0);
}
__nm_Tstrata_types_SchemaChange::C5(__f0, __f1) => {
let mut v_19: Tstrata_types_ObjectTypeId;
let mut t_21: Tstrata_types_EntityKind;
v_19 = __f0;
t_21 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_21, v_19.f_0);
}
__nm_Tstrata_types_SchemaChange::C6(__f0) => {
let mut v_22: Tstrata_types_RoleDef;
v_22 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o0(v_22);
}
__nm_Tstrata_types_SchemaChange::C7(__f0, __f1) => {
let mut v_25: Tstrata_types_RoleId;
let mut t_27: Tstrata_types_EntityKind;
v_25 = __f0;
t_27 = __nm_cd44806a75e8356a1();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_27, v_25.f_0);
}
__nm_Tstrata_types_SchemaChange::C8(__f0) => {
let mut v_28: Tstrata_types_PolicyDef;
v_28 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o1(v_28);
}
__nm_Tstrata_types_SchemaChange::C9(__f0) => {
let mut v_31: Tstrata_types_PolicyId;
let mut t_32: Tstrata_types_EntityKind;
v_31 = __f0;
t_32 = __nm_c34ead392977cd968();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_32, v_31.f_0);
}
__nm_Tstrata_types_SchemaChange::C10(__f0) => {
let mut v_33: Tstrata_types_WorkflowDef;
v_33 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o2(v_33);
}
__nm_Tstrata_types_SchemaChange::C11(__f0) => {
let mut v_36: Tstrata_types_WorkflowId;
let mut t_37: Tstrata_types_EntityKind;
v_36 = __f0;
t_37 = __nm_c7044886b9af99aef();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_37, v_36.f_0);
}
__nm_Tstrata_types_SchemaChange::C12(__f0) => {
let mut v_38: Tstrata_types_QueryDef;
v_38 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o3(v_38);
}
__nm_Tstrata_types_SchemaChange::C13(__f0) => {
let mut v_41: Tstrata_types_QueryId;
let mut t_42: Tstrata_types_EntityKind;
v_41 = __f0;
t_42 = __nm_c7dc352d990dca6fd();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_42, v_41.f_0);
}
__nm_Tstrata_types_SchemaChange::C14(__f0) => {
let mut v_43: Tstrata_types_ViewDef;
v_43 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o4(v_43);
}
__nm_Tstrata_types_SchemaChange::C15(__f0) => {
let mut v_46: Tstrata_types_ViewId;
let mut t_47: Tstrata_types_EntityKind;
v_46 = __f0;
t_47 = __nm_ccd866dc036cb2e1d();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_47, v_46.f_0);
}
__nm_Tstrata_types_SchemaChange::C16(__f0) => {
let mut v_48: Tstrata_types_TriggerDef;
v_48 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o5(v_48);
}
__nm_Tstrata_types_SchemaChange::C17(__f0) => {
let mut v_51: Tstrata_types_TriggerId;
let mut t_52: Tstrata_types_EntityKind;
v_51 = __f0;
t_52 = __nm_cfc67136ca0b3421b();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_52, v_51.f_0);
}
__nm_Tstrata_types_SchemaChange::C18(__f0) => {
let mut v_53: Tstrata_types_AutomationDef;
v_53 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o6(v_53);
}
__nm_Tstrata_types_SchemaChange::C19(__f0) => {
let mut v_56: Tstrata_types_WorkflowId;
let mut t_57: Tstrata_types_EntityKind;
v_56 = __f0;
t_57 = __nm_c1b7b0a112be7b460();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_57, v_56.f_0);
}
__nm_Tstrata_types_SchemaChange::C20(__f0) => {
let mut v_58: Tstrata_types_TenantOperationDef;
v_58 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o7(v_58);
}
__nm_Tstrata_types_SchemaChange::C21(__f0) => {
let mut v_61: Tstrata_types_TenantOperationId;
let mut t_62: Tstrata_types_EntityKind;
v_61 = __f0;
t_62 = __nm_c887a2637f52247d8();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_62, v_61.f_0);
}
__nm_Tstrata_types_SchemaChange::C22(__f0, __f1) => {
let mut v_63: Tstrata_types_ObjectTypeId;
let mut t_65: Tstrata_types_EntityKind;
v_63 = __f0;
t_65 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_65, v_63.f_0);
}
__nm_Tstrata_types_SchemaChange::C23(__f0, __f1) => {
let mut v_66: Tstrata_types_ObjectTypeId;
let mut t_68: Tstrata_types_EntityKind;
v_66 = __f0;
t_68 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_68, v_66.f_0);
}
__nm_Tstrata_types_SchemaChange::C24(__f0) => {
let mut v_69: Tstrata_types_SettingDef;
v_69 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o8(v_69);
}
__nm_Tstrata_types_SchemaChange::C25(__f0) => {
let mut v_72: Tstrata_types_SettingId;
let mut t_73: Tstrata_types_EntityKind;
v_72 = __f0;
t_73 = __nm_c2e9adcd428e6089b();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_73, v_72.f_0);
}
__nm_Tstrata_types_SchemaChange::C26(__f0) => {
let mut v_74: Tstrata_types_CapabilityDef;
v_74 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o9(v_74);
}
__nm_Tstrata_types_SchemaChange::C27(__f0) => {
let mut v_77: Tstrata_types_CapabilityName;
let mut t_78: Tstrata_types_EntityKind;
v_77 = __f0;
t_78 = __nm_c60da956a0efc82e4();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_78, v_77.f_0);
}
__nm_Tstrata_types_SchemaChange::C28(__f0) => {
let mut v_79: Tstrata_types_LedgerUnitDecl;
v_79 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o10(v_79);
}
__nm_Tstrata_types_SchemaChange::C29(__f0) => {
let mut v_82: Tstrata_types_LedgerPoolDecl;
v_82 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o11(v_82);
}
__nm_Tstrata_types_SchemaChange::C30(__f0) => {
let mut v_85: Tstrata_types_LedgerLimit;
v_85 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o12(v_85);
}
__nm_Tstrata_types_SchemaChange::C31(__f0) => {
let mut v_88: Tstrata_types_LedgerDefinitionRef;
v_88 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o13(v_88);
}
__nm_Tstrata_types_SchemaChange::C32(__f0, __f1) => {
let mut v_99: Tstrata_types_ObjectTypeId;
let mut t_101: Tstrata_types_EntityKind;
v_99 = __f0;
t_101 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_101, v_99.f_0);
}
__nm_Tstrata_types_SchemaChange::C33(__f0) => {
let mut v_102: Tstrata_types_ObjectTypeId;
let mut t_103: Tstrata_types_EntityKind;
v_102 = __f0;
t_103 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_103, v_102.f_0);
}
__nm_Tstrata_types_SchemaChange::C34(__f0, __f1) => {
let mut v_104: Tstrata_types_ObjectTypeId;
let mut t_106: Tstrata_types_EntityKind;
v_104 = __f0;
t_106 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_106, v_104.f_0);
}
__nm_Tstrata_types_SchemaChange::C35(__f0) => {
let mut v_107: Tstrata_types_ObjectTypeId;
let mut t_108: Tstrata_types_EntityKind;
v_107 = __f0;
t_108 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_108, v_107.f_0);
}
__nm_Tstrata_types_SchemaChange::C36(__f0, __f1) => {
let mut v_109: Tstrata_types_ObjectTypeId;
let mut t_111: Tstrata_types_EntityKind;
v_109 = __f0;
t_111 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_111, v_109.f_0);
}
__nm_Tstrata_types_SchemaChange::C37(__f0) => {
let mut v_112: Tstrata_types_ObjectTypeId;
let mut t_113: Tstrata_types_EntityKind;
v_112 = __f0;
t_113 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_113, v_112.f_0);
}
__nm_Tstrata_types_SchemaChange::C38(__f0, __f1) => {
let mut v_114: Tstrata_types_ObjectTypeId;
let mut t_116: Tstrata_types_EntityKind;
v_114 = __f0;
t_116 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_116, v_114.f_0);
}
__nm_Tstrata_types_SchemaChange::C39(__f0) => {
let mut v_117: Tstrata_types_ObjectTypeId;
let mut t_118: Tstrata_types_EntityKind;
v_117 = __f0;
t_118 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_118, v_117.f_0);
}
__nm_Tstrata_types_SchemaChange::C40(__f0, __f1) => {
let mut v_119: Tstrata_types_ObjectTypeId;
let mut t_121: Tstrata_types_EntityKind;
v_119 = __f0;
t_121 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_121, v_119.f_0);
}
__nm_Tstrata_types_SchemaChange::C41(__f0) => {
let mut v_122: Tstrata_types_RoleId;
let mut t_123: Tstrata_types_EntityKind;
v_122 = __f0;
t_123 = __nm_cd44806a75e8356a1();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_123, v_122.f_0);
}
__nm_Tstrata_types_SchemaChange::C42(__f0) => {
let mut v_124: Tstrata_types_MailTemplateDecl;
v_124 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o14(v_124);
}
__nm_Tstrata_types_SchemaChange::C43(__f0) => {
let mut v_127: Tstrata_types_TemplateId;
let mut t_128: Tstrata_types_EntityKind;
v_127 = __f0;
t_128 = __nm_caaeb858ea7b6a696();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_128, v_127.f_0);
}
__nm_Tstrata_types_SchemaChange::C44(__f0) => {
let mut v_129: Tstrata_types_NoticeTemplateDecl;
v_129 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o15(v_129);
}
__nm_Tstrata_types_SchemaChange::C45(__f0) => {
let mut v_132: Tstrata_types_TemplateId;
let mut t_133: Tstrata_types_EntityKind;
v_132 = __f0;
t_133 = __nm_c59bf7628cedb6ed0();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_133, v_132.f_0);
}
__nm_Tstrata_types_SchemaChange::C46(__f0) => {
let mut v_134: Tstrata_types_TokenDecl;
let mut t_135: Tstrata_types_EntityKind;
v_134 = __f0;
t_135 = __nm_cd3cb96dd71011a2a();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_135, v_134.f_0);
}
__nm_Tstrata_types_SchemaChange::C47(__f0) => {
let mut v_136: Arc<String>;
let mut t_137: Tstrata_types_EntityKind;
v_136 = __f0;
t_137 = __nm_cd3cb96dd71011a2a();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_137, v_136);
}
__nm_Tstrata_types_SchemaChange::C50(__f0, __f1) => {
let mut v_140: Tstrata_types_ObjectTypeId;
let mut t_142: Tstrata_types_EntityKind;
v_140 = __f0;
t_142 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_142, v_140.f_0);
}
__nm_Tstrata_types_SchemaChange::C51(__f0) => {
let mut v_143: Tstrata_types_ObjectTypeId;
let mut t_144: Tstrata_types_EntityKind;
v_143 = __f0;
t_144 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_144, v_143.f_0);
}
__nm_Tstrata_types_SchemaChange::C52(__f0) => {
let mut v_145: Tstrata_types_ObjectTypeId;
let mut t_146: Tstrata_types_EntityKind;
v_145 = __f0;
t_146 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_146, v_145.f_0);
}
__nm_Tstrata_types_SchemaChange::C53(__f0, __f1, __f2) => {
let mut v_147: Tstrata_types_ObjectTypeId;
let mut t_150: Tstrata_types_EntityKind;
v_147 = __f0;
t_150 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_150, v_147.f_0);
}
__nm_Tstrata_types_SchemaChange::C54(__f0, __f1, __f2, __f3) => {
let mut v_151: Tstrata_types_ObjectTypeId;
let mut t_155: Tstrata_types_EntityKind;
v_151 = __f0;
t_155 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_155, v_151.f_0);
}
__nm_Tstrata_types_SchemaChange::C55(__f0, __f1, __f2, __f3, __f4, __f5) => {
let mut v_156: Tstrata_types_ObjectTypeId;
let mut t_162: Tstrata_types_EntityKind;
v_156 = __f0;
t_162 = __nm_cec7ff1a8d9ae5790();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_162, v_156.f_0);
}
__nm_Tstrata_types_SchemaChange::C56(__f0, __f1) => {
let mut v_163: Arc<String>;
let mut t_165: Tstrata_types_EntityKind;
v_163 = __f0;
t_165 = __nm_c9ab3405b037f5aee();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_165, v_163);
}
__nm_Tstrata_types_SchemaChange::C57(__f0) => {
let mut v_166: Arc<String>;
let mut t_167: Tstrata_types_EntityKind;
v_166 = __f0;
t_167 = __nm_c9ab3405b037f5aee();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_167, v_166);
}
__nm_Tstrata_types_SchemaChange::C58(__f0) => {
let mut v_168: Tstrata_types_HoldRule;
v_168 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o16(v_168);
}
__nm_Tstrata_types_SchemaChange::C59(__f0) => {
let mut v_171: Tstrata_types_HoldRuleId;
let mut t_172: Tstrata_types_EntityKind;
v_171 = __f0;
t_172 = __nm_ca54f9460455cb027();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_172, v_171.f_0);
}
__nm_Tstrata_types_SchemaChange::C60(__f0) => {
let mut v_173: Tstrata_types_SeparationDef;
v_173 = __f0;
r_178 = k_strata_kernel_products_touched_d4ac2451_o17(v_173);
}
__nm_Tstrata_types_SchemaChange::C61(__f0) => {
let mut v_176: Tstrata_types_SeparationId;
let mut t_177: Tstrata_types_EntityKind;
v_176 = __f0;
t_177 = __nm_c46d2489927bca85c();
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_177, v_176.f_0);
}
_ => {
r_178 = k_strata_kernel_products_touched_d4ac2451_k910d0c71();
}
}
}
return r_178;
}

fn k_strata_kernel_products_touched_d4ac2451_k910d0c71__nm_init() -> Arc<Vec<Tstrata_types_EntityRef>> {
return Arc::new(Vec::<Tstrata_types_EntityRef>::new());
}

pub fn k_strata_kernel_products_touched_d4ac2451_k910d0c71() -> Arc<Vec<Tstrata_types_EntityRef>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_kernel_products_touched_d4ac2451_k910d0c71, k_strata_kernel_products_touched_d4ac2451_k910d0c71__nm_init)) }

pub fn k_strata_kernel_products_touched_d4ac2451_o0(mut v_22: Tstrata_types_RoleDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_23: Tstrata_types_EntityKind;
let mut t_24: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_23 = __nm_cd44806a75e8356a1();
t_24 = v_22.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_23, t_24);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o1(mut v_28: Tstrata_types_PolicyDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_29: Tstrata_types_EntityKind;
let mut t_30: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_29 = __nm_c34ead392977cd968();
t_30 = v_28.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_29, t_30);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o10(mut v_79: Tstrata_types_LedgerUnitDecl) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_80: Tstrata_types_EntityKind;
let mut t_81: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_80 = __nm_c9d6c4659507f6044();
t_81 = v_79.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_80, t_81);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o11(mut v_82: Tstrata_types_LedgerPoolDecl) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_83: Tstrata_types_EntityKind;
let mut t_84: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_83 = __nm_cdfb4a3cb4c6e7ac1();
t_84 = v_82.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_83, t_84);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o12(mut v_85: Tstrata_types_LedgerLimit) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_86: Tstrata_types_EntityKind;
let mut t_87: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_86 = __nm_cfda856dc71d0f431();
t_87 = k_strata_kernel_products_ledger_limit_id_935b7f60_u(v_85.f_0, v_85.f_1, v_85.f_6);
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_86, t_87);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o13(mut v_88: Tstrata_types_LedgerDefinitionRef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut r_98: Arc<Vec<Tstrata_types_EntityRef>>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
{ let __nm_s = v_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_LedgerDefinitionRef::C0(__f0) => {
let mut v_89: Tstrata_types_LedgerUnit;
let mut t_90: Tstrata_types_EntityKind;
v_89 = __f0;
t_90 = __nm_c9d6c4659507f6044();
r_98 = k_strata_kernel_products_entity_14ddafbe_u(t_90, v_89.f_0);
}
__nm_Tstrata_types_LedgerDefinitionRef::C1(__f0) => {
let mut v_91: Tstrata_types_LedgerPoolName;
let mut t_92: Tstrata_types_EntityKind;
v_91 = __f0;
t_92 = __nm_cdfb4a3cb4c6e7ac1();
r_98 = k_strata_kernel_products_entity_14ddafbe_u(t_92, v_91.f_0);
}
__nm_Tstrata_types_LedgerDefinitionRef::C2(__f0, __f1, __f2) => {
let mut v_93: Tstrata_types_LedgerUnit;
let mut v_94: Tstd_Option_fa0a2375;
let mut v_95: Tstd_Option_19a690c6;
let mut t_96: Tstrata_types_EntityKind;
let mut t_97: Arc<String>;
v_93 = __f0;
v_94 = __f1;
v_95 = __f2;
t_96 = __nm_cfda856dc71d0f431();
t_97 = k_strata_kernel_products_ledger_limit_id_935b7f60_u(v_93, v_94, v_95);
r_98 = k_strata_kernel_products_entity_14ddafbe_u(t_96, t_97);
}
_ => {
__nm_trap();
}
}
}
r_178 = r_98;
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o14(mut v_124: Tstrata_types_MailTemplateDecl) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_125: Tstrata_types_EntityKind;
let mut t_126: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_125 = __nm_caaeb858ea7b6a696();
t_126 = v_124.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_125, t_126);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o15(mut v_129: Tstrata_types_NoticeTemplateDecl) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_130: Tstrata_types_EntityKind;
let mut t_131: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_130 = __nm_c59bf7628cedb6ed0();
t_131 = v_129.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_130, t_131);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o16(mut v_168: Tstrata_types_HoldRule) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_169: Tstrata_types_EntityKind;
let mut t_170: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_169 = __nm_ca54f9460455cb027();
t_170 = v_168.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_169, t_170);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o17(mut v_173: Tstrata_types_SeparationDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_174: Tstrata_types_EntityKind;
let mut t_175: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_174 = __nm_c46d2489927bca85c();
t_175 = v_173.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_174, t_175);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o2(mut v_33: Tstrata_types_WorkflowDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_34: Tstrata_types_EntityKind;
let mut t_35: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_34 = __nm_c7044886b9af99aef();
t_35 = v_33.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_34, t_35);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o3(mut v_38: Tstrata_types_QueryDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_39: Tstrata_types_EntityKind;
let mut t_40: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_39 = __nm_c7dc352d990dca6fd();
t_40 = v_38.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_39, t_40);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o4(mut v_43: Tstrata_types_ViewDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_44: Tstrata_types_EntityKind;
let mut t_45: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_44 = __nm_ccd866dc036cb2e1d();
t_45 = v_43.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_44, t_45);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o5(mut v_48: Tstrata_types_TriggerDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_49: Tstrata_types_EntityKind;
let mut t_50: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_49 = __nm_cfc67136ca0b3421b();
t_50 = v_48.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_49, t_50);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o6(mut v_53: Tstrata_types_AutomationDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_54: Tstrata_types_EntityKind;
let mut t_55: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_54 = __nm_c1b7b0a112be7b460();
t_55 = v_53.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_54, t_55);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o7(mut v_58: Tstrata_types_TenantOperationDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_59: Tstrata_types_EntityKind;
let mut t_60: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_59 = __nm_c887a2637f52247d8();
t_60 = v_58.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_59, t_60);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o8(mut v_69: Tstrata_types_SettingDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_70: Tstrata_types_EntityKind;
let mut t_71: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_70 = __nm_c2e9adcd428e6089b();
t_71 = v_69.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_70, t_71);
return r_178;
}

pub fn k_strata_kernel_products_touched_d4ac2451_o9(mut v_74: Tstrata_types_CapabilityDef) -> Arc<Vec<Tstrata_types_EntityRef>> {
let mut t_75: Tstrata_types_EntityKind;
let mut t_76: Arc<String>;
let mut r_178: Arc<Vec<Tstrata_types_EntityRef>>;
t_75 = __nm_c60da956a0efc82e4();
t_76 = v_74.f_0.f_0;
r_178 = k_strata_kernel_products_entity_14ddafbe_u(t_75, t_76);
return r_178;
}

struct __nm_Ks {
__nm_c034dd81fc0ce8f0a: std::cell::RefCell<Option<Tstd_Option_19a690c6>>,
__nm_c1b7b0a112be7b460: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c239b28cdd2cf68a0: std::cell::RefCell<Option<Tstd_Option_fa0a2375>>,
__nm_c2e9adcd428e6089b: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c34ead392977cd968: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c42125d62ed727c68: std::cell::RefCell<Option<Tstd_Option_a250239d>>,
__nm_c46d2489927bca85c: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c55222d24c48abbd7: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
__nm_c59bf7628cedb6ed0: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c5e61563fba39bf2a: std::cell::RefCell<Option<Tstd_Option_4e85f490>>,
__nm_c60da956a0efc82e4: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c7044886b9af99aef: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c7dc352d990dca6fd: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c887a2637f52247d8: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c9ab3405b037f5aee: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c9d6c4659507f6044: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_ca54f9460455cb027: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_caaeb858ea7b6a696: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cb255a237de8ebed4: std::cell::RefCell<Option<Tstd_Option_7acb0ed7>>,
__nm_cba1e7500023b09bf: std::cell::RefCell<Option<Tstd_Option_1b021e91>>,
__nm_ccd866dc036cb2e1d: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cd3cb96dd71011a2a: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cd44806a75e8356a1: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cde4340c1c9893ec4: std::cell::RefCell<Option<Tstd_Option_3c059af0>>,
__nm_cdfb4a3cb4c6e7ac1: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cec7ff1a8d9ae5790: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_ced49dec4196176ad: std::cell::RefCell<Option<Tstd_Option_f24e2c45>>,
__nm_cfc67136ca0b3421b: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cfda856dc71d0f431: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_t0280cf22e7cc2887: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0f9b60e279381ca3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0fb710b07809f247: std::cell::RefCell<Option<Arc<String>>>,
__nm_t17f257ef7a888b42: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2553fbc59d76041a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t295c19849ef537e8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t29b55092db1e4b4d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35a775124da7c412: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t377b2a06b3850e35: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3997640d2cfc8295: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3ee8ae3ded5a9ef8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4667e13649dfb11e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4968a4c1a451d9fc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4e43e06f6fc93f63: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fedd35a5b9918c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51426dc2863367d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5ccb4b8e97be617f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t71f4453f0227ea54: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8032d2daa86a44df: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8605c56e3988a4ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8fdd342d9ccd7e56: std::cell::RefCell<Option<Arc<String>>>,
__nm_t927c616c5defc80b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95151d61bd33b1e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96f2c46d1f2c20ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta8824932f32aa1f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab74ddec6d4a4bfe: std::cell::RefCell<Option<Arc<String>>>,
__nm_tacf738d031360b07: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb318dd5d555b0fb0: std::cell::RefCell<Option<Arc<String>>>,
__nm_tccc752a99d0c5d93: std::cell::RefCell<Option<Arc<String>>>,
__nm_td90bd83ef2471fff: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdda4e01519e87e79: std::cell::RefCell<Option<Arc<String>>>,
__nm_te502e96061479931: std::cell::RefCell<Option<Arc<String>>>,
__nm_tee35c52cafe7bcd5: std::cell::RefCell<Option<Arc<String>>>,
k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_EntityRef>>>>,
k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b: std::cell::RefCell<Option<Tstd_Option_eb5e3c8e>>,
k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a: std::cell::RefCell<Option<Tstd_Option_f24e2c45>>,
k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65: std::cell::RefCell<Option<Tstd_Option_4e85f490>>,
k_strata_kernel_products_list_1dc62269_k54eb41b3: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_InstalledProduct>>>>,
k_strata_kernel_products_touched_d4ac2451_k910d0c71: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_EntityRef>>>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c034dd81fc0ce8f0a: std::cell::RefCell::new(None), __nm_c1b7b0a112be7b460: std::cell::RefCell::new(None), __nm_c239b28cdd2cf68a0: std::cell::RefCell::new(None), __nm_c2e9adcd428e6089b: std::cell::RefCell::new(None), __nm_c34ead392977cd968: std::cell::RefCell::new(None), __nm_c42125d62ed727c68: std::cell::RefCell::new(None), __nm_c46d2489927bca85c: std::cell::RefCell::new(None), __nm_c55222d24c48abbd7: std::cell::RefCell::new(None), __nm_c59bf7628cedb6ed0: std::cell::RefCell::new(None), __nm_c5e61563fba39bf2a: std::cell::RefCell::new(None), __nm_c60da956a0efc82e4: std::cell::RefCell::new(None), __nm_c7044886b9af99aef: std::cell::RefCell::new(None), __nm_c7dc352d990dca6fd: std::cell::RefCell::new(None), __nm_c887a2637f52247d8: std::cell::RefCell::new(None), __nm_c9ab3405b037f5aee: std::cell::RefCell::new(None), __nm_c9d6c4659507f6044: std::cell::RefCell::new(None), __nm_ca54f9460455cb027: std::cell::RefCell::new(None), __nm_caaeb858ea7b6a696: std::cell::RefCell::new(None), __nm_cb255a237de8ebed4: std::cell::RefCell::new(None), __nm_cba1e7500023b09bf: std::cell::RefCell::new(None), __nm_ccd866dc036cb2e1d: std::cell::RefCell::new(None), __nm_cd3cb96dd71011a2a: std::cell::RefCell::new(None), __nm_cd44806a75e8356a1: std::cell::RefCell::new(None), __nm_cde4340c1c9893ec4: std::cell::RefCell::new(None), __nm_cdfb4a3cb4c6e7ac1: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cec7ff1a8d9ae5790: std::cell::RefCell::new(None), __nm_ced49dec4196176ad: std::cell::RefCell::new(None), __nm_cfc67136ca0b3421b: std::cell::RefCell::new(None), __nm_cfda856dc71d0f431: std::cell::RefCell::new(None), __nm_t0280cf22e7cc2887: std::cell::RefCell::new(None), __nm_t0f9b60e279381ca3: std::cell::RefCell::new(None), __nm_t0fb710b07809f247: std::cell::RefCell::new(None), __nm_t17f257ef7a888b42: std::cell::RefCell::new(None), __nm_t2553fbc59d76041a: std::cell::RefCell::new(None), __nm_t295c19849ef537e8: std::cell::RefCell::new(None), __nm_t29b55092db1e4b4d: std::cell::RefCell::new(None), __nm_t35a775124da7c412: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t377b2a06b3850e35: std::cell::RefCell::new(None), __nm_t3997640d2cfc8295: std::cell::RefCell::new(None), __nm_t3ee8ae3ded5a9ef8: std::cell::RefCell::new(None), __nm_t4667e13649dfb11e: std::cell::RefCell::new(None), __nm_t4968a4c1a451d9fc: std::cell::RefCell::new(None), __nm_t4e43e06f6fc93f63: std::cell::RefCell::new(None), __nm_t4fedd35a5b9918c4: std::cell::RefCell::new(None), __nm_t51426dc2863367d8: std::cell::RefCell::new(None), __nm_t5ccb4b8e97be617f: std::cell::RefCell::new(None), __nm_t71f4453f0227ea54: std::cell::RefCell::new(None), __nm_t8032d2daa86a44df: std::cell::RefCell::new(None), __nm_t8605c56e3988a4ea: std::cell::RefCell::new(None), __nm_t8fdd342d9ccd7e56: std::cell::RefCell::new(None), __nm_t927c616c5defc80b: std::cell::RefCell::new(None), __nm_t95151d61bd33b1e6: std::cell::RefCell::new(None), __nm_t96f2c46d1f2c20ba: std::cell::RefCell::new(None), __nm_ta8824932f32aa1f1: std::cell::RefCell::new(None), __nm_tab74ddec6d4a4bfe: std::cell::RefCell::new(None), __nm_tacf738d031360b07: std::cell::RefCell::new(None), __nm_tb318dd5d555b0fb0: std::cell::RefCell::new(None), __nm_tccc752a99d0c5d93: std::cell::RefCell::new(None), __nm_td90bd83ef2471fff: std::cell::RefCell::new(None), __nm_tdda4e01519e87e79: std::cell::RefCell::new(None), __nm_te502e96061479931: std::cell::RefCell::new(None), __nm_tee35c52cafe7bcd5: std::cell::RefCell::new(None), k_strata_kernel_products_entity_14ddafbe_u_kb0e91e1e: std::cell::RefCell::new(None), k_strata_kernel_products_exists_61b212e0_u_ke22b0d0b: std::cell::RefCell::new(None), k_strata_kernel_products_ledger_limit_ref_2f7296c7_k5a9c085a: std::cell::RefCell::new(None), k_strata_kernel_products_ledger_limit_ref_2f7296c7_k9f820e65: std::cell::RefCell::new(None), k_strata_kernel_products_list_1dc62269_k54eb41b3: std::cell::RefCell::new(None), k_strata_kernel_products_touched_d4ac2451_k910d0c71: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c034dd81fc0ce8f0a() -> Tstd_Option_19a690c6 { __NM_KS.with(|k| __nm_kget(&k.__nm_c034dd81fc0ce8f0a, || Tstd_Option_19a690c6 { v: Arc::new(__nm_Tstd_Option_19a690c6::C0) })) }
#[inline]
fn __nm_c1b7b0a112be7b460() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b7b0a112be7b460, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) })) }
#[inline]
fn __nm_c239b28cdd2cf68a0() -> Tstd_Option_fa0a2375 { __NM_KS.with(|k| __nm_kget(&k.__nm_c239b28cdd2cf68a0, || Tstd_Option_fa0a2375 { v: Arc::new(__nm_Tstd_Option_fa0a2375::C0) })) }
#[inline]
fn __nm_c2e9adcd428e6089b() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c2e9adcd428e6089b, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) })) }
#[inline]
fn __nm_c34ead392977cd968() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c34ead392977cd968, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) })) }
#[inline]
fn __nm_c42125d62ed727c68() -> Tstd_Option_a250239d { __NM_KS.with(|k| __nm_kget(&k.__nm_c42125d62ed727c68, || Tstd_Option_a250239d { v: Arc::new(__nm_Tstd_Option_a250239d::C0) })) }
#[inline]
fn __nm_c46d2489927bca85c() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c46d2489927bca85c, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) })) }
#[inline]
fn __nm_c55222d24c48abbd7() -> Tstd_Option_eb5e3c8e { __NM_KS.with(|k| __nm_kget(&k.__nm_c55222d24c48abbd7, || Tstd_Option_eb5e3c8e { v: Arc::new(__nm_Tstd_Option_eb5e3c8e::C0) })) }
#[inline]
fn __nm_c59bf7628cedb6ed0() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c59bf7628cedb6ed0, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) })) }
#[inline]
fn __nm_c5e61563fba39bf2a() -> Tstd_Option_4e85f490 { __NM_KS.with(|k| __nm_kget(&k.__nm_c5e61563fba39bf2a, || Tstd_Option_4e85f490 { v: Arc::new(__nm_Tstd_Option_4e85f490::C0) })) }
#[inline]
fn __nm_c60da956a0efc82e4() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c60da956a0efc82e4, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) })) }
#[inline]
fn __nm_c7044886b9af99aef() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c7044886b9af99aef, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) })) }
#[inline]
fn __nm_c7dc352d990dca6fd() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c7dc352d990dca6fd, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) })) }
#[inline]
fn __nm_c887a2637f52247d8() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c887a2637f52247d8, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) })) }
#[inline]
fn __nm_c9ab3405b037f5aee() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c9ab3405b037f5aee, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) })) }
#[inline]
fn __nm_c9d6c4659507f6044() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c9d6c4659507f6044, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) })) }
#[inline]
fn __nm_ca54f9460455cb027() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca54f9460455cb027, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) })) }
#[inline]
fn __nm_caaeb858ea7b6a696() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_caaeb858ea7b6a696, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) })) }
#[inline]
fn __nm_cb255a237de8ebed4() -> Tstd_Option_7acb0ed7 { __NM_KS.with(|k| __nm_kget(&k.__nm_cb255a237de8ebed4, || Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) })) }
#[inline]
fn __nm_cba1e7500023b09bf() -> Tstd_Option_1b021e91 { __NM_KS.with(|k| __nm_kget(&k.__nm_cba1e7500023b09bf, || Tstd_Option_1b021e91 { v: Arc::new(__nm_Tstd_Option_1b021e91::C0) })) }
#[inline]
fn __nm_ccd866dc036cb2e1d() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ccd866dc036cb2e1d, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) })) }
#[inline]
fn __nm_cd3cb96dd71011a2a() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cd3cb96dd71011a2a, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) })) }
#[inline]
fn __nm_cd44806a75e8356a1() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cd44806a75e8356a1, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) })) }
#[inline]
fn __nm_cde4340c1c9893ec4() -> Tstd_Option_3c059af0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cde4340c1c9893ec4, || Tstd_Option_3c059af0 { v: Arc::new(__nm_Tstd_Option_3c059af0::C0) })) }
#[inline]
fn __nm_cdfb4a3cb4c6e7ac1() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cdfb4a3cb4c6e7ac1, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cec7ff1a8d9ae5790() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cec7ff1a8d9ae5790, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) })) }
#[inline]
fn __nm_ced49dec4196176ad() -> Tstd_Option_f24e2c45 { __NM_KS.with(|k| __nm_kget(&k.__nm_ced49dec4196176ad, || Tstd_Option_f24e2c45 { v: Arc::new(__nm_Tstd_Option_f24e2c45::C0) })) }
#[inline]
fn __nm_cfc67136ca0b3421b() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfc67136ca0b3421b, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) })) }
#[inline]
fn __nm_cfda856dc71d0f431() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfda856dc71d0f431, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) })) }
#[inline]
fn __nm_t0280cf22e7cc2887() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0280cf22e7cc2887, || Arc::new(String::from("segment")))) }
#[inline]
fn __nm_t0f9b60e279381ca3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0f9b60e279381ca3, || Arc::new(String::from("capability")))) }
#[inline]
fn __nm_t0fb710b07809f247() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0fb710b07809f247, || Arc::new(String::from("bundle-install")))) }
#[inline]
fn __nm_t17f257ef7a888b42() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t17f257ef7a888b42, || Arc::new(String::from("query")))) }
#[inline]
fn __nm_t2553fbc59d76041a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2553fbc59d76041a, || Arc::new(String::from("role")))) }
#[inline]
fn __nm_t295c19849ef537e8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t295c19849ef537e8, || Arc::new(String::from("mail-template")))) }
#[inline]
fn __nm_t29b55092db1e4b4d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t29b55092db1e4b4d, || Arc::new(String::from("ui-element")))) }
#[inline]
fn __nm_t35a775124da7c412() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35a775124da7c412, || Arc::new(String::from("#")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t377b2a06b3850e35() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t377b2a06b3850e35, || Arc::new(String::from("the record of the product ")))) }
#[inline]
fn __nm_t3997640d2cfc8295() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3997640d2cfc8295, || Arc::new(String::from("record product ")))) }
#[inline]
fn __nm_t3ee8ae3ded5a9ef8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3ee8ae3ded5a9ef8, || Arc::new(String::from("remove product ")))) }
#[inline]
fn __nm_t4667e13649dfb11e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4667e13649dfb11e, || Arc::new(String::from("separation")))) }
#[inline]
fn __nm_t4968a4c1a451d9fc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4968a4c1a451d9fc, || Arc::new(String::from("workflow")))) }
#[inline]
fn __nm_t4e43e06f6fc93f63() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4e43e06f6fc93f63, || Arc::new(String::from("ledger-limit")))) }
#[inline]
fn __nm_t4fedd35a5b9918c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fedd35a5b9918c4, || Arc::new(String::from("object")))) }
#[inline]
fn __nm_t51426dc2863367d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51426dc2863367d8, || Arc::new(String::from(":")))) }
#[inline]
fn __nm_t5ccb4b8e97be617f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5ccb4b8e97be617f, || Arc::new(String::from("token")))) }
#[inline]
fn __nm_t71f4453f0227ea54() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t71f4453f0227ea54, || Arc::new(String::from("automation")))) }
#[inline]
fn __nm_t8032d2daa86a44df() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8032d2daa86a44df, || Arc::new(String::from("pool:")))) }
#[inline]
fn __nm_t8605c56e3988a4ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8605c56e3988a4ea, || Arc::new(String::from("ledger-unit")))) }
#[inline]
fn __nm_t8fdd342d9ccd7e56() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8fdd342d9ccd7e56, || Arc::new(String::from("principal:")))) }
#[inline]
fn __nm_t927c616c5defc80b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t927c616c5defc80b, || Arc::new(String::from("trigger")))) }
#[inline]
fn __nm_t95151d61bd33b1e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95151d61bd33b1e6, || Arc::new(String::from("view")))) }
#[inline]
fn __nm_t96f2c46d1f2c20ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96f2c46d1f2c20ba, || Arc::new(String::from("operation")))) }
#[inline]
fn __nm_ta8824932f32aa1f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta8824932f32aa1f1, || Arc::new(String::from("policy")))) }
#[inline]
fn __nm_tab74ddec6d4a4bfe() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab74ddec6d4a4bfe, || Arc::new(String::from("__staging")))) }
#[inline]
fn __nm_tacf738d031360b07() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tacf738d031360b07, || Arc::new(String::from("notice-template")))) }
#[inline]
fn __nm_tb318dd5d555b0fb0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb318dd5d555b0fb0, || Arc::new(String::from("ledger-pool")))) }
#[inline]
fn __nm_tccc752a99d0c5d93() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tccc752a99d0c5d93, || Arc::new(String::from("the ")))) }
#[inline]
fn __nm_td90bd83ef2471fff() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td90bd83ef2471fff, || Arc::new(String::from("setting")))) }
#[inline]
fn __nm_tdda4e01519e87e79() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdda4e01519e87e79, || Arc::new(String::from("product ")))) }
#[inline]
fn __nm_te502e96061479931() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te502e96061479931, || Arc::new(String::from("hold-rule")))) }
#[inline]
fn __nm_tee35c52cafe7bcd5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tee35c52cafe7bcd5, || Arc::new(String::from("no product ")))) }

