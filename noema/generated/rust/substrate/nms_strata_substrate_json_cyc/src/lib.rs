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
use nms_strata_substrate_project::*;
use nms_strata_types_1::*;
use nms_strata_types_2::*;

#[derive(Clone)]
pub enum __nm_Tstd_Option_0c3d9270 {
C0,
C1(Tstrata_substrate_ui_Viewer),
}
#[derive(Clone)]
pub struct Tstd_Option_0c3d9270 { pub v: Arc<__nm_Tstd_Option_0c3d9270> }

impl Tstd_Option_0c3d9270 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_85a400cc {
C0,
C1(Tstrata_substrate_product_PlatformRange),
}
#[derive(Clone)]
pub struct Tstd_Option_85a400cc { pub v: Arc<__nm_Tstd_Option_85a400cc> }

impl Tstd_Option_85a400cc {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_91649729 {
C0,
C1(Tstrata_substrate_ui_Kept),
}
#[derive(Clone)]
pub struct Tstd_Option_91649729 { pub v: Arc<__nm_Tstd_Option_91649729> }

impl Tstd_Option_91649729 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_db508fe3 {
C0,
C1(Tstrata_substrate_ui_ManifestEntry),
}
#[derive(Clone)]
pub struct Tstd_Option_db508fe3 { pub v: Arc<__nm_Tstd_Option_db508fe3> }

impl Tstd_Option_db508fe3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) } }
}

#[derive(Clone)]
pub enum __nm_Tstd_Option_dd6e64c0 {
C0,
C1(Tstrata_substrate_product_InstalledRecord),
}
#[derive(Clone)]
pub struct Tstd_Option_dd6e64c0 { pub v: Arc<__nm_Tstd_Option_dd6e64c0> }

impl Tstd_Option_dd6e64c0 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_2187883f {
pub f_0: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_2187883f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_2187883f { f_0: Arc::new(Vec::new()), f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8e050a9b {
pub f_0: Big,
pub f_1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>,
}

impl Tstd_Tuple2_8e050a9b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8e050a9b { f_0: Big::default(), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_e4779fb4 {
pub f_0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>,
pub f_1: Arc<Vec<Arc<Vec<Tstrata_types_SchemaChange>>>>,
}

impl Tstd_Tuple2_e4779fb4 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_e4779fb4 { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_BundleError {
pub f_0: Tstrata_substrate_product_BundleErrorKind,
pub f_1: Arc<String>,
}

impl Tstrata_substrate_product_BundleError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_BundleError { f_0: Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) }, f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_substrate_product_BundleErrorKind {
C0,
C1,
C2,
C3,
C4,
C5,
C6,
}
#[derive(Clone)]
pub struct Tstrata_substrate_product_BundleErrorKind { pub v: Arc<__nm_Tstrata_substrate_product_BundleErrorKind> }

impl Tstrata_substrate_product_BundleErrorKind {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_InstalledRecord {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Tstd_Option_85a400cc,
pub f_3: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>,
pub f_4: Tstd_Option_dc91a3d8,
}

impl Tstrata_substrate_product_InstalledRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_InstalledRecord { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) }, f_3: Arc::new(Vec::new()), f_4: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_OwnedEntity {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
}

impl Tstrata_substrate_product_OwnedEntity {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_OwnedEntity { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_PlatformRange {
pub f_0: Arc<String>,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstrata_substrate_product_PlatformRange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_PlatformRange { f_0: Arc::new(String::new()), f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_SegmentChanges {
pub f_0: Arc<Vec<Tstd_Tuple2_f973412c>>,
pub f_1: Arc<Vec<Tstrata_types_SegmentKey>>,
}

impl Tstrata_substrate_product_SegmentChanges {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_SegmentChanges { f_0: Arc::new(Vec::new()), f_1: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_Definition {
pub f_0: Tstrata_substrate_ui_Manifest,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstrata_substrate_ui_Definition {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Definition { f_0: Tstrata_substrate_ui_Manifest { f_0: Arc::new(String::new()), f_1: 0u64, f_2: Arc::new(Vec::new()) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_Kept {
pub f_0: Tstd_Set_284063f7,
pub f_1: Tstd_Set_284063f7,
pub f_2: Tstd_Set_284063f7,
}

impl Tstrata_substrate_ui_Kept {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Kept { f_0: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_Manifest {
pub f_0: Arc<String>,
pub f_1: u64,
pub f_2: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>,
}

impl Tstrata_substrate_ui_Manifest {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Manifest { f_0: Arc::new(String::new()), f_1: 0u64, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_ManifestEntry {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Arc<String>,
pub f_3: Tstd_Option_ac72a09a,
pub f_4: Tstd_Option_ac72a09a,
pub f_5: Tstd_Option_ac72a09a,
pub f_6: Tstd_Option_ac72a09a,
pub f_7: Tstd_Option_ac72a09a,
pub f_8: Tstd_Option_fc93d43d,
}

impl Tstrata_substrate_ui_ManifestEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_ManifestEntry { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Arc::new(String::new()), f_3: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_Narrow {
pub f_0: Tstd_Option_0c3d9270,
pub f_1: Tstd_Option_91649729,
}

impl Tstrata_substrate_ui_Narrow {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Narrow { f_0: Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) }, f_1: Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_Viewer {
pub f_0: Tstrata_types_TenantState,
pub f_1: Tstrata_types_Principal,
pub f_2: u8,
pub f_3: Tstd_Option_1e1b3699,
}

impl Tstrata_substrate_ui_Viewer {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Viewer { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::new(String::new()) }, f_1: Arc::new(String::new()), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: 0u8, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) } } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_71c52d90 {
C0(Arc<Vec<Tstrata_kernel_segments_Definition>>),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_71c52d90 { pub v: Arc<__nm_Tstrata_types_Result_71c52d90> }

impl Tstrata_types_Result_71c52d90 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(Arc::new(Vec::new()))) } }
}

pub fn k_std_array_concat_e9ba1a9f_u(mut a0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut t_0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_1: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_2: u64 = 0u64;
let mut t_3: u64 = 0u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
if ((((t_2) >= (t_3)) as u8)) != 0 {
break 'l_L_4;
} else {
}
t_1 = a1[__nm_ix(t_2)].clone();
{ let __v = t_1; __nm_push("std.array.concat", &mut t_0, __v); }
t_2 = (t_2).wrapping_add(1u64);
}
return t_0;
}

pub fn k_std_array_filter_5daa710c_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> u8>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut t_0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_2: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: u8 = 0u8;
let mut r_7: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
t_0 = k_std_array_filter_5daa710c_u_k97954dab();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a1[__nm_ix(t_3)].clone();
t_6 = (&*(a0.clone()))(t_2.clone());
if (t_6) != 0 {
r_7 = { let mut __t = t_1; let __v = t_2; __nm_push("std.array.filter", &mut __t, __v); __t };
} else {
r_7 = t_1;
}
t_1 = r_7;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_std_array_filter_5daa710c_u_k97954dab__nm_init() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
return Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
}

pub fn k_std_array_filter_5daa710c_u_k97954dab() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> { __nm_konst(1543247133394875768u64, "k_std_array_filter_5daa710c_u_k97954dab", k_std_array_filter_5daa710c_u_k97954dab__nm_init) }

pub fn k_std_array_merge_d23d3c2f_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>, mut a2: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut t_6: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut t_7: Big = Big::default();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Big = Big::default();
let mut x_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut t_14: Big = Big::default();
let mut t_15: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_17: u8 = 0u8;
let mut t_18: Big = Big::default();
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_22: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_23: Big = Big::default();
let mut t_24: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_25: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>);
let mut t_26: Big = Big::default();
let mut t_27: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_28: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_29: Big = Big::default();
let mut t_30: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_31: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_36: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_41: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut r_42: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut r_43: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut r_44: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_badd(x_0.clone(), x_1.clone());
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = k_std_array_merge_d23d3c2f_u_k20954ebe();
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("std.array.merge");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = __nm_bofu((((t_6.f_1.len() as u64)) as u128));
x_12 = __nm_bsub(t_11, t_6.f_0.clone());
t_13 = __nm_ble(x_0.clone(), t_6.f_0.clone());
if (t_13) != 0 {
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_14, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_15 = a2[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_16 = { let mut __t = t_6.f_1; let __v = t_15; __nm_push("std.array.merge", &mut __t, __v); __t };
r_44 = Tstd_Tuple2_8e050a9b { f_0: t_6.f_0, f_1: t_16 };
} else {
t_17 = __nm_ble(x_1.clone(), x_12.clone());
if (t_17) != 0 {
t_18 = Big::S(1i64);
t_19 = __nm_badd(t_6.f_0.clone(), t_18);
t_20 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_20, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_21 = a1[__nm_ix(((__nm_btos(t_6.f_0)) as u64))].clone();
t_22 = { let mut __t = t_6.f_1; let __v = t_21; __nm_push("std.array.merge", &mut __t, __v); __t };
r_43 = Tstd_Tuple2_8e050a9b { f_0: t_19, f_1: t_22 };
} else {
t_23 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_23, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_24 = a2[__nm_ix(((__nm_btos(x_12.clone())) as u64))].clone();
t_25 = (&*(a0.clone()))(t_24);
t_26 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_26, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_27 = a1[__nm_ix(((__nm_btos(t_6.f_0.clone())) as u64))].clone();
t_28 = (&*(t_25))(t_27);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Ordering::C0 => {
t_29 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_29, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = a2[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_31 = { let mut __t = t_6.f_1; let __v = t_30; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_8e050a9b { f_0: t_6.f_0, f_1: t_31 };
}
__nm_Tstd_Ordering::C1 => {
t_32 = Big::S(1i64);
t_33 = __nm_badd(t_6.f_0.clone(), t_32);
t_34 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_35 = a1[__nm_ix(((__nm_btos(t_6.f_0)) as u64))].clone();
t_36 = { let mut __t = t_6.f_1; let __v = t_35; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_8e050a9b { f_0: t_33, f_1: t_36 };
}
__nm_Tstd_Ordering::C2 => {
t_37 = Big::S(1i64);
t_38 = __nm_badd(t_6.f_0.clone(), t_37);
t_39 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_39, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_40 = a1[__nm_ix(((__nm_btos(t_6.f_0)) as u64))].clone();
t_41 = { let mut __t = t_6.f_1; let __v = t_40; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_8e050a9b { f_0: t_38, f_1: t_41 };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_42;
}
r_44 = r_43;
}
t_6 = r_44;
t_8 = (t_8).wrapping_add(1u64);
}
return t_6.f_1;
}

fn k_std_array_merge_d23d3c2f_u_k20954ebe__nm_init() -> Tstd_Tuple2_8e050a9b {
let mut t_0: Big = Big::default();
let mut t_1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
return Tstd_Tuple2_8e050a9b { f_0: t_0, f_1: t_1 };
}

pub fn k_std_array_merge_d23d3c2f_u_k20954ebe() -> Tstd_Tuple2_8e050a9b { __nm_konst(2412934430096716397u64, "k_std_array_merge_d23d3c2f_u_k20954ebe", k_std_array_merge_d23d3c2f_u_k20954ebe__nm_init) }

pub fn k_std_array_sort_c01fad24_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut x_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_8: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_12: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut r_13: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_13 = a1;
} else {
t_3 = Big::S(2i64);
if (__nm_beq(t_3.clone(), Big::S(0i64))) != 0 {
__nm_fail("std.array.sort", &*{Arc::new(String::from("division by zero"))});
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_c01fad24_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = __nm_arr_slice("std.array.sort", a1, ((__nm_btos(x_4)) as u64), ((__nm_btos(t_9)) as u64));
t_12 = k_std_array_sort_c01fad24_u(a0.clone(), t_11);
r_13 = k_std_array_merge_d23d3c2f_u(a0, t_8, t_12);
}
return r_13;
}

pub fn k_strata_kernel_json_array_1e416ad6_u(mut a0: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>, mut a1: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>) -> Tstrata_types_Json {
let mut t_0: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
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

pub fn k_strata_kernel_json_str_array_24b5415f_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = 0u64;
t_2 = (a1.len() as u64);
'l_L_3: loop {
__nm_tick("strata.kernel.json.str.array");
if ((((t_1) >= (t_2)) as u8)) != 0 {
break 'l_L_3;
} else {
}
{ let __v = (&*(a0.clone()))(a1[__nm_ix(t_1)].clone()); __nm_push("strata.kernel.json.str.array", &mut t_0, __v); }
t_1 = (t_1).wrapping_add(1u64);
}
t_4 = k_strata_kernel_json_str_array_24b5415f_u_k252b1fed();
t_5 = k_strata_kernel_json_str_array_24b5415f_u_k8945dc55();
return k_strata_kernel_json_str_join_b483ab00_u(t_0, t_4, t_5);
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174(mut a0: Tstrata_substrate_product_InstalledRecord) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: Tstrata_substrate_product_PlatformRange = Tstrata_substrate_product_PlatformRange::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
let mut r_15: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Arc<String> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>);
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut x_21: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_22: u64 = 0u64;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut r_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
x_0 = k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639();
t_1 = k_strata_substrate_json_str_product_Instal_1f7d1174_kc3e7d4d8();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_str_via_633b9aef_u(t_2, a0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
x_5 = { let mut __t = x_0; let __v = t_4; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
t_6 = k_strata_substrate_json_str_product_Instal_1f7d1174_kc516d53a();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_str_via_633b9aef_u(t_7, a0.f_1);
t_9 = __nm_cat(t_6, &*{t_8});
x_10 = { let mut __t = x_5; let __v = t_9; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_85a400cc::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_85a400cc::C1(__f0) => {
v_11 = __f0;
t_12 = k_strata_substrate_json_str_product_Instal_1f7d1174_k60a969ab();
t_13 = k_strata_substrate_json_str_product_Platfo_8e2a1526(v_11);
t_14 = __nm_cat(t_12, &*{t_13});
r_15 = { let mut __t = x_10; let __v = t_14; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = k_strata_substrate_json_str_product_Instal_1f7d1174_k5777aae4();
t_18 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<String> { k_strata_substrate_json_str_product_OwnedE_54eb1dbb(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>) };
t_19 = k_strata_kernel_json_str_array_24b5415f_u(t_18, a0.f_3);
t_20 = __nm_cat(t_17, &*{t_19});
x_21 = { let mut __t = x_16; let __v = t_20; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_27 = x_21;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_22 = __f0;
t_23 = k_strata_substrate_json_str_product_Instal_1f7d1174_kc5d74bec();
t_24 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_25 = k_strata_kernel_json_str_via_557ae7ec_u(t_24, v_22);
t_26 = __nm_cat(t_23, &*{t_25});
r_27 = { let mut __t = x_21; let __v = t_26; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
t_29 = k_strata_substrate_json_str_product_Instal_1f7d1174_k5aa3b0a3();
t_30 = k_strata_substrate_json_str_product_Instal_1f7d1174_kfc23f5c3();
return k_strata_kernel_json_str_join_b483ab00_u(x_28, t_29, t_30);
}

fn k_strata_substrate_json_str_product_Instal_1f7d1174_k5777aae4__nm_init() -> Arc<String> {
return Arc::new(String::from("\"owns\":"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_k5777aae4() -> Arc<String> { __nm_konst(5570326165317790849u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_k5777aae4", k_strata_substrate_json_str_product_Instal_1f7d1174_k5777aae4__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_k5aa3b0a3__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_k5aa3b0a3() -> Arc<String> { __nm_konst(13446105027885935768u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_k5aa3b0a3", k_strata_substrate_json_str_product_Instal_1f7d1174_k5aa3b0a3__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_k60a969ab__nm_init() -> Arc<String> {
return Arc::new(String::from("\"platform\":"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_k60a969ab() -> Arc<String> { __nm_konst(17161460272353912866u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_k60a969ab", k_strata_substrate_json_str_product_Instal_1f7d1174_k60a969ab__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_kc3e7d4d8__nm_init() -> Arc<String> {
return Arc::new(String::from("\"product\":"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_kc3e7d4d8() -> Arc<String> { __nm_konst(592641622205185374u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_kc3e7d4d8", k_strata_substrate_json_str_product_Instal_1f7d1174_kc3e7d4d8__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_kc516d53a__nm_init() -> Arc<String> {
return Arc::new(String::from("\"version\":"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_kc516d53a() -> Arc<String> { __nm_konst(8597591426841191304u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_kc516d53a", k_strata_substrate_json_str_product_Instal_1f7d1174_kc516d53a__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_kc5d74bec__nm_init() -> Arc<String> {
return Arc::new(String::from("\"schema-version\":"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_kc5d74bec() -> Arc<String> { __nm_konst(17008265795340364225u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_kc5d74bec", k_strata_substrate_json_str_product_Instal_1f7d1174_kc5d74bec__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639() -> Arc<Vec<Arc<String>>> { __nm_konst(14079711681887478962u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639", k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639__nm_init) }

fn k_strata_substrate_json_str_product_Instal_1f7d1174_kfc23f5c3__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_kfc23f5c3() -> Arc<String> { __nm_konst(11343620065980761962u64, "k_strata_substrate_json_str_product_Instal_1f7d1174_kfc23f5c3", k_strata_substrate_json_str_product_Instal_1f7d1174_kfc23f5c3__nm_init) }

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut x_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut t_12: Arc<String> = Arc::new(String::new());
x_0 = k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22();
t_1 = k_strata_substrate_json_str_product_OwnedE_54eb1dbb_kb8a05b29();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_str_via_633b9aef_u(t_2, a0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
x_5 = { let mut __t = x_0; let __v = t_4; __nm_push("strata.substrate.json.str.product.OwnedEntity", &mut __t, __v); __t };
t_6 = k_strata_substrate_json_str_product_OwnedE_54eb1dbb_ke3bd4bda();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_8 = k_strata_kernel_json_str_via_633b9aef_u(t_7, a0.f_1);
t_9 = __nm_cat(t_6, &*{t_8});
x_10 = { let mut __t = x_5; let __v = t_9; __nm_push("strata.substrate.json.str.product.OwnedEntity", &mut __t, __v); __t };
t_11 = k_strata_substrate_json_str_product_OwnedE_54eb1dbb_keb5eda2b();
t_12 = k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k70199dba();
return k_strata_kernel_json_str_join_b483ab00_u(x_10, t_11, t_12);
}

fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22() -> Arc<Vec<Arc<String>>> { __nm_konst(3993872906460035527u64, "k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22", k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22__nm_init) }

fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k70199dba__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k70199dba() -> Arc<String> { __nm_konst(5353818668993334831u64, "k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k70199dba", k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k70199dba__nm_init) }

fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_kb8a05b29__nm_init() -> Arc<String> {
return Arc::new(String::from("\"kind\":"));
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_kb8a05b29() -> Arc<String> { __nm_konst(1222881723442824176u64, "k_strata_substrate_json_str_product_OwnedE_54eb1dbb_kb8a05b29", k_strata_substrate_json_str_product_OwnedE_54eb1dbb_kb8a05b29__nm_init) }

fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_ke3bd4bda__nm_init() -> Arc<String> {
return Arc::new(String::from("\"id\":"));
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_ke3bd4bda() -> Arc<String> { __nm_konst(1563385353107955717u64, "k_strata_substrate_json_str_product_OwnedE_54eb1dbb_ke3bd4bda", k_strata_substrate_json_str_product_OwnedE_54eb1dbb_ke3bd4bda__nm_init) }

fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_keb5eda2b__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_keb5eda2b() -> Arc<String> { __nm_konst(11881050781290449490u64, "k_strata_substrate_json_str_product_OwnedE_54eb1dbb_keb5eda2b", k_strata_substrate_json_str_product_OwnedE_54eb1dbb_keb5eda2b__nm_init) }

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526(mut a0: Tstrata_substrate_product_PlatformRange) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut x_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut r_11: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<String> = Arc::new(String::new());
x_0 = k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c();
t_1 = k_strata_substrate_json_str_product_Platfo_8e2a1526_k9518d159();
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_3 = k_strata_kernel_json_str_via_633b9aef_u(t_2, a0.f_0);
t_4 = __nm_cat(t_1, &*{t_3});
x_5 = { let mut __t = x_0; let __v = t_4; __nm_push("strata.substrate.json.str.product.PlatformRange", &mut __t, __v); __t };
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_5;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_6 = __f0;
t_7 = k_strata_substrate_json_str_product_Platfo_8e2a1526_k03797681();
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_str_via_633b9aef_u(t_8, v_6);
t_10 = __nm_cat(t_7, &*{t_9});
r_11 = { let mut __t = x_5; let __v = t_10; __nm_push("strata.substrate.json.str.product.PlatformRange", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
t_13 = k_strata_substrate_json_str_product_Platfo_8e2a1526_kdc0a4f6e();
t_14 = k_strata_substrate_json_str_product_Platfo_8e2a1526_k1be230b7();
return k_strata_kernel_json_str_join_b483ab00_u(x_12, t_13, t_14);
}

fn k_strata_substrate_json_str_product_Platfo_8e2a1526_k03797681__nm_init() -> Arc<String> {
return Arc::new(String::from("\"below\":"));
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526_k03797681() -> Arc<String> { __nm_konst(14325805577225564003u64, "k_strata_substrate_json_str_product_Platfo_8e2a1526_k03797681", k_strata_substrate_json_str_product_Platfo_8e2a1526_k03797681__nm_init) }

fn k_strata_substrate_json_str_product_Platfo_8e2a1526_k1be230b7__nm_init() -> Arc<String> {
return Arc::new(String::from("}"));
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526_k1be230b7() -> Arc<String> { __nm_konst(8317251844696646950u64, "k_strata_substrate_json_str_product_Platfo_8e2a1526_k1be230b7", k_strata_substrate_json_str_product_Platfo_8e2a1526_k1be230b7__nm_init) }

fn k_strata_substrate_json_str_product_Platfo_8e2a1526_k9518d159__nm_init() -> Arc<String> {
return Arc::new(String::from("\"min\":"));
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526_k9518d159() -> Arc<String> { __nm_konst(14636764362531758252u64, "k_strata_substrate_json_str_product_Platfo_8e2a1526_k9518d159", k_strata_substrate_json_str_product_Platfo_8e2a1526_k9518d159__nm_init) }

fn k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c() -> Arc<Vec<Arc<String>>> { __nm_konst(8126722808933656029u64, "k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c", k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c__nm_init) }

fn k_strata_substrate_json_str_product_Platfo_8e2a1526_kdc0a4f6e__nm_init() -> Arc<String> {
return Arc::new(String::from("{"));
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526_kdc0a4f6e() -> Arc<String> { __nm_konst(4418057028759996668u64, "k_strata_substrate_json_str_product_Platfo_8e2a1526_kdc0a4f6e", k_strata_substrate_json_str_product_Platfo_8e2a1526_kdc0a4f6e__nm_init) }

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(mut a0: Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_13: Arc<String> = Arc::new(String::new());
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<String> = Arc::new(String::new());
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_37: Arc<String> = Arc::new(String::new());
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_43: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_45: Arc<String> = Arc::new(String::new());
let mut t_46: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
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

pub fn k_strata_substrate_product_BundleError_inv_c219b889(mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_0: Tstrata_substrate_product_BundleErrorKind = Tstrata_substrate_product_BundleErrorKind::__nm_zero();
t_0 = k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea();
return Tstrata_substrate_product_BundleError { f_0: t_0, f_1: a0 };
}

fn k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea__nm_init() -> Tstrata_substrate_product_BundleErrorKind {
return Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) };
}

pub fn k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea() -> Tstrata_substrate_product_BundleErrorKind { __nm_konst(16529950837168167844u64, "k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea", k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea__nm_init) }

pub fn k_strata_substrate_product_InstalledRecord_0a21f865(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String> = Arc::new(String::new());
t_0 = k_strata_substrate_json_str_product_Instal_1f7d1174(a0);
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_0)) };
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_dd6e64c0 {
let mut t_0: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_1: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_2: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
let mut v_3: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut v_5: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut t_6: Tstrata_substrate_product_PlatformRange = Tstrata_substrate_product_PlatformRange::__nm_zero();
let mut r_7: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut t_16: Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> Tstrata_substrate_product_OwnedEntity { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity>);
let mut t_17: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_18: u64 = 0u64;
let mut t_19: u64 = 0u64;
let mut v_21: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut r_22: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_23: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_24: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_25: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_26: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_1 = __f0;
t_2 = k_strata_kernel_products_get_a404526c_u(a0, v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a250239d::C0 => {
r_24 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788();
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
v_3 = __f0;
t_4 = v_3.f_0.f_0;
{ let __nm_s = v_3.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eecd993a::C0 => {
r_7 = k_strata_substrate_product_InstalledRecord_3a26176f_u_kde7aa481();
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
v_5 = __f0;
t_6 = Tstrata_substrate_product_PlatformRange { f_0: v_5.f_0, f_1: v_5.f_1 };
r_7 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C1(t_6)) };
}
_ => {
__nm_trap();
}
}
}
t_16 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Tstrata_substrate_product_OwnedEntity { k_strata_substrate_product_InstalledRecord_3a26176f_u_l_8(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity>) };
t_17 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
t_18 = 0u64;
t_19 = (v_3.f_3.len() as u64);
'l_L_20: loop {
__nm_tick("strata.substrate.product.InstalledRecord.of");
if ((((t_18) >= (t_19)) as u8)) != 0 {
break 'l_L_20;
} else {
}
{ let __v = (&*(t_16.clone()))(v_3.f_3[__nm_ix(t_18)].clone()); __nm_push("strata.substrate.product.InstalledRecord.of", &mut t_17, __v); }
t_18 = (t_18).wrapping_add(1u64);
}
{ let __nm_s = v_3.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_5fb31810::C0 => {
r_22 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k8bdb4d2b();
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_21 = __f0;
r_22 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(v_21.f_0)) };
}
_ => {
__nm_trap();
}
}
}
t_23 = Tstrata_substrate_product_InstalledRecord { f_0: t_4, f_1: v_3.f_1, f_2: r_7, f_3: t_17, f_4: r_22 };
r_24 = Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_24;
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_25 = __f0;
r_26 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788();
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

fn k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e() -> Arc<String> { __nm_konst(10142278284714769210u64, "k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e", k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e__nm_init) }

fn k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788__nm_init() -> Tstd_Option_dd6e64c0 {
return Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) };
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788() -> Tstd_Option_dd6e64c0 { __nm_konst(6249718949615727924u64, "k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788", k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788__nm_init) }

fn k_strata_substrate_product_InstalledRecord_3a26176f_u_k8bdb4d2b__nm_init() -> Tstd_Option_dc91a3d8 {
return Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u_k8bdb4d2b() -> Tstd_Option_dc91a3d8 { __nm_konst(17693501101830873275u64, "k_strata_substrate_product_InstalledRecord_3a26176f_u_k8bdb4d2b", k_strata_substrate_product_InstalledRecord_3a26176f_u_k8bdb4d2b__nm_init) }

fn k_strata_substrate_product_InstalledRecord_3a26176f_u_kde7aa481__nm_init() -> Tstd_Option_85a400cc {
return Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u_kde7aa481() -> Tstd_Option_85a400cc { __nm_konst(16052845878149019837u64, "k_strata_substrate_product_InstalledRecord_3a26176f_u_kde7aa481", k_strata_substrate_product_InstalledRecord_3a26176f_u_kde7aa481__nm_init) }

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u_l_8(mut a0: Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity {
let mut t_9: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_10: u8 = 0u8;
let mut v_11: Arc<String> = Arc::new(String::new());
let mut v_12: Arc<String> = Arc::new(String::new());
let mut v_13: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_15: Arc<String> = Arc::new(String::new());
t_9 = k_strata_kernel_json_types_EntityKind_855dc9bb(a0.f_0);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_15 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_10 = __f0;
r_15 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e();
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_11 = __f0;
r_15 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e();
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_12 = __f0;
r_15 = v_12;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_13 = __f0;
r_15 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_14 = __f0;
r_15 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e();
}
_ => {
__nm_trap();
}
}
}
return Tstrata_substrate_product_OwnedEntity { f_0: r_15, f_1: a0.f_1 };
}

pub fn k_strata_substrate_product_InstalledRecord_a063514f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> {
let mut t_0: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_substrate_product_InstalledRecord>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_substrate_product_InstalledRecord>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<String> = Arc::new(String::new());
let mut t_8: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_9: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_10: Arc<Vec<Tstrata_substrate_product_InstalledRecord>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_products_list_1dc62269(a0.clone());
t_1 = k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.product.InstalledRecord.all");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
t_7 = t_3.f_0.f_0;
t_8 = k_strata_substrate_product_InstalledRecord_3a26176f_u(a0.clone(), t_7);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_10 = t_2;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_9 = __f0;
r_10 = { let mut __t = t_2; let __v = v_9; __nm_push("strata.substrate.product.InstalledRecord.all", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_10;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

fn k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e__nm_init() -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> {
return Arc::new(Vec::<Tstrata_substrate_product_InstalledRecord>::new());
}

pub fn k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e() -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> { __nm_konst(17603186027983830815u64, "k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e", k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e__nm_init) }

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_d7f4570e {
let mut t_0: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut t_1: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut t_2: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_7: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut v_8: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_9: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut v_12: Arc<String> = Arc::new(String::new());
let mut r_13: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut v_14: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_15: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_16: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut v_17: Tstrata_substrate_product_PlatformRange = Tstrata_substrate_product_PlatformRange::__nm_zero();
let mut t_18: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut r_19: Tstd_Option_eecd993a = Tstd_Option_eecd993a::__nm_zero();
let mut v_20: u64 = 0u64;
let mut t_21: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut r_22: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut t_23: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut t_26: Arc<String> = Arc::new(String::new());
let mut t_27: Arc<String> = Arc::new(String::new());
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Arc<String> = Arc::new(String::new());
let mut t_31: Arc<String> = Arc::new(String::new());
let mut r_32: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_33: Arc<String> = Arc::new(String::new());
let mut r_34: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
t_0 = k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_3.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.product.InstalledRecord.to_kernel");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_3[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_815ecb07::C0(__f0) => {
v_6 = __f0;
t_7 = k_strata_substrate_product_OwnedEntity_ent_eacc170a(t_2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fbb5621c::C0(__f0) => {
v_8 = __f0;
t_9 = { let mut __t = v_6; let __v = v_8; __nm_push("strata.substrate.product.InstalledRecord.to_kernel", &mut __t, __v); __t };
r_11 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C0(t_9)) };
}
__nm_Tstrata_types_Result_fbb5621c::C1(__f0) => {
v_10 = __f0;
r_11 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C1(v_10)) };
}
_ => {
__nm_trap();
}
}
}
r_13 = r_11;
}
__nm_Tstrata_types_Result_815ecb07::C1(__f0) => {
v_12 = __f0;
r_13 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_815ecb07::C0(__f0) => {
v_14 = __f0;
t_15 = k_strata_kernel_model_ProductId_new_fad5771e(a0.f_0.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_16 = __f0;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_85a400cc::C0 => {
r_19 = k_strata_substrate_product_InstalledRecord_b5b3db08_k0f84076c();
}
__nm_Tstd_Option_85a400cc::C1(__f0) => {
v_17 = __f0;
t_18 = Tstrata_types_PlatformCompat { f_0: v_17.f_0, f_1: v_17.f_1 };
r_19 = Tstd_Option_eecd993a { v: Arc::new(__nm_Tstd_Option_eecd993a::C1(t_18)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_22 = k_strata_substrate_product_InstalledRecord_b5b3db08_kb55cb24d();
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_20 = __f0;
t_21 = Tstrata_types_SchemaVersion { f_0: v_20 };
r_22 = Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C1(t_21)) };
}
_ => {
__nm_trap();
}
}
}
t_23 = Tstrata_types_InstalledProduct { f_0: v_16, f_1: a0.f_1, f_2: r_19, f_3: v_14, f_4: r_22 };
r_32 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C0(t_23)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_24 = __f0;
t_25 = k_strata_substrate_product_InstalledRecord_b5b3db08_kcfac8c02();
t_26 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_27 = __nm_cat(t_25, &*{t_26});
t_28 = k_strata_substrate_product_InstalledRecord_b5b3db08_kfdddf41e();
t_29 = __nm_cat(t_27, &*{t_28});
t_30 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_24);
t_31 = __nm_cat(t_29, &*{t_30});
r_32 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_32;
}
__nm_Tstrata_types_Result_815ecb07::C1(__f0) => {
v_33 = __f0;
r_34 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C1(v_33)) };
}
_ => {
__nm_trap();
}
}
}
return r_34;
}

fn k_strata_substrate_product_InstalledRecord_b5b3db08_k0f84076c__nm_init() -> Tstd_Option_eecd993a {
return Tstd_Option_eecd993a { v: Arc::new(__nm_Tstd_Option_eecd993a::C0) };
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08_k0f84076c() -> Tstd_Option_eecd993a { __nm_konst(3639767203176479292u64, "k_strata_substrate_product_InstalledRecord_b5b3db08_k0f84076c", k_strata_substrate_product_InstalledRecord_b5b3db08_k0f84076c__nm_init) }

fn k_strata_substrate_product_InstalledRecord_b5b3db08_kb55cb24d__nm_init() -> Tstd_Option_5fb31810 {
return Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) };
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08_kb55cb24d() -> Tstd_Option_5fb31810 { __nm_konst(15628638625194671538u64, "k_strata_substrate_product_InstalledRecord_b5b3db08_kb55cb24d", k_strata_substrate_product_InstalledRecord_b5b3db08_kb55cb24d__nm_init) }

fn k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa__nm_init() -> Tstrata_types_Result_815ecb07 {
let mut t_0: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_types_EntityRef>::new());
return Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C0(t_0)) };
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa() -> Tstrata_types_Result_815ecb07 { __nm_konst(11764825729640042227u64, "k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa", k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa__nm_init) }

fn k_strata_substrate_product_InstalledRecord_b5b3db08_kcfac8c02__nm_init() -> Arc<String> {
return Arc::new(String::from("product "));
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08_kcfac8c02() -> Arc<String> { __nm_konst(7649500360288917109u64, "k_strata_substrate_product_InstalledRecord_b5b3db08_kcfac8c02", k_strata_substrate_product_InstalledRecord_b5b3db08_kcfac8c02__nm_init) }

fn k_strata_substrate_product_InstalledRecord_b5b3db08_kfdddf41e__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08_kfdddf41e() -> Arc<String> { __nm_konst(5468940416157629789u64, "k_strata_substrate_product_InstalledRecord_b5b3db08_kfdddf41e", k_strata_substrate_product_InstalledRecord_b5b3db08_kfdddf41e__nm_init) }

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_3: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_7: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_11: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_12: Arc<String> = Arc::new(String::new());
let mut t_13: u8 = 0u8;
let mut t_14: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_15: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: u8 = 0u8;
let mut t_18: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_19: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_23: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_27: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_28: Arc<String> = Arc::new(String::new());
let mut t_29: u8 = 0u8;
let mut t_30: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_31: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_32: Arc<String> = Arc::new(String::new());
let mut t_33: u8 = 0u8;
let mut t_34: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_35: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: u8 = 0u8;
let mut t_38: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_39: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_43: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_44: Arc<String> = Arc::new(String::new());
let mut t_45: u8 = 0u8;
let mut t_46: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_47: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_48: Arc<String> = Arc::new(String::new());
let mut t_49: u8 = 0u8;
let mut t_50: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_51: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: u8 = 0u8;
let mut t_54: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_55: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_56: Arc<String> = Arc::new(String::new());
let mut t_57: u8 = 0u8;
let mut t_58: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_59: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_60: Arc<String> = Arc::new(String::new());
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_63: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: u8 = 0u8;
let mut t_66: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_67: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_68: Arc<String> = Arc::new(String::new());
let mut t_69: u8 = 0u8;
let mut t_70: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_71: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_72: Arc<String> = Arc::new(String::new());
let mut t_73: u8 = 0u8;
let mut t_74: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_75: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_76: Arc<String> = Arc::new(String::new());
let mut t_77: u8 = 0u8;
let mut t_78: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_79: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_80: Arc<String> = Arc::new(String::new());
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_83: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_84: Arc<String> = Arc::new(String::new());
let mut t_85: Arc<String> = Arc::new(String::new());
let mut t_86: Arc<String> = Arc::new(String::new());
let mut r_87: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_88: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_89: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_90: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_91: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_92: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_93: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_94: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_95: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_96: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_97: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_98: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_99: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_100: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_101: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_102: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_103: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_104: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_105: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_106: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_107: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
t_0 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd315b667();
t_1 = __nm_seq(&*{a0.f_0.clone()}, &*{t_0});
if (t_1) != 0 {
t_2 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb49e6758();
t_3 = Tstrata_types_EntityRef { f_0: t_2, f_1: a0.f_1 };
r_107 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_3)) };
} else {
t_4 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k609f33f7();
t_5 = __nm_seq(&*{a0.f_0.clone()}, &*{t_4});
if (t_5) != 0 {
t_6 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k74df1d99();
t_7 = Tstrata_types_EntityRef { f_0: t_6, f_1: a0.f_1 };
r_106 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_7)) };
} else {
t_8 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kce201ed3();
t_9 = __nm_seq(&*{a0.f_0.clone()}, &*{t_8});
if (t_9) != 0 {
t_10 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4f18db6d();
t_11 = Tstrata_types_EntityRef { f_0: t_10, f_1: a0.f_1 };
r_105 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_11)) };
} else {
t_12 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k22d2a79d();
t_13 = __nm_seq(&*{a0.f_0.clone()}, &*{t_12});
if (t_13) != 0 {
t_14 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kccf39d25();
t_15 = Tstrata_types_EntityRef { f_0: t_14, f_1: a0.f_1 };
r_104 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_15)) };
} else {
t_16 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5a560dce();
t_17 = __nm_seq(&*{a0.f_0.clone()}, &*{t_16});
if (t_17) != 0 {
t_18 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3eeed5b5();
t_19 = Tstrata_types_EntityRef { f_0: t_18, f_1: a0.f_1 };
r_103 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_19)) };
} else {
t_20 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kf334e054();
t_21 = __nm_seq(&*{a0.f_0.clone()}, &*{t_20});
if (t_21) != 0 {
t_22 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k00073665();
t_23 = Tstrata_types_EntityRef { f_0: t_22, f_1: a0.f_1 };
r_102 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_23)) };
} else {
t_24 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k298628a7();
t_25 = __nm_seq(&*{a0.f_0.clone()}, &*{t_24});
if (t_25) != 0 {
t_26 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ka4e8fb05();
t_27 = Tstrata_types_EntityRef { f_0: t_26, f_1: a0.f_1 };
r_101 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_27)) };
} else {
t_28 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd9815dc6();
t_29 = __nm_seq(&*{a0.f_0.clone()}, &*{t_28});
if (t_29) != 0 {
t_30 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8f08e4ea();
t_31 = Tstrata_types_EntityRef { f_0: t_30, f_1: a0.f_1 };
r_100 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_31)) };
} else {
t_32 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k742d22a1();
t_33 = __nm_seq(&*{a0.f_0.clone()}, &*{t_32});
if (t_33) != 0 {
t_34 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k668cd59b();
t_35 = Tstrata_types_EntityRef { f_0: t_34, f_1: a0.f_1 };
r_99 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_35)) };
} else {
t_36 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k6f45a13e();
t_37 = __nm_seq(&*{a0.f_0.clone()}, &*{t_36});
if (t_37) != 0 {
t_38 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k07f46473();
t_39 = Tstrata_types_EntityRef { f_0: t_38, f_1: a0.f_1 };
r_98 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_39)) };
} else {
t_40 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kfe5e18ea();
t_41 = __nm_seq(&*{a0.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
t_42 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kca3f6a17();
t_43 = Tstrata_types_EntityRef { f_0: t_42, f_1: a0.f_1 };
r_97 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_43)) };
} else {
t_44 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k45edc8b3();
t_45 = __nm_seq(&*{a0.f_0.clone()}, &*{t_44});
if (t_45) != 0 {
t_46 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k944fd7d8();
t_47 = Tstrata_types_EntityRef { f_0: t_46, f_1: a0.f_1 };
r_96 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_47)) };
} else {
t_48 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8a40fcbf();
t_49 = __nm_seq(&*{a0.f_0.clone()}, &*{t_48});
if (t_49) != 0 {
t_50 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke1b8c3fd();
t_51 = Tstrata_types_EntityRef { f_0: t_50, f_1: a0.f_1 };
r_95 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_51)) };
} else {
t_52 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2857d925();
t_53 = __nm_seq(&*{a0.f_0.clone()}, &*{t_52});
if (t_53) != 0 {
t_54 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kab03063a();
t_55 = Tstrata_types_EntityRef { f_0: t_54, f_1: a0.f_1 };
r_94 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_55)) };
} else {
t_56 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kff60dfd4();
t_57 = __nm_seq(&*{a0.f_0.clone()}, &*{t_56});
if (t_57) != 0 {
t_58 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k7044795d();
t_59 = Tstrata_types_EntityRef { f_0: t_58, f_1: a0.f_1 };
r_93 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_59)) };
} else {
t_60 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3d690e1b();
t_61 = __nm_seq(&*{a0.f_0.clone()}, &*{t_60});
if (t_61) != 0 {
t_62 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k08818dc0();
t_63 = Tstrata_types_EntityRef { f_0: t_62, f_1: a0.f_1 };
r_92 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_63)) };
} else {
t_64 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1841f943();
t_65 = __nm_seq(&*{a0.f_0.clone()}, &*{t_64});
if (t_65) != 0 {
t_66 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb0a070e5();
t_67 = Tstrata_types_EntityRef { f_0: t_66, f_1: a0.f_1 };
r_91 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_67)) };
} else {
t_68 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k920d69d2();
t_69 = __nm_seq(&*{a0.f_0.clone()}, &*{t_68});
if (t_69) != 0 {
t_70 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k0f24affb();
t_71 = Tstrata_types_EntityRef { f_0: t_70, f_1: a0.f_1 };
r_90 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_71)) };
} else {
t_72 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4a9fe59c();
t_73 = __nm_seq(&*{a0.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
t_74 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2752d3a7();
t_75 = Tstrata_types_EntityRef { f_0: t_74, f_1: a0.f_1 };
r_89 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_75)) };
} else {
t_76 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5c928734();
t_77 = __nm_seq(&*{a0.f_0.clone()}, &*{t_76});
if (t_77) != 0 {
t_78 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke8b7f356();
t_79 = Tstrata_types_EntityRef { f_0: t_78, f_1: a0.f_1 };
r_88 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_79)) };
} else {
t_80 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke6d35520();
t_81 = __nm_seq(&*{a0.f_0.clone()}, &*{t_80});
if (t_81) != 0 {
t_82 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1ab14726();
t_83 = Tstrata_types_EntityRef { f_0: t_82, f_1: a0.f_1 };
r_87 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_83)) };
} else {
t_84 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_85 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb2be7fcc();
t_86 = __nm_cat(t_84, &*{t_85});
r_87 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C1(t_86)) };
}
r_88 = r_87;
}
r_89 = r_88;
}
r_90 = r_89;
}
r_91 = r_90;
}
r_92 = r_91;
}
r_93 = r_92;
}
r_94 = r_93;
}
r_95 = r_94;
}
r_96 = r_95;
}
r_97 = r_96;
}
r_98 = r_97;
}
r_99 = r_98;
}
r_100 = r_99;
}
r_101 = r_100;
}
r_102 = r_101;
}
r_103 = r_102;
}
r_104 = r_103;
}
r_105 = r_104;
}
r_106 = r_105;
}
r_107 = r_106;
}
return r_107;
}

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k00073665__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k00073665() -> Tstrata_types_EntityKind { __nm_konst(9682092939687358018u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k00073665", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k00073665__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k07f46473__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k07f46473() -> Tstrata_types_EntityKind { __nm_konst(3702348541261140343u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k07f46473", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k07f46473__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k08818dc0__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k08818dc0() -> Tstrata_types_EntityKind { __nm_konst(79671600961444326u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k08818dc0", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k08818dc0__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k0f24affb__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k0f24affb() -> Tstrata_types_EntityKind { __nm_konst(9468659467976893629u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k0f24affb", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k0f24affb__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1841f943__nm_init() -> Arc<String> {
return Arc::new(String::from("automation"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1841f943() -> Arc<String> { __nm_konst(2780505998794945724u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1841f943", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1841f943__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1ab14726__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1ab14726() -> Tstrata_types_EntityKind { __nm_konst(18418511823046101222u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1ab14726", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1ab14726__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k22d2a79d__nm_init() -> Arc<String> {
return Arc::new(String::from("policy"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k22d2a79d() -> Arc<String> { __nm_konst(3923995223578703288u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k22d2a79d", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k22d2a79d__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2752d3a7__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2752d3a7() -> Tstrata_types_EntityKind { __nm_konst(17788817533364394297u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2752d3a7", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2752d3a7__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2857d925__nm_init() -> Arc<String> {
return Arc::new(String::from("notice-template"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2857d925() -> Arc<String> { __nm_konst(8233238738131141607u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2857d925", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2857d925__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k298628a7__nm_init() -> Arc<String> {
return Arc::new(String::from("view"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k298628a7() -> Arc<String> { __nm_konst(1101959073179746289u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k298628a7", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k298628a7__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3d690e1b__nm_init() -> Arc<String> {
return Arc::new(String::from("trigger"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3d690e1b() -> Arc<String> { __nm_konst(4508480775315318223u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3d690e1b", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3d690e1b__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3eeed5b5__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3eeed5b5() -> Tstrata_types_EntityKind { __nm_konst(13296181538148088701u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3eeed5b5", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3eeed5b5__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k45edc8b3__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-limit"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k45edc8b3() -> Arc<String> { __nm_konst(42800747544054909u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k45edc8b3", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k45edc8b3__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4a9fe59c__nm_init() -> Arc<String> {
return Arc::new(String::from("ui-element"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4a9fe59c() -> Arc<String> { __nm_konst(6939152849707942455u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4a9fe59c", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4a9fe59c__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4f18db6d__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4f18db6d() -> Tstrata_types_EntityKind { __nm_konst(9901303528499205289u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4f18db6d", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4f18db6d__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5a560dce__nm_init() -> Arc<String> {
return Arc::new(String::from("workflow"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5a560dce() -> Arc<String> { __nm_konst(4311190280802968600u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5a560dce", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5a560dce__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5c928734__nm_init() -> Arc<String> {
return Arc::new(String::from("hold-rule"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5c928734() -> Arc<String> { __nm_konst(9427082784229892339u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5c928734", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5c928734__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k609f33f7__nm_init() -> Arc<String> {
return Arc::new(String::from("role"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k609f33f7() -> Arc<String> { __nm_konst(5723507348745210109u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k609f33f7", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k609f33f7__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k668cd59b__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k668cd59b() -> Tstrata_types_EntityKind { __nm_konst(6803549548354138211u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k668cd59b", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k668cd59b__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k6f45a13e__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-unit"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k6f45a13e() -> Arc<String> { __nm_konst(2304658311858124294u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k6f45a13e", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k6f45a13e__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k7044795d__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k7044795d() -> Tstrata_types_EntityKind { __nm_konst(16284552140848985712u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k7044795d", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k7044795d__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k742d22a1__nm_init() -> Arc<String> {
return Arc::new(String::from("setting"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k742d22a1() -> Arc<String> { __nm_konst(3255873350987679744u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k742d22a1", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k742d22a1__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k74df1d99__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k74df1d99() -> Tstrata_types_EntityKind { __nm_konst(14402328485453242533u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k74df1d99", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k74df1d99__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8a40fcbf__nm_init() -> Arc<String> {
return Arc::new(String::from("mail-template"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8a40fcbf() -> Arc<String> { __nm_konst(18077611142542436150u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8a40fcbf", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8a40fcbf__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8f08e4ea__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C7) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8f08e4ea() -> Tstrata_types_EntityKind { __nm_konst(9456495648566857158u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8f08e4ea", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8f08e4ea__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k920d69d2__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k920d69d2() -> Arc<String> { __nm_konst(6984742461590671102u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k920d69d2", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k920d69d2__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k944fd7d8__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_k944fd7d8() -> Tstrata_types_EntityKind { __nm_konst(6681117262979273333u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_k944fd7d8", k_strata_substrate_product_OwnedEntity_ent_eacc170a_k944fd7d8__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ka4e8fb05__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ka4e8fb05() -> Tstrata_types_EntityKind { __nm_konst(9846996231055056036u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_ka4e8fb05", k_strata_substrate_product_OwnedEntity_ent_eacc170a_ka4e8fb05__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kab03063a__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kab03063a() -> Tstrata_types_EntityKind { __nm_konst(13683787904371706564u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kab03063a", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kab03063a__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb0a070e5__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb0a070e5() -> Tstrata_types_EntityKind { __nm_konst(1294309277634192706u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb0a070e5", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb0a070e5__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb2be7fcc__nm_init() -> Arc<String> {
return Arc::new(String::from(" is not a kind of entity"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb2be7fcc() -> Arc<String> { __nm_konst(13786649567565682008u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb2be7fcc", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb2be7fcc__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb49e6758__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb49e6758() -> Tstrata_types_EntityKind { __nm_konst(15711044868036197187u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb49e6758", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb49e6758__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kca3f6a17__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kca3f6a17() -> Tstrata_types_EntityKind { __nm_konst(10031382092919294846u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kca3f6a17", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kca3f6a17__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kccf39d25__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kccf39d25() -> Tstrata_types_EntityKind { __nm_konst(5657975640053635963u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kccf39d25", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kccf39d25__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kce201ed3__nm_init() -> Arc<String> {
return Arc::new(String::from("capability"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kce201ed3() -> Arc<String> { __nm_konst(16695581435346942508u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kce201ed3", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kce201ed3__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd315b667__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd315b667() -> Arc<String> { __nm_konst(8850777947337904055u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd315b667", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd315b667__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd9815dc6__nm_init() -> Arc<String> {
return Arc::new(String::from("segment"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd9815dc6() -> Arc<String> { __nm_konst(13668370300238650937u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd9815dc6", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd9815dc6__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke1b8c3fd__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke1b8c3fd() -> Tstrata_types_EntityKind { __nm_konst(2382537549479278113u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke1b8c3fd", k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke1b8c3fd__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke6d35520__nm_init() -> Arc<String> {
return Arc::new(String::from("separation"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke6d35520() -> Arc<String> { __nm_konst(9667469179345269873u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke6d35520", k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke6d35520__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke8b7f356__nm_init() -> Tstrata_types_EntityKind {
return Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) };
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke8b7f356() -> Tstrata_types_EntityKind { __nm_konst(14455852831336732601u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke8b7f356", k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke8b7f356__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kf334e054__nm_init() -> Arc<String> {
return Arc::new(String::from("query"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kf334e054() -> Arc<String> { __nm_konst(1116134799851698522u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kf334e054", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kf334e054__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kfe5e18ea__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-pool"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kfe5e18ea() -> Arc<String> { __nm_konst(11992663246334522851u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kfe5e18ea", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kfe5e18ea__nm_init) }

fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kff60dfd4__nm_init() -> Arc<String> {
return Arc::new(String::from("token"));
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_kff60dfd4() -> Arc<String> { __nm_konst(1483205049796200789u64, "k_strata_substrate_product_OwnedEntity_ent_eacc170a_kff60dfd4", k_strata_substrate_product_OwnedEntity_ent_eacc170a_kff60dfd4__nm_init) }

pub fn k_strata_substrate_product_SegmentChanges__1df6d540(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<Vec<Tstrata_types_SegmentId>> { k_strata_substrate_product_SegmentChanges__1df6d540_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>>) };
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_4: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>);
let mut t_5: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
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

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_u(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_2: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>);
let mut t_3: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
t_2 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_substrate_product_SegmentChanges__1df6d540_u_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
t_3 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_4 = 0u64;
t_5 = (a0.f_1.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.product.SegmentChanges.removals");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
{ let __v = (&*(t_2.clone()))(a0.f_1[__nm_ix(t_4)].clone()); __nm_push("strata.substrate.product.SegmentChanges.removals", &mut t_3, __v); }
t_4 = (t_4).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_u_l_0(mut cp_1: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_1, a0);
}

pub fn k_strata_substrate_product_SegmentChanges__5337e0f4(mut a0: Tstrata_substrate_product_SegmentChanges) -> u8 {
let mut t_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut r_5: u8 = 0u8;
t_0 = __nm_bofu(((({a0.f_0}.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
t_3 = __nm_bofu(((({a0.f_1}.len() as u64)) as u128));
t_4 = Big::S(0i64);
r_5 = __nm_beq(t_3, t_4);
} else {
r_5 = 0u8;
}
return r_5;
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
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
return Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_0)) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe() -> Tstrata_types_Result_71c52d90 { __nm_konst(6308720093709772056u64, "k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe", k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe__nm_init) }

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
let mut t_2: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_3: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_4: Tstd_Tuple2_f973412c = Tstd_Tuple2_f973412c::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut t_9: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_10: u8 = 0u8;
let mut r_11: u8 = 0u8;
let mut x_12: u8 = 0u8;
let mut t_13: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_14: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_15: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut t_16: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut v_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_25: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut v_26: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_27: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
t_2 = k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe();
t_3 = t_2;
t_5 = 0u64;
t_6 = (cp_1.f_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.product.SegmentChanges.definitions");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = cp_1.f_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_71c52d90::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_4.f_1.f_5.clone();
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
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
v_15 = __f0;
t_16 = { let mut __t = v_8; let __v = v_15; __nm_push("strata.substrate.product.SegmentChanges.definitions", &mut __t, __v); __t };
r_25 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_16)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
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
v_26 = __f0.clone();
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

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
let mut t_0: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_1: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_2: Tstd_Tuple2_f973412c = Tstd_Tuple2_f973412c::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut v_6: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut t_7: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_8: u8 = 0u8;
let mut r_9: u8 = 0u8;
let mut x_10: u8 = 0u8;
let mut t_11: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_12: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_13: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut v_15: Arc<String> = Arc::new(String::new());
let mut t_16: Arc<String> = Arc::new(String::new());
let mut t_17: Arc<String> = Arc::new(String::new());
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_19: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_23: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut v_24: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_25: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
t_0 = k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.product.SegmentChanges.definitions");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_71c52d90::C0(__f0) => {
v_6 = __f0.clone();
t_7 = t_2.f_1.f_5.clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_8 = __f0;
r_9 = v_8;
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
t_11 = t_2.f_1.f_4.clone();
t_12 = k_strata_kernel_segments_from_decl_aa20516d_u(a1.clone(), t_2.f_0.clone(), t_2.f_1, t_11, x_10);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c4b92de2::C0(__f0) => {
v_13 = __f0;
t_14 = { let mut __t = v_6; let __v = v_13; __nm_push("strata.substrate.product.SegmentChanges.definitions", &mut __t, __v); __t };
r_23 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_14)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
v_15 = __f0;
t_16 = k_strata_substrate_product_SegmentChanges__e45e6091_u_k5f82d621();
t_17 = t_2.f_0.f_0;
t_18 = __nm_cat(t_16, &*{t_17});
t_19 = k_strata_substrate_product_SegmentChanges__e45e6091_u_kfcf76aea();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = __nm_cat(t_20, &*{v_15});
t_22 = k_strata_substrate_product_BundleError_inv_c219b889(t_21);
r_23 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C1(t_22)) };
}
_ => {
__nm_trap();
}
}
}
r_25 = r_23;
}
__nm_Tstrata_types_Result_71c52d90::C1(__f0) => {
v_24 = __f0.clone();
r_25 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_25;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64__nm_init() -> Tstrata_types_Result_71c52d90 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
return Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_0)) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64() -> Tstrata_types_Result_71c52d90 { __nm_konst(17217095937416974712u64, "k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64", k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64__nm_init) }

fn k_strata_substrate_product_SegmentChanges__e45e6091_u_k5f82d621__nm_init() -> Arc<String> {
return Arc::new(String::from("the segment \""));
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u_k5f82d621() -> Arc<String> { __nm_konst(7227330819930487814u64, "k_strata_substrate_product_SegmentChanges__e45e6091_u_k5f82d621", k_strata_substrate_product_SegmentChanges__e45e6091_u_k5f82d621__nm_init) }

fn k_strata_substrate_product_SegmentChanges__e45e6091_u_kfcf76aea__nm_init() -> Arc<String> {
return Arc::new(String::from("\": "));
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u_kfcf76aea() -> Arc<String> { __nm_konst(11566788380004891653u64, "k_strata_substrate_product_SegmentChanges__e45e6091_u_kfcf76aea", k_strata_substrate_product_SegmentChanges__e45e6091_u_kfcf76aea__nm_init) }

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0(mut a0: Tstrata_substrate_ui_Manifest) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_db508fe3 { k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3>) };
}

fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54__nm_init() -> Tstd_Option_db508fe3 {
return Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54() -> Tstd_Option_db508fe3 { __nm_konst(17476516752304512354u64, "k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54", k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54__nm_init) }

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(mut cp_1: Tstrata_substrate_ui_Manifest, mut a0: Arc<String>) -> Tstd_Option_db508fe3 {
let mut t_2: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_3: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_4: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut v_10: Arc<String> = Arc::new(String::new());
let mut r_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut r_13: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut v_14: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut r_15: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
t_2 = k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_ka1bf2d54();
t_3 = t_2;
t_5 = 0u64;
t_6 = (cp_1.f_2.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.ui.Manifest.screen_of_view");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = cp_1.f_2[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db508fe3::C0 => {
t_8 = k_strata_substrate_ui_SCREEN_PART_c8bc6f79(0u8);
t_9 = __nm_seq(&*{t_4.f_0.clone()}, &*{t_8});
{ let __nm_s = t_4.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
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
v_14 = __f0.clone();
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

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u(mut a0: Tstrata_substrate_ui_Manifest, mut a1: Arc<String>) -> Tstd_Option_db508fe3 {
let mut t_0: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_1: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_2: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_3: u64 = 0u64;
let mut t_4: u64 = 0u64;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut v_8: Arc<String> = Arc::new(String::new());
let mut r_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut r_11: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut v_12: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut r_13: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
t_0 = k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.ui.Manifest.screen_of_view");
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db508fe3::C0 => {
t_6 = k_strata_substrate_ui_SCREEN_PART_c8bc6f79(0u8);
t_7 = __nm_seq(&*{t_2.f_0.clone()}, &*{t_6});
{ let __nm_s = t_2.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_8 = __f0.clone();
r_9 = __nm_seq(&*{v_8}, &*{a1.clone()});
}
_ => {
__nm_trap();
}
}
}
t_10 = ((t_7) & (r_9));
if (t_10) != 0 {
r_11 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C1(t_2)) };
} else {
r_11 = k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6();
}
r_13 = r_11;
}
__nm_Tstd_Option_db508fe3::C1(__f0) => {
v_12 = __f0.clone();
r_13 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_13;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6__nm_init() -> Tstd_Option_db508fe3 {
return Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6() -> Tstd_Option_db508fe3 { __nm_konst(1837978167549480336u64, "k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6", k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6__nm_init) }

pub fn k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>, mut a2: Arc<String>) -> u8 {
let mut v_0: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_3: u8 = 0u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91649729::C0 => {
r_3 = 1u8;
}
__nm_Tstd_Option_91649729::C1(__f0) => {
v_0 = __f0;
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_2 = (&*(a1))(v_0);
r_3 = k_std_set_has_d3ea80de_u(t_1, t_2, a2);
}
_ => {
__nm_trap();
}
}
}
return r_3;
}

pub fn k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_QueryId) -> u8 {
let mut v_0: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut r_1: u8 = 0u8;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0c3d9270::C0 => {
r_1 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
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

pub fn k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut v_0: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut r_1: u8 = 0u8;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0c3d9270::C0 => {
r_1 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
v_0 = __f0;
r_1 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(v_0, a1);
}
_ => {
__nm_trap();
}
}
}
return r_1;
}

pub fn k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut v_0: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut r_1: u8 = 0u8;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0c3d9270::C0 => {
r_1 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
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
let mut v_0: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut r_13: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_14: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u8 = 0u8;
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_32: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut x_33: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_34: Big = Big::default();
let mut t_35: Big = Big::default();
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut r_38: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut r_39: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut r_40: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut r_41: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
{ let __nm_s = a0.f_0.clone();
match &*__nm_s.v {
__nm_Tstd_Option_0c3d9270::C0 => {
r_41 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(a1)) };
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
v_0 = __f0.clone();
t_1 = __nm_bofu((((a1.f_5.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
r_13 = a1.f_5.clone();
} else {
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
t_23 = __nm_bofu((((a1.f_1.len() as u64)) as u128));
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
if (t_25) != 0 {
t_26 = Tstrata_types_UiErrorMessage { f_0: a1.f_0, f_1: a1.f_1, f_2: a1.f_2, f_3: a1.f_3, f_4: a1.f_4, f_5: x_14 };
r_39 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(t_26)) };
} else {
t_32 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
x_33 = k_std_array_filter_f106dbf4_u(t_32, a1.f_1);
t_34 = __nm_bofu((((x_33.len() as u64)) as u128));
t_35 = Big::S(0i64);
t_36 = __nm_beq(t_34, t_35);
if (t_36) != 0 {
r_38 = k_strata_substrate_ui_Narrow_message_64f2611c_u_k421b092d();
} else {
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
let mut t_28: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_29: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_31: u8 = 0u8;
t_28 = k_strata_substrate_ui_kind_object_b3016448(a0);
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e247e6e2::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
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
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_8: u8 = 0u8;
let mut t_10: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_11: u8 = 0u8;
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

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_UiOutcome) -> Tstrata_types_UiOutcome {
let mut v_0: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_3: u8 = 0u8;
let mut r_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_0 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_Narrow_outcome_497c8a17_u_l_1(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_3 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a0, t_2, v_0);
if (t_3) != 0 {
r_4 = a1.f_1;
} else {
r_4 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b();
}
r_5 = r_4;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_UiOutcome { f_0: a1.f_0, f_1: r_5 };
}

fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b() -> Tstd_Option_ac72a09a { __nm_konst(3585313989459777935u64, "k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b", k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b__nm_init) }

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u_l_1(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2;
}

pub fn k_strata_substrate_ui_SCREEN_PART_c8bc6f79(mut a0: u8) -> Arc<String> {
return k_strata_substrate_ui_SCREEN_PART_c8bc6f79_k6c72ce74();
}

fn k_strata_substrate_ui_SCREEN_PART_c8bc6f79_k6c72ce74__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_substrate_ui_SCREEN_PART_c8bc6f79_k6c72ce74() -> Arc<String> { __nm_konst(10807207335347117594u64, "k_strata_substrate_ui_SCREEN_PART_c8bc6f79_k6c72ce74", k_strata_substrate_ui_SCREEN_PART_c8bc6f79_k6c72ce74__nm_init) }

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Kept {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_8: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: u8 = 0u8;
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_12: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_13: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_14: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_15: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_16: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_17: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_18: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_19: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_23: u64 = 0u64;
let mut t_24: u64 = 0u64;
let mut v_26: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_27: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_28: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: u8 = 0u8;
let mut v_31: Arc<String> = Arc::new(String::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_33: u8 = 0u8;
let mut t_34: u8 = 0u8;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_36: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_37: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_38: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_39: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_40: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_41: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_42: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_44: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_45: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_46: u64 = 0u64;
let mut t_47: u64 = 0u64;
let mut v_49: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_50: u8 = 0u8;
let mut t_51: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_52: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_53: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_54: Tstd_Option_e7b653d4 = Tstd_Option_e7b653d4::__nm_zero();
let mut x_55: Tstd_Option_e7b653d4 = Tstd_Option_e7b653d4::__nm_zero();
let mut v_56: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut r_59: u8 = 0u8;
let mut x_60: u8 = 0u8;
let mut v_61: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_64: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>);
let mut t_65: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut r_66: u8 = 0u8;
let mut x_67: u8 = 0u8;
let mut t_68: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_69: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_70: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_71: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut v_75: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_76: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_77: u8 = 0u8;
let mut t_78: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_79: u8 = 0u8;
let mut t_80: u8 = 0u8;
let mut r_81: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut v_82: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_83: u8 = 0u8;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_85: u8 = 0u8;
let mut t_86: u8 = 0u8;
let mut r_87: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut v_88: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_89: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_90: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_91: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut x_92: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_96: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_97: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_98: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_99: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_100: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_101: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_102: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_103: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_104: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_1 = k_std_set_empty_f00da84b();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
r_17 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_8 = __f0;
t_9 = v_8.f_1.f_0;
t_10 = k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(a0.clone(), t_9);
if (t_10) != 0 {
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_12 = k_std_set_insert_9d1a40e7_u(t_11, t_2, t_3.f_0);
} else {
r_12 = t_2;
}
r_17 = r_12;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_13 = __f0;
r_17 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_14 = __f0;
r_17 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_15 = __f0;
r_17 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_16 = __f0;
r_17 = t_2;
}
_ => {
__nm_trap();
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
if ((((t_23) >= (t_24)) as u8)) != 0 {
break 'l_L_25;
} else {
}
t_22 = t_19[__nm_ix(t_23)].clone();
{ let __nm_s = t_22.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_26 = __f0;
r_40 = t_21;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_27 = __f0;
r_40 = t_21;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_28 = __f0;
t_29 = v_28.f_2.f_0;
t_30 = k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(a0.clone(), t_29);
{ let __nm_s = v_28.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_33 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_33 = k_std_set_has_d3ea80de_u(t_32, x_18.clone(), v_31);
}
_ => {
__nm_trap();
}
}
}
t_34 = ((t_30) & (r_33));
if (t_34) != 0 {
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
r_36 = k_std_set_insert_9d1a40e7_u(t_35, t_21, t_22.f_0);
} else {
r_36 = t_21;
}
r_40 = r_36;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_37 = __f0;
r_40 = t_21;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_38 = __f0;
r_40 = t_21;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_39 = __f0;
r_40 = t_21;
}
_ => {
__nm_trap();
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
if ((((t_46) >= (t_47)) as u8)) != 0 {
break 'l_L_48;
} else {
}
t_45 = t_42[__nm_ix(t_46)].clone();
{ let __nm_s = t_45.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_49 = __f0;
t_50 = k_strata_substrate_ui_Viewer_may_open_2f1aab62_u(a0.clone(), v_49.f_4);
if (t_50) != 0 {
t_51 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_52 = k_std_map_get_da988c1c_u(t_51, a1.f_9.clone(), v_49.f_1);
{ let __nm_s = t_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_54 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u_k76f6d364();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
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
v_61 = __f0;
t_64 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_substrate_ui_Viewer_kept_30c56ee2_u_l_62(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
t_65 = k_std_map_values_20b7eab2(v_61);
r_66 = k_std_array_any_fafb3e2c_u(t_64, t_65);
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
t_68 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_69 = Tstd_Tuple2_63fbd647 { f_0: x_60, f_1: x_67 };
t_70 = t_69;
t_72 = 0u64;
t_73 = (t_68.len() as u64);
'l_L_74: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
t_71 = t_68[__nm_ix(t_72)].clone();
{ let __nm_s = t_71.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_75 = __f0;
r_91 = t_70;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_76 = __f0;
t_77 = __nm_seq(&*{v_76.f_0}, &*{t_45.f_0.clone()});
if (t_77) != 0 {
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
v_82 = __f0;
t_83 = __nm_seq(&*{v_82.f_0}, &*{t_45.f_0.clone()});
if (t_83) != 0 {
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_std_set_has_d3ea80de_u(t_84, x_41.clone(), t_71.f_0);
t_86 = ((t_70.f_1) | (t_85));
r_87 = Tstd_Tuple2_63fbd647 { f_0: 1u8, f_1: t_86 };
} else {
r_87 = t_70;
}
r_91 = r_87;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_88 = __f0;
r_91 = t_70;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_89 = __f0;
r_91 = t_70;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_90 = __f0;
r_91 = t_70;
}
_ => {
__nm_trap();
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
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_98 = __f0;
r_103 = t_44;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_99 = __f0;
r_103 = t_44;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_100 = __f0;
r_103 = t_44;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_101 = __f0;
r_103 = t_44;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_102 = __f0;
r_103 = t_44;
}
_ => {
__nm_trap();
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

pub fn k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Arc<String>) -> u8 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut v_1: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_3: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_4: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_5: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_6: u8 = 0u8;
let mut t_7: Big = Big::default();
let mut t_8: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_9: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_10: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_11: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_12: Big = Big::default();
let mut t_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut r_15: u8 = 0u8;
let mut v_16: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_20: Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_075b27df| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8>);
let mut t_21: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_22: u8 = 0u8;
let mut r_23: u8 = 0u8;
let mut r_24: u8 = 0u8;
if (a0.f_2) != 0 {
t_0 = a0.f_0.f_5.clone();
{ let __nm_s = t_0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_15 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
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
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_22 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
let mut t_18: Arc<String> = Arc::new(String::new());
t_18 = a0.f_0.f_0;
return __nm_seq(&*{t_18}, &*{cp_19});
}

pub fn k_strata_substrate_ui_Viewer_may_open_2f1aab62_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_UiAuth) -> u8 {
let mut r_0: u8 = 0u8;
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
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_4: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_5: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_6: u8 = 0u8;
t_2 = cp_1.f_0.f_5.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_4 = k_std_map_get_44a7418e_u(t_3, t_2.f_8, a0);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_6 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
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

pub fn k_strata_substrate_ui_Viewer_may_query_73c92737_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_QueryId) -> u8 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_44a7418e_u(t_1, t_0.f_8, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_3 = __f0;
r_4 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(a0, v_3.f_1);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7() -> Tstrata_types_Action { __nm_konst(14257262527443814149u64, "k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7", k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7__nm_init) }

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut x_7: Arc<dyn Fn(Tstrata_types_Principal) -> u8> = (Arc::new(|_p0: Tstrata_types_Principal| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>);
let mut t_8: u8 = 0u8;
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
x_7 = { let __c0 = cp_1.f_0; let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
t_8 = (&*(x_7.clone()))(cp_1.f_1);
if (t_8) != 0 {
{ let __nm_s = cp_1.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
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
let mut t_4: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_6: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
t_4 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_k159c3dd7();
t_6 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_5)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_3, a0, t_4, t_6);
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut x_5: Arc<dyn Fn(Tstrata_types_Principal) -> u8> = (Arc::new(|_p0: Tstrata_types_Principal| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>);
let mut t_6: u8 = 0u8;
let mut v_7: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_9: u8 = 0u8;
let mut r_10: u8 = 0u8;
x_5 = { let __c0 = a0.f_0; let __c1 = a1; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
t_6 = (&*(x_5.clone()))(a0.f_1);
if (t_6) != 0 {
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_9 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_7 = __f0;
t_8 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_7)) };
r_9 = (&*(x_5))(t_8);
}
_ => {
__nm_trap();
}
}
}
r_10 = r_9;
} else {
r_10 = 0u8;
}
return r_10;
}

fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_kf78156e3__nm_init() -> Tstrata_types_Action {
return Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_kf78156e3() -> Tstrata_types_Action { __nm_konst(3844563426445446578u64, "k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_kf78156e3", k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_kf78156e3__nm_init) }

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_l_0(mut cp_1: Tstrata_types_TenantState, mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Principal) -> u8 {
let mut t_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_4: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
t_2 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_kf78156e3();
t_4 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_3)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_1, a0, t_2, t_4);
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut v_0: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: u8 = 0u8;
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: u8 = 0u8;
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: u8 = 0u8;
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: u8 = 0u8;
let mut t_10: u8 = 0u8;
let mut t_11: u8 = 0u8;
let mut t_12: u8 = 0u8;
let mut x_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_16: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_17: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_18: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_19: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_20: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_21: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
{ let __nm_s = a1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_26 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_0 = __f0;
x_1 = k_strata_kernel_json_str_types_Expr_b38783a3(v_0.clone());
t_2 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k2df6d050();
t_3 = k_std_str_contains_d3ca5232_u(x_1.clone(), t_2);
t_4 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k4e74e8d2();
t_5 = k_std_str_contains_d3ca5232_u(x_1.clone(), t_4);
t_6 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kc79ca929();
t_7 = k_std_str_contains_d3ca5232_u(x_1.clone(), t_6);
t_8 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k47fa0575();
t_9 = k_std_str_contains_d3ca5232_u(x_1, t_8);
t_10 = ((t_7) | (t_9));
t_11 = ((t_5) | (t_10));
t_12 = ((t_3) | (t_11));
if (t_12) != 0 {
r_25 = 1u8;
} else {
x_13 = k_strata_kernel_rules_roles_of_b70b3808_u(a0.f_0, a0.f_1.clone());
t_14 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e();
t_15 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e();
t_16 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e();
t_17 = k_std_map_empty_a5915e25();
t_18 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_19 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kb1cce3e7();
x_20 = Tstrata_kernel_expr_Env { f_0: t_14, f_1: t_15, f_2: t_16, f_3: t_17, f_4: t_18, f_5: a0.f_1, f_6: x_13, f_7: t_19 };
t_21 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_0, x_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_22 = __f0;
r_24 = v_22;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_23 = __f0;
r_24 = 1u8;
}
_ => {
__nm_trap();
}
}
}
r_25 = r_24;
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

fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k2df6d050__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Var\""));
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k2df6d050() -> Arc<String> { __nm_konst(6102790982050636549u64, "k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k2df6d050", k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k2df6d050__nm_init) }

fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k47fa0575__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Now\""));
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k47fa0575() -> Arc<String> { __nm_konst(9065832901045728523u64, "k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k47fa0575", k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k47fa0575__nm_init) }

fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k4e74e8d2__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Through\""));
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k4e74e8d2() -> Arc<String> { __nm_konst(5191511681165873774u64, "k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k4e74e8d2", k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k4e74e8d2__nm_init) }

fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e__nm_init() -> Tstd_Option_f8e46209 {
return Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e() -> Tstd_Option_f8e46209 { __nm_konst(3968147315991363788u64, "k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e", k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_k908fe87e__nm_init) }

fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kb1cce3e7__nm_init() -> Tstd_Option_af2ab5ca {
return Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kb1cce3e7() -> Tstd_Option_af2ab5ca { __nm_konst(5949237205449206133u64, "k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kb1cce3e7", k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kb1cce3e7__nm_init) }

fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kc79ca929__nm_init() -> Arc<String> {
return Arc::new(String::from("\"Param\""));
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kc79ca929() -> Arc<String> { __nm_konst(11272986987698157488u64, "k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kc79ca929", k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u_kc79ca929__nm_init) }

pub fn k_strata_substrate_ui_action_of_ec483613(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_action_of_ec483613_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

fn k_strata_substrate_ui_action_of_ec483613_k54a83129__nm_init() -> Tstd_Option_48120f70 {
return Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_k54a83129() -> Tstd_Option_48120f70 { __nm_konst(1856155120088588215u64, "k_strata_substrate_ui_action_of_ec483613_k54a83129", k_strata_substrate_ui_action_of_ec483613_k54a83129__nm_init) }

pub fn k_strata_substrate_ui_action_of_ec483613_l_0(mut cp_26: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = a0; let __c1 = cp_26; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_action_of_ec483613_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_1(mut cp_24: Tstrata_substrate_ui_Narrow, mut cp_25: Tstrata_types_TenantSchema, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_24; let __c1 = a0; let __c2 = cp_25; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_action_of_ec483613_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_2(mut cp_6: Tstrata_substrate_ui_Narrow, mut cp_9: Arc<String>, mut cp_13: Tstrata_types_TenantSchema, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut v_3: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_4: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_5: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_10: u8 = 0u8;
let mut x_11: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut x_12: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_14: Arc<String> = Arc::new(String::new());
let mut x_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut r_19: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
let mut v_20: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_21: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_22: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_23: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_3 = __f0;
r_23 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_4 = __f0;
r_23 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_5 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_action_of_ec483613_l_7(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_10 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_6.clone(), t_8, cp_9);
if (t_10) != 0 {
x_11 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u(cp_6.clone(), v_5.f_7);
x_12 = Tstrata_types_UiAction { f_0: v_5.f_0.clone(), f_1: v_5.f_1, f_2: v_5.f_2.clone(), f_3: v_5.f_3, f_4: v_5.f_4, f_5: v_5.f_5, f_6: v_5.f_6, f_7: x_11, f_8: v_5.f_8, f_9: v_5.f_9 };
t_14 = v_5.f_2.f_0;
x_15 = k_strata_substrate_ui_operation_shape_29c57a22_u(cp_13, t_14, cp_6);
t_16 = k_strata_kernel_json_types_UiAction_c921e25c(x_12);
t_17 = k_strata_substrate_ui_with_shape_67235d9d_u(t_16, x_15);
t_18 = Tstd_Tuple2_10f8778a { f_0: v_5.f_0, f_1: t_17 };
r_19 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_18)) };
} else {
r_19 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
r_23 = r_19;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_20 = __f0;
r_23 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_21 = __f0;
r_23 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_22 = __f0;
r_23 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_7(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_1;
}

pub fn k_strata_substrate_ui_build_35c397a2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_substrate_ui_Narrow) -> Tstrata_substrate_ui_Definition {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut v_7: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_8: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_9: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_10: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_11: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_12: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut v_13: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_17: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_20: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_21: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut t_22: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut t_23: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_24: u64 = 0u64;
let mut t_25: u64 = 0u64;
let mut v_27: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_30: u8 = 0u8;
let mut x_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_32: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>> = (Arc::new(|_p0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>);
let mut x_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>> = (Arc::new(|_p0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>);
let mut x_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_36: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>> = (Arc::new(|_p0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>);
let mut x_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_42: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_49: Arc<String> = Arc::new(String::new());
let mut t_50: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_51: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_52: Arc<String> = Arc::new(String::new());
let mut t_53: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_54: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: Arc<String> = Arc::new(String::new());
let mut t_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Arc<String> = Arc::new(String::new());
let mut t_62: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_63: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_66: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_68: Arc<String> = Arc::new(String::new());
let mut x_69: Arc<String> = Arc::new(String::new());
let mut t_70: Arc<String> = Arc::new(String::new());
let mut t_71: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_72: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_73: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_74: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_75: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_77: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_78: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut x_79: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_80: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_82: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_83: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut v_84: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_85: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_86: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_87: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_88: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_89: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut t_90: Big = Big::default();
let mut t_91: Big = Big::default();
let mut t_92: u8 = 0u8;
let mut x_93: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut x_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>);
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_97: Arc<String> = Arc::new(String::new());
let mut t_98: u64 = 0u64;
let mut t_99: Tstrata_substrate_ui_Manifest = Tstrata_substrate_ui_Manifest::__nm_zero();
let mut t_100: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_102: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_103: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_104: Arc<String> = Arc::new(String::new());
let mut t_105: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_107: Arc<String> = Arc::new(String::new());
let mut t_108: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_109: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_110: Arc<String> = Arc::new(String::new());
let mut t_111: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_112: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_113: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_114: Arc<String> = Arc::new(String::new());
let mut t_115: Arc<String> = Arc::new(String::new());
let mut t_116: Arc<String> = Arc::new(String::new());
let mut t_117: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_118: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_119: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_120: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_121: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_122: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut x_123: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut x_124: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_125: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut x_126: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_127: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>);
let mut t_128: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_129: Arc<String> = Arc::new(String::new());
let mut t_130: u64 = 0u64;
let mut t_131: Tstrata_substrate_ui_Manifest = Tstrata_substrate_ui_Manifest::__nm_zero();
let mut r_132: Tstrata_substrate_ui_Definition = Tstrata_substrate_ui_Definition::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.build");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_3.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_7 = __f0;
r_18 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_8 = __f0;
r_18 = t_2;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_9 = __f0;
r_18 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_10 = __f0;
r_18 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_11 = __f0;
t_12 = k_strata_substrate_ui_Narrow_message_64f2611c_u(a1.clone(), v_11);
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6aa346c5::C0 => {
r_16 = t_2;
}
__nm_Tstd_Option_6aa346c5::C1(__f0) => {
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
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_17 = __f0;
r_18 = t_2;
}
_ => {
__nm_trap();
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
if ((((t_24) >= (t_25)) as u8)) != 0 {
break 'l_L_26;
} else {
}
t_23 = t_20[__nm_ix(t_24)].clone();
{ let __nm_s = t_23.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_27 = __f0;
t_29 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_build_35c397a2_u_l_28(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_30 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a1.clone(), t_29, t_23.f_0.clone());
if (t_30) != 0 {
x_31 = k_strata_substrate_ui_section_shapes_4580cc46_u(a0.clone(), v_27.f_1.clone(), a1.clone());
t_32 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_form_of_5b4182b5(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_33 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_23.f_0.clone(), a1.clone(), t_32);
t_34 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_action_of_ec483613(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_35 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_23.f_0.clone(), a1.clone(), t_34);
t_36 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_live_of_50d8820a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_37 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_23.f_0.clone(), a1.clone(), t_36);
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
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_84 = __f0;
r_89 = t_22;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_85 = __f0;
r_89 = t_22;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_86 = __f0;
r_89 = t_22;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_87 = __f0;
r_89 = t_22;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_88 = __f0;
r_89 = t_22;
}
_ => {
__nm_trap();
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
x_93 = t_22.f_0;
x_94 = t_22.f_1;
t_95 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_96 = k_strata_kernel_json_array_1e416ad6_u(t_95, x_93.clone());
t_97 = k_strata_kernel_canon_hash_of_d98d0076(t_96);
t_98 = a0.f_0.f_0;
t_99 = Tstrata_substrate_ui_Manifest { f_0: t_97, f_1: t_98, f_2: x_93 };
r_132 = Tstrata_substrate_ui_Definition { f_0: t_99, f_1: x_94 };
} else {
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
}
return r_132;
}

fn k_strata_substrate_ui_build_35c397a2_u_k1455df4f__nm_init() -> Arc<String> {
return Arc::new(String::from("sections"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k1455df4f() -> Arc<String> { __nm_konst(8271668336616467445u64, "k_strata_substrate_ui_build_35c397a2_u_k1455df4f", k_strata_substrate_ui_build_35c397a2_u_k1455df4f__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k215e9e78__nm_init() -> Arc<String> {
return Arc::new(String::from("actions"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k215e9e78() -> Arc<String> { __nm_konst(10973690784504364594u64, "k_strata_substrate_ui_build_35c397a2_u_k215e9e78", k_strata_substrate_ui_build_35c397a2_u_k215e9e78__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k66a11dec__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k66a11dec() -> Tstd_Option_ac72a09a { __nm_konst(5553614882490454537u64, "k_strata_substrate_ui_build_35c397a2_u_k66a11dec", k_strata_substrate_ui_build_35c397a2_u_k66a11dec__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k8e5b5078__nm_init() -> Arc<String> {
return Arc::new(String::from("errors"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k8e5b5078() -> Arc<String> { __nm_konst(17307720863545673413u64, "k_strata_substrate_ui_build_35c397a2_u_k8e5b5078", k_strata_substrate_ui_build_35c397a2_u_k8e5b5078__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k8f6d12da__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k8f6d12da() -> Arc<String> { __nm_konst(5022639966587877587u64, "k_strata_substrate_ui_build_35c397a2_u_k8f6d12da", k_strata_substrate_ui_build_35c397a2_u_k8f6d12da__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k93f5dec3__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("screen")))) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k93f5dec3() -> Tstrata_types_Json { __nm_konst(13821426060048197908u64, "k_strata_substrate_ui_build_35c397a2_u_k93f5dec3", k_strata_substrate_ui_build_35c397a2_u_k93f5dec3__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kc56f3f08__nm_init() -> Tstd_Tuple2_2187883f {
let mut t_0: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = Arc::new(Vec::<Tstrata_substrate_ui_ManifestEntry>::new());
t_1 = k_std_map_empty_0cbb3f3c();
return Tstd_Tuple2_2187883f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kc56f3f08() -> Tstd_Tuple2_2187883f { __nm_konst(5102281353423806028u64, "k_strata_substrate_ui_build_35c397a2_u_kc56f3f08", k_strata_substrate_ui_build_35c397a2_u_kc56f3f08__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kce58da7c__nm_init() -> Arc<String> {
return Arc::new(String::from("live"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kce58da7c() -> Arc<String> { __nm_konst(8600330683995377096u64, "k_strata_substrate_ui_build_35c397a2_u_kce58da7c", k_strata_substrate_ui_build_35c397a2_u_kce58da7c__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("errors")))) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kd657187e() -> Tstrata_types_Json { __nm_konst(2355969430619780831u64, "k_strata_substrate_ui_build_35c397a2_u_kd657187e", k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2__nm_init() -> Arc<String> {
return Arc::new(String::from("messages"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2() -> Arc<String> { __nm_konst(13586189790378590779u64, "k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2", k_strata_substrate_ui_build_35c397a2_u_kd8a04ca2__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_ke584baac__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_ke584baac() -> Arc<String> { __nm_konst(18366305999063211867u64, "k_strata_substrate_ui_build_35c397a2_u_ke584baac", k_strata_substrate_ui_build_35c397a2_u_ke584baac__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_ke64df44a__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_ke64df44a() -> Arc<String> { __nm_konst(3124998760191988285u64, "k_strata_substrate_ui_build_35c397a2_u_ke64df44a", k_strata_substrate_ui_build_35c397a2_u_ke64df44a__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kfb1de580__nm_init() -> Arc<String> {
return Arc::new(String::from("forms"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kfb1de580() -> Arc<String> { __nm_konst(10922124270274692143u64, "k_strata_substrate_ui_build_35c397a2_u_kfb1de580", k_strata_substrate_ui_build_35c397a2_u_kfb1de580__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10__nm_init() -> Tstd_Option_fc93d43d {
return Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10() -> Tstd_Option_fc93d43d { __nm_konst(5566722830543568078u64, "k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10", k_strata_substrate_ui_build_35c397a2_u_kfb8c1b10__nm_init) }

pub fn k_strata_substrate_ui_build_35c397a2_u_l_28(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2;
}

pub fn k_strata_substrate_ui_definition_40f6d044(mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstrata_substrate_ui_Narrow = Tstrata_substrate_ui_Narrow::__nm_zero();
t_0 = k_strata_substrate_ui_definition_40f6d044_k4dafa6f0();
return k_strata_substrate_ui_build_35c397a2_u(a0, t_0);
}

fn k_strata_substrate_ui_definition_40f6d044_k4dafa6f0__nm_init() -> Tstrata_substrate_ui_Narrow {
let mut t_0: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut t_1: Tstd_Option_91649729 = Tstd_Option_91649729::__nm_zero();
t_0 = Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) };
t_1 = Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) };
return Tstrata_substrate_ui_Narrow { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_ui_definition_40f6d044_k4dafa6f0() -> Tstrata_substrate_ui_Narrow { __nm_konst(15663191508360518136u64, "k_strata_substrate_ui_definition_40f6d044_k4dafa6f0", k_strata_substrate_ui_definition_40f6d044_k4dafa6f0__nm_init) }

pub fn k_strata_substrate_ui_definition_for_3cf60eaf(mut a0: Tstrata_substrate_ui_Viewer) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_1: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut t_4: Tstd_Option_91649729 = Tstd_Option_91649729::__nm_zero();
let mut t_5: Tstrata_substrate_ui_Narrow = Tstrata_substrate_ui_Narrow::__nm_zero();
t_0 = a0.f_0.f_5.clone();
x_1 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(a0.clone(), t_0);
t_2 = a0.f_0.f_5.clone();
t_3 = Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C1(a0)) };
t_4 = Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C1(x_1)) };
t_5 = Tstrata_substrate_ui_Narrow { f_0: t_3, f_1: t_4 };
return k_strata_substrate_ui_build_35c397a2_u(t_2, t_5);
}

pub fn k_strata_substrate_ui_fingerprinted_53114fbd(mut a0: Tstd_Map_3e2222ea) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_1: Arc<String> = Arc::new(String::new());
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(a0.clone())) };
x_1 = k_strata_kernel_canon_hash_of_d98d0076(t_0);
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = k_strata_substrate_ui_fingerprinted_53114fbd_kf21ea3a5();
t_4 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_1)) };
t_5 = k_std_map_insert_a965dc39_u(t_2, a0, t_3, t_4);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_5)) };
}

fn k_strata_substrate_ui_fingerprinted_53114fbd_kf21ea3a5__nm_init() -> Arc<String> {
return Arc::new(String::from("fingerprint"));
}

pub fn k_strata_substrate_ui_fingerprinted_53114fbd_kf21ea3a5() -> Arc<String> { __nm_konst(14314037628603283135u64, "k_strata_substrate_ui_fingerprinted_53114fbd_kf21ea3a5", k_strata_substrate_ui_fingerprinted_53114fbd_kf21ea3a5__nm_init) }

pub fn k_strata_substrate_ui_form_of_5b4182b5(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_form_of_5b4182b5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

fn k_strata_substrate_ui_form_of_5b4182b5_ke9eee902__nm_init() -> Tstd_Option_48120f70 {
return Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_ke9eee902() -> Tstd_Option_48120f70 { __nm_konst(9862235163344237170u64, "k_strata_substrate_ui_form_of_5b4182b5_ke9eee902", k_strata_substrate_ui_form_of_5b4182b5_ke9eee902__nm_init) }

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_0(mut cp_26: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = a0; let __c1 = cp_26; (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_form_of_5b4182b5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_1(mut cp_24: Tstrata_substrate_ui_Narrow, mut cp_25: Tstrata_types_TenantSchema, mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_24; let __c1 = a0; let __c2 = cp_25; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_form_of_5b4182b5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_2(mut cp_5: Tstrata_substrate_ui_Narrow, mut cp_8: Arc<String>, mut cp_12: Tstrata_types_TenantSchema, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut v_3: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_4: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_9: u8 = 0u8;
let mut x_10: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut x_11: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_13: Arc<String> = Arc::new(String::new());
let mut x_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut r_18: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
let mut v_19: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_20: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_21: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_22: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_23: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_3 = __f0;
r_23 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_4 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_form_of_5b4182b5_l_6(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_9 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_5.clone(), t_7, cp_8);
if (t_9) != 0 {
x_10 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u(cp_5.clone(), v_4.f_4);
x_11 = Tstrata_types_UiForm { f_0: v_4.f_0.clone(), f_1: v_4.f_1.clone(), f_2: v_4.f_2, f_3: v_4.f_3, f_4: x_10, f_5: v_4.f_5, f_6: v_4.f_6 };
t_13 = v_4.f_1.f_0;
x_14 = k_strata_substrate_ui_operation_shape_29c57a22_u(cp_12, t_13, cp_5);
t_15 = k_strata_kernel_json_types_UiForm_3b7013e9(x_11);
t_16 = k_strata_substrate_ui_with_shape_67235d9d_u(t_15, x_14);
t_17 = Tstd_Tuple2_10f8778a { f_0: v_4.f_0, f_1: t_16 };
r_18 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_17)) };
} else {
r_18 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
r_23 = r_18;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_19 = __f0;
r_23 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_20 = __f0;
r_23 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_21 = __f0;
r_23 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_22 = __f0;
r_23 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
_ => {
__nm_trap();
}
}
}
return r_23;
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_6(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_0;
}

pub fn k_strata_substrate_ui_kind_object_b3016448(mut a0: Arc<String>) -> Tstd_Option_e247e6e2 {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u64 = 0u64;
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut r_20: Arc<String> = Arc::new(String::new());
let mut x_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_23: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_25: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_26: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
t_0 = k_strata_substrate_ui_kind_object_b3016448_k106f9faa();
x_1 = k_std_str_find_f01bda8b_u(a0.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_26 = k_strata_substrate_ui_kind_object_b3016448_kbbf917a4();
} else {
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
v_23 = __f0;
r_25 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_23)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_24 = __f0;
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

pub fn k_strata_substrate_ui_live_of_50d8820a(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_live_of_50d8820a_l_0(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

fn k_strata_substrate_ui_live_of_50d8820a_kef62eaae__nm_init() -> Tstd_Option_48120f70 {
return Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_kef62eaae() -> Tstd_Option_48120f70 { __nm_konst(2532357796981297101u64, "k_strata_substrate_ui_live_of_50d8820a_kef62eaae", k_strata_substrate_ui_live_of_50d8820a_kef62eaae__nm_init) }

pub fn k_strata_substrate_ui_live_of_50d8820a_l_0(mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_live_of_50d8820a_l_1(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_1(mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_live_of_50d8820a_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_2(mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut v_3: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_4: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_5: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_6: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_8: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut v_9: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_10: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_11: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_3 = __f0;
r_11 = k_strata_substrate_ui_live_of_50d8820a_kef62eaae();
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_4 = __f0;
r_11 = k_strata_substrate_ui_live_of_50d8820a_kef62eaae();
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_5 = __f0;
r_11 = k_strata_substrate_ui_live_of_50d8820a_kef62eaae();
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_6 = __f0;
t_7 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30(v_6.clone());
t_8 = Tstd_Tuple2_10f8778a { f_0: v_6.f_0, f_1: t_7 };
r_11 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_8)) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_9 = __f0;
r_11 = k_strata_substrate_ui_live_of_50d8820a_kef62eaae();
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_10 = __f0;
r_11 = k_strata_substrate_ui_live_of_50d8820a_kef62eaae();
}
_ => {
__nm_trap();
}
}
}
return r_11;
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstrata_types_Json {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_2: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_3: Arc<String> = Arc::new(String::new());
let mut r_4: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_6: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_7: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_8: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_10: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_11: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_12: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut v_19: Arc<String> = Arc::new(String::new());
let mut r_20: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<String> = Arc::new(String::new());
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_27: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_28: Arc<String> = Arc::new(String::new());
let mut r_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Arc<String> = Arc::new(String::new());
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_33: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_34: Arc<String> = Arc::new(String::new());
let mut r_35: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_4 = k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d();
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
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
r_8 = k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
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
r_11 = k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f();
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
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
t_18 = k_strata_substrate_ui_lookup_shape_562970b8_u_k50ddf2eb();
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_19 = __f0;
r_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_19)) };
}
_ => {
__nm_trap();
}
}
}
t_21 = k_std_map_insert_a965dc39_u(t_16, t_17, t_18, r_20);
t_22 = k_strata_substrate_ui_lookup_shape_562970b8_u_k84e400b7();
t_23 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a2.f_0)) };
t_24 = k_std_map_insert_a965dc39_u(t_15, t_21, t_22, t_23);
t_25 = k_strata_substrate_ui_lookup_shape_562970b8_u_k2acb581b();
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_27 = k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_26 = __f0;
r_27 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_26.f_0)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_29 = k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_28 = __f0;
r_29 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_28)) };
}
_ => {
__nm_trap();
}
}
}
t_30 = k_std_map_insert_a965dc39_u(t_14, t_24, t_25, r_29);
t_31 = k_strata_substrate_ui_lookup_shape_562970b8_u_k966325b9();
{ let __nm_s = x_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_33 = k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_32 = __f0;
r_33 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_32.f_0)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_34 = __f0;
r_35 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_34)) };
}
_ => {
__nm_trap();
}
}
}
t_36 = k_std_map_insert_a965dc39_u(t_13, t_30, t_31, r_35);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_36)) };
}

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f() -> Tstd_Option_e67dac91 { __nm_konst(16439737549990411149u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f", k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f__nm_init) }

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k2acb581b__nm_init() -> Arc<String> {
return Arc::new(String::from("key"));
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k2acb581b() -> Arc<String> { __nm_konst(2089551372330068726u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k2acb581b", k_strata_substrate_ui_lookup_shape_562970b8_u_k2acb581b__nm_init) }

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k50ddf2eb__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k50ddf2eb() -> Arc<String> { __nm_konst(10455720094693747324u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k50ddf2eb", k_strata_substrate_ui_lookup_shape_562970b8_u_k50ddf2eb__nm_init) }

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k84e400b7__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate"));
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k84e400b7() -> Arc<String> { __nm_konst(16687986262868198793u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k84e400b7", k_strata_substrate_ui_lookup_shape_562970b8_u_k84e400b7__nm_init) }

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661() -> Tstrata_types_Json { __nm_konst(13427250270814908433u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661", k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661__nm_init) }

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d() -> Tstd_Option_ac72a09a { __nm_konst(11633627848791688616u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d", k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d__nm_init) }

fn k_strata_substrate_ui_lookup_shape_562970b8_u_k966325b9__nm_init() -> Arc<String> {
return Arc::new(String::from("second"));
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u_k966325b9() -> Arc<String> { __nm_konst(13194846427339419u64, "k_strata_substrate_ui_lookup_shape_562970b8_u_k966325b9", k_strata_substrate_ui_lookup_shape_562970b8_u_k966325b9__nm_init) }

pub fn k_strata_substrate_ui_object_shape_e5001e25_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut x_0: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut x_2: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<String> = Arc::new(String::new());
let mut t_6: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_8: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_9: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_10: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_12: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_13: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_14: u8 = 0u8;
let mut r_15: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_16: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_17: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_18: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_25: Arc<String> = Arc::new(String::new());
let mut v_26: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_30: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_31: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_70: Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>);
let mut t_71: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_72: u64 = 0u64;
let mut t_73: u64 = 0u64;
let mut r_75: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_76: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
x_0 = k_strata_kernel_ui_presentation_of_79e1ccba_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
x_2 = k_std_map_get_72d7be2b_u(t_1, a0.f_1, a1.clone());
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = k_strata_substrate_ui_object_shape_e5001e25_u_k235a2ffc();
t_6 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1.f_0)) };
x_7 = k_std_map_insert_a965dc39_u(t_3, t_4, t_5, t_6);
{ let __nm_s = x_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_17 = k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_8 = __f0.clone();
x_9 = k_strata_substrate_project_title_field_ec951105_u(v_8.clone(), x_0.clone());
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_16 = k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_57f6cd71_u(t_11, v_8.f_2, v_10.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_13 = __f0;
r_14 = k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(a2.clone(), v_13);
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
r_15 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_10)) };
} else {
r_15 = k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34();
}
r_16 = r_15;
}
_ => {
__nm_trap();
}
}
}
r_17 = r_16;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_22 = x_7;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_strata_substrate_ui_object_shape_e5001e25_u_k6af26379();
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_18.f_0)) };
r_22 = k_std_map_insert_a965dc39_u(t_19, x_7, t_20, t_21);
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
t_24 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_25 = k_strata_substrate_ui_object_shape_e5001e25_u_kaa527ea5();
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_c840c1c2::C0 => {
r_75 = k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c();
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_26 = __f0;
t_29 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_substrate_ui_object_shape_e5001e25_u_l_27(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_30 = k_std_map_values_e3472a93(v_26.f_2);
t_31 = k_std_array_filter_429c75dc_u(t_29, t_30);
t_70 = { let __c0 = a2; let __c1 = x_0; (Arc::new(move |_a0: Tstrata_types_FieldDef| -> Tstrata_types_Json { k_strata_substrate_ui_object_shape_e5001e25_u_l_32(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>) };
t_71 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_72 = 0u64;
t_73 = (t_31.len() as u64);
'l_L_74: loop {
__nm_tick("strata.substrate.ui.object_shape");
if ((((t_72) >= (t_73)) as u8)) != 0 {
break 'l_L_74;
} else {
}
{ let __v = (&*(t_70.clone()))(t_31[__nm_ix(t_72)].clone()); __nm_push("strata.substrate.ui.object_shape", &mut t_71, __v); }
t_72 = (t_72).wrapping_add(1u64);
}
r_75 = t_71;
}
_ => {
__nm_trap();
}
}
}
t_76 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(r_75)) };
return k_std_map_insert_a965dc39_u(t_24, x_23, t_25, t_76);
}

fn k_strata_substrate_ui_object_shape_e5001e25_u_k0fc9b894__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k0fc9b894() -> Arc<String> { __nm_konst(16002351968152802753u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k0fc9b894", k_strata_substrate_ui_object_shape_e5001e25_u_k0fc9b894__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k136d5c0a__nm_init() -> Arc<String> {
return Arc::new(String::from("props"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k136d5c0a() -> Arc<String> { __nm_konst(8702753592060320544u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k136d5c0a", k_strata_substrate_ui_object_shape_e5001e25_u_k136d5c0a__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k1833e407__nm_init() -> Tstd_Option_502d9016 {
return Tstd_Option_502d9016 { v: Arc::new(__nm_Tstd_Option_502d9016::C0) };
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k1833e407() -> Tstd_Option_502d9016 { __nm_konst(2940059585316263861u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k1833e407", k_strata_substrate_ui_object_shape_e5001e25_u_k1833e407__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k235a2ffc__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k235a2ffc() -> Arc<String> { __nm_konst(10359290791197817017u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k235a2ffc", k_strata_substrate_ui_object_shape_e5001e25_u_k235a2ffc__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k5716634c__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k5716634c() -> Arc<String> { __nm_konst(8035957539327650735u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k5716634c", k_strata_substrate_ui_object_shape_e5001e25_u_k5716634c__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c__nm_init() -> Arc<Vec<Tstrata_types_Json>> {
return Arc::new(Vec::<Tstrata_types_Json>::new());
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c() -> Arc<Vec<Tstrata_types_Json>> { __nm_konst(2031239058967649486u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c", k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k6af26379__nm_init() -> Arc<String> {
return Arc::new(String::from("title"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k6af26379() -> Arc<String> { __nm_konst(3465839892176461271u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k6af26379", k_strata_substrate_ui_object_shape_e5001e25_u_k6af26379__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_k9d49427b__nm_init() -> Arc<String> {
return Arc::new(String::from("displayType"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_k9d49427b() -> Arc<String> { __nm_konst(11144126036998565940u64, "k_strata_substrate_ui_object_shape_e5001e25_u_k9d49427b", k_strata_substrate_ui_object_shape_e5001e25_u_k9d49427b__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_kaa527ea5__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_kaa527ea5() -> Arc<String> { __nm_konst(13567112021534310471u64, "k_strata_substrate_ui_object_shape_e5001e25_u_kaa527ea5", k_strata_substrate_ui_object_shape_e5001e25_u_kaa527ea5__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34__nm_init() -> Tstd_Option_e67dac91 {
return Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34() -> Tstd_Option_e67dac91 { __nm_konst(4293446875842087254u64, "k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34", k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34__nm_init) }

fn k_strata_substrate_ui_object_shape_e5001e25_u_kfa06ee2c__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_kfa06ee2c() -> Arc<String> { __nm_konst(7053536742216911081u64, "k_strata_substrate_ui_object_shape_e5001e25_u_kfa06ee2c", k_strata_substrate_ui_object_shape_e5001e25_u_kfa06ee2c__nm_init) }

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_l_27(mut cp_28: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(cp_28, a0);
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_l_32(mut cp_41: Tstrata_substrate_ui_Narrow, mut cp_49: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_FieldDef) -> Tstrata_types_Json {
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_40: Arc<String> = Arc::new(String::new());
let mut t_42: Arc<String> = Arc::new(String::new());
let mut t_43: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_46: Arc<String> = Arc::new(String::new());
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_50: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut r_52: Tstd_Option_502d9016 = Tstd_Option_502d9016::__nm_zero();
let mut v_53: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_55: Arc<String> = Arc::new(String::new());
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_58: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_59: Big = Big::default();
let mut t_60: Big = Big::default();
let mut t_61: u8 = 0u8;
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_63: Arc<String> = Arc::new(String::new());
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_65: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<String>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>);
let mut t_66: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_69: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_empty_0cbb3f3c();
t_35 = k_strata_substrate_ui_object_shape_e5001e25_u_k5716634c();
t_36 = a0.f_0.f_0.clone();
t_37 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_36)) };
x_38 = k_std_map_insert_a965dc39_u(t_33, t_34, t_35, t_37);
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_strata_substrate_ui_object_shape_e5001e25_u_kfa06ee2c();
t_42 = k_strata_substrate_ui_type_name_b2d3f04f_u(a0.f_2, cp_41);
t_43 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_42)) };
x_44 = k_std_map_insert_a965dc39_u(t_39, x_38, t_40, t_43);
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_substrate_ui_object_shape_e5001e25_u_k0fc9b894();
t_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0.f_3)) };
x_48 = k_std_map_insert_a965dc39_u(t_45, x_44, t_46, t_47);
{ let __nm_s = cp_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_52 = k_strata_substrate_ui_object_shape_e5001e25_u_k1833e407();
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
r_52 = k_std_map_get_f9cf6093_u(t_51, v_50.f_2, a0.f_0);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_502d9016::C0 => {
r_69 = x_48;
}
__nm_Tstd_Option_502d9016::C1(__f0) => {
v_53 = __f0;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_strata_substrate_ui_object_shape_e5001e25_u_k9d49427b();
t_56 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd(v_53.f_0);
x_57 = k_std_map_insert_a965dc39_u(t_54, x_48, t_55, t_56);
{ let __nm_s = v_53.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_68 = x_57;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_58 = __f0;
t_59 = Big::S(0i64);
t_60 = k_std_map_size_a78ed819(v_58.clone());
t_61 = __nm_blt(t_59, t_60);
if (t_61) != 0 {
t_62 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_63 = k_strata_substrate_ui_object_shape_e5001e25_u_k136d5c0a();
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_66 = k_strata_kernel_json_map_d0e81648_u(t_64, t_65, v_58);
r_67 = k_std_map_insert_a965dc39_u(t_62, x_57, t_63, t_66);
} else {
r_67 = x_57;
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_69 = r_68;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_69)) };
}

pub fn k_strata_substrate_ui_on_screen_885324c0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>, mut a2: Tstrata_substrate_ui_Narrow, mut a3: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> = (Arc::new(|_p0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>);
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>);
let mut t_9: Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> = (Arc::new(|_p0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>);
let mut t_10: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
let mut v_11: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut r_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.on_screen");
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
v_11 = __f0;
t_12 = __nm_seq(&*{v_11.f_0}, &*{a1.clone()});
if (t_12) != 0 {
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
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Arc<String> = Arc::new(String::new());
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_5: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_8: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_9: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>);
let mut t_27: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut x_31: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_34: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_35: Arc<String> = Arc::new(String::new());
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Arc<String> = Arc::new(String::new());
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_42: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = k_strata_substrate_ui_operation_shape_29c57a22_u_k0b6919d9();
t_3 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1.clone())) };
x_4 = k_std_map_insert_a965dc39_u(t_0, t_1, t_2, t_3);
{ let __nm_s = a0.f_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3723395b::C0 => {
r_42 = k_strata_substrate_ui_fingerprinted_53114fbd(x_4);
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_7 = Tstrata_types_TenantOperationId { f_0: a1.clone() };
t_8 = k_std_map_get_086d788b_u(t_6, v_5, t_7);
{ let __nm_s = t_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_113152d7::C0 => {
r_41 = k_strata_substrate_ui_fingerprinted_53114fbd(x_4);
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_9 = __f0;
t_26 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_substrate_ui_operation_shape_29c57a22_u_l_10(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_27 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_28 = 0u64;
t_29 = (v_9.f_2.len() as u64);
'l_L_30: loop {
__nm_tick("strata.substrate.ui.operation_shape");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
{ let __v = (&*(t_26.clone()))(v_9.f_2[__nm_ix(t_28)].clone()); __nm_push("strata.substrate.ui.operation_shape", &mut t_27, __v); }
t_28 = (t_28).wrapping_add(1u64);
}
x_31 = t_27;
t_32 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_33 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_34 = k_std_map_empty_0cbb3f3c();
t_35 = k_strata_substrate_ui_operation_shape_29c57a22_u_k0b6919d9();
t_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1)) };
t_37 = k_std_map_insert_a965dc39_u(t_33, t_34, t_35, t_36);
t_38 = k_strata_substrate_ui_operation_shape_29c57a22_u_k65e43a0e();
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(x_31)) };
x_40 = k_std_map_insert_a965dc39_u(t_32, t_37, t_38, t_39);
r_41 = k_strata_substrate_ui_fingerprinted_53114fbd(x_40);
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
return r_42;
}

fn k_strata_substrate_ui_operation_shape_29c57a22_u_k0b6919d9__nm_init() -> Arc<String> {
return Arc::new(String::from("operation"));
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_k0b6919d9() -> Arc<String> { __nm_konst(15014188149410608024u64, "k_strata_substrate_ui_operation_shape_29c57a22_u_k0b6919d9", k_strata_substrate_ui_operation_shape_29c57a22_u_k0b6919d9__nm_init) }

fn k_strata_substrate_ui_operation_shape_29c57a22_u_k35180856__nm_init() -> Arc<String> {
return Arc::new(String::from("type"));
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_k35180856() -> Arc<String> { __nm_konst(2738907131499400186u64, "k_strata_substrate_ui_operation_shape_29c57a22_u_k35180856", k_strata_substrate_ui_operation_shape_29c57a22_u_k35180856__nm_init) }

fn k_strata_substrate_ui_operation_shape_29c57a22_u_k4925fcac__nm_init() -> Arc<String> {
return Arc::new(String::from("required"));
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_k4925fcac() -> Arc<String> { __nm_konst(6283808687724618278u64, "k_strata_substrate_ui_operation_shape_29c57a22_u_k4925fcac", k_strata_substrate_ui_operation_shape_29c57a22_u_k4925fcac__nm_init) }

fn k_strata_substrate_ui_operation_shape_29c57a22_u_k65e43a0e__nm_init() -> Arc<String> {
return Arc::new(String::from("inputs"));
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_k65e43a0e() -> Arc<String> { __nm_konst(1526038825070299369u64, "k_strata_substrate_ui_operation_shape_29c57a22_u_k65e43a0e", k_strata_substrate_ui_operation_shape_29c57a22_u_k65e43a0e__nm_init) }

fn k_strata_substrate_ui_operation_shape_29c57a22_u_kb7f28502__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_kb7f28502() -> Arc<String> { __nm_konst(16293651303130343703u64, "k_strata_substrate_ui_operation_shape_29c57a22_u_kb7f28502", k_strata_substrate_ui_operation_shape_29c57a22_u_kb7f28502__nm_init) }

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_l_10(mut cp_19: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_14: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_15: Arc<String> = Arc::new(String::new());
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_18: Arc<String> = Arc::new(String::new());
let mut t_20: Arc<String> = Arc::new(String::new());
let mut t_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_11 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_empty_0cbb3f3c();
t_15 = k_strata_substrate_ui_operation_shape_29c57a22_u_kb7f28502();
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a0.f_0)) };
t_17 = k_std_map_insert_a965dc39_u(t_13, t_14, t_15, t_16);
t_18 = k_strata_substrate_ui_operation_shape_29c57a22_u_k35180856();
t_20 = k_strata_substrate_ui_type_name_b2d3f04f_u(a0.f_1, cp_19);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_20)) };
t_22 = k_std_map_insert_a965dc39_u(t_12, t_17, t_18, t_21);
t_23 = k_strata_substrate_ui_operation_shape_29c57a22_u_k4925fcac();
t_24 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(a0.f_2)) };
t_25 = k_std_map_insert_a965dc39_u(t_11, t_22, t_23, t_24);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_25)) };
}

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
let mut t_0: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
t_0 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_0)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b() -> Tstd_Option_e3f30334 { __nm_konst(1937495893488090682u64, "k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b", k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b__nm_init) }

fn k_strata_substrate_ui_screen_view_access_087086f8_kdbead212__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_kdbead212() -> Arc<Vec<Arc<String>>> { __nm_konst(6364850162871727166u64, "k_strata_substrate_ui_screen_view_access_087086f8_kdbead212", k_strata_substrate_ui_screen_view_access_087086f8_kdbead212__nm_init) }

pub fn k_strata_substrate_ui_screen_view_access_087086f8_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_6: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_11: u8 = 0u8;
let mut r_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_13: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_14: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_15: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_16: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_17: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_18: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_19: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_20: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_21: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut x_22: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_23: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_24: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_25: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_26: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_27: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_29: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_30: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_31: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_32: u64 = 0u64;
let mut t_33: u64 = 0u64;
let mut t_35: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_36: u8 = 0u8;
let mut r_37: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_38: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_46: u8 = 0u8;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_49: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_50: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
let mut r_51: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
t_2 = cp_1.f_0.f_5.clone();
t_3 = k_strata_kernel_ui_elements_69a404f6(t_2);
t_4 = k_strata_substrate_ui_screen_view_access_087086f8_kdbead212();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
{ let __nm_s = t_6.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_10 = __f0;
t_11 = k_strata_types_ViewId_eq_65b841fe_u(v_10.f_1, a0.clone());
if (t_11) != 0 {
r_12 = { let mut __t = t_5; let __v = t_6.f_0; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_12 = t_5;
}
r_18 = r_12;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_13 = __f0;
r_18 = t_5;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_14 = __f0;
r_18 = t_5;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_15 = __f0;
r_18 = t_5;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_16 = __f0;
r_18 = t_5;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_17 = __f0;
r_18 = t_5;
}
_ => {
__nm_trap();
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
t_45 = { let __c0 = x_22; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_screen_view_access_087086f8_l_42(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_46 = k_std_array_any_2cbde623_u(t_45, x_19);
if (t_46) != 0 {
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
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_43, cp_44, a0);
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
let mut t_0: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_1: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_4: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_9: u8 = 0u8;
let mut r_10: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_11: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_12: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_13: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_14: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_15: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_16: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_18: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_19: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut x_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_21: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_22: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_23: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_24: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut r_25: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut x_26: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_27: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_28: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_29: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_30: u64 = 0u64;
let mut t_31: u64 = 0u64;
let mut t_33: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_34: u8 = 0u8;
let mut r_35: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut x_36: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: u8 = 0u8;
let mut t_43: Arc<dyn Fn(Arc<String>) -> u8> = (Arc::new(|_p0: Arc<String>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> u8>);
let mut t_44: u8 = 0u8;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_46: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_47: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_48: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
let mut r_49: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
t_0 = a0.f_0.f_5.clone();
t_1 = k_strata_kernel_ui_elements_69a404f6(t_0);
t_2 = k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82();
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_1.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_1[__nm_ix(t_5)].clone();
{ let __nm_s = t_4.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0;
t_9 = k_strata_types_ViewId_eq_65b841fe_u(v_8.f_1, a1.clone());
if (t_9) != 0 {
r_10 = { let mut __t = t_3; let __v = t_4.f_0; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_10 = t_3;
}
r_16 = r_10;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_11 = __f0;
r_16 = t_3;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_12 = __f0;
r_16 = t_3;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_13 = __f0;
r_16 = t_3;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_14 = __f0;
r_16 = t_3;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_15 = __f0;
r_16 = t_3;
}
_ => {
__nm_trap();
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
t_43 = { let __c0 = x_20; (Arc::new(move |_a0: Arc<String>| -> u8 { k_strata_substrate_ui_screen_view_access_087086f8_u_l_40(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> u8>) };
t_44 = k_std_array_any_2cbde623_u(t_43, x_17);
if (t_44) != 0 {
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
let mut t_0: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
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
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_41, cp_42, a0);
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ViewId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_2: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut t_10: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_11: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_13: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_14: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_15: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut x_16: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_17: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut v_18: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_21: Arc<String> = Arc::new(String::new());
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: Arc<String> = Arc::new(String::new());
let mut r_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_27: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_29: Arc<String> = Arc::new(String::new());
let mut t_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_32: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_33: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_34: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_35: Big = Big::default();
let mut t_36: Big = Big::default();
let mut t_37: u8 = 0u8;
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_39: Arc<String> = Arc::new(String::new());
let mut t_40: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_44: u64 = 0u64;
let mut t_45: u64 = 0u64;
let mut t_47: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_48: u8 = 0u8;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_50: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_51: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_52: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_53: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_54: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_55: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_56: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_59: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_60: Big = Big::default();
let mut t_61: Big = Big::default();
let mut t_62: u8 = 0u8;
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_64: Arc<String> = Arc::new(String::new());
let mut t_65: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_66: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_67: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_68: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_69: u64 = 0u64;
let mut t_70: u64 = 0u64;
let mut t_72: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_73: u8 = 0u8;
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_75: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_76: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_77: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_78: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_79: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_80: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_81: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_82: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_85: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_88: Arc<String> = Arc::new(String::new());
let mut t_89: u8 = 0u8;
let mut t_90: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_91: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_92: Arc<String> = Arc::new(String::new());
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_94: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_95: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_96: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_da988c1c_u(t_0, a0.f_9.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_97 = k_std_map_empty_0cbb3f3c();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_2 = __f0;
t_3 = k_std_map_entries_c42aab45(v_2.f_3);
t_4 = k_std_map_empty_0cbb3f3c();
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.ui.section_shapes");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.f_0.clone();
t_11 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_10);
if (t_11) != 0 {
t_12 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_13 = t_6.f_1.f_0.clone();
t_14 = k_std_map_get_44a7418e_u(t_12, a0.f_8.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_95 = t_5;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_15 = __f0;
x_16 = k_strata_substrate_ui_object_shape_e5001e25_u(a0.clone(), v_15.f_1, a2.clone());
t_17 = t_6.f_1.f_5.clone();
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_25 = x_16;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = k_strata_substrate_ui_section_shapes_4580cc46_u_k7c3fe38a();
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_18.f_0)) };
t_23 = k_std_map_insert_a965dc39_u(t_20, x_16, t_21, t_22);
t_24 = k_strata_substrate_ui_section_shapes_4580cc46_u_k91ea987c();
r_25 = k_std_map_remove_4051ab66_u(t_19, t_23, t_24);
}
_ => {
__nm_trap();
}
}
}
x_26 = r_25;
{ let __nm_s = v_15.f_8;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1397fb54::C0 => {
r_31 = x_26;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_27 = __f0;
t_28 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_29 = k_strata_substrate_ui_section_shapes_4580cc46_u_k17ad6050();
t_30 = k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e();
r_31 = k_std_map_insert_a965dc39_u(t_28, x_26, t_29, t_30);
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
t_33 = t_6.f_1.f_6.clone();
{ let __nm_s = t_33;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_56 = x_32;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_34 = __f0;
t_35 = k_std_map_size_b10a8f13(v_34.clone());
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
r_55 = x_32;
} else {
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_substrate_ui_section_shapes_4580cc46_u_k668ea351();
t_40 = k_std_map_entries_9d6fd27b(v_34);
t_41 = k_std_map_empty_0cbb3f3c();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.substrate.ui.section_shapes");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = t_43.f_1.f_0.clone();
t_48 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_47);
if (t_48) != 0 {
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = t_43.f_1.f_0.clone();
t_51 = t_43.f_1.f_1;
t_52 = k_strata_substrate_ui_lookup_shape_562970b8_u(a0.clone(), t_50, t_51);
r_53 = k_std_map_insert_a965dc39_u(t_49, t_42, t_43.f_0, t_52);
} else {
r_53 = t_42;
}
t_42 = r_53;
t_44 = (t_44).wrapping_add(1u64);
}
t_54 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_42)) };
r_55 = k_std_map_insert_a965dc39_u(t_38, x_32, t_39, t_54);
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
x_57 = r_56;
t_58 = t_6.f_1.f_7.clone();
{ let __nm_s = t_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_81 = x_57;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_59 = __f0;
t_60 = k_std_map_size_5c380548(v_59.clone());
t_61 = Big::S(0i64);
t_62 = __nm_beq(t_60, t_61);
if (t_62) != 0 {
r_80 = x_57;
} else {
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_substrate_ui_section_shapes_4580cc46_u_kead13cd6();
t_65 = k_std_map_entries_45c2102e(v_59);
t_66 = k_std_map_empty_0cbb3f3c();
t_67 = t_66;
t_69 = 0u64;
t_70 = (t_65.len() as u64);
'l_L_71: loop {
__nm_tick("strata.substrate.ui.section_shapes");
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = t_65[__nm_ix(t_69)].clone();
t_72 = t_68.f_1.f_0.clone();
t_73 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_72);
if (t_73) != 0 {
t_74 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_75 = t_68.f_1.f_0.clone();
t_76 = t_68.f_1.f_1;
t_77 = k_strata_substrate_ui_lookup_shape_562970b8_u(a0.clone(), t_75, t_76);
r_78 = k_std_map_insert_a965dc39_u(t_74, t_67, t_68.f_0, t_77);
} else {
r_78 = t_67;
}
t_67 = r_78;
t_69 = (t_69).wrapping_add(1u64);
}
t_79 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_67)) };
r_80 = k_std_map_insert_a965dc39_u(t_63, x_57, t_64, t_79);
}
r_81 = r_80;
}
_ => {
__nm_trap();
}
}
}
x_82 = r_81;
x_83 = k_strata_substrate_ui_fingerprinted_53114fbd(x_82);
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_86 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_87 = k_std_map_empty_0cbb3f3c();
t_88 = k_strata_substrate_ui_section_shapes_4580cc46_u_k0b6be630();
t_89 = t_6.f_1.f_4;
t_90 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_89)) };
t_91 = k_std_map_insert_a965dc39_u(t_86, t_87, t_88, t_90);
t_92 = k_strata_substrate_ui_section_shapes_4580cc46_u_k21743109();
t_93 = k_std_map_insert_a965dc39_u(t_85, t_91, t_92, x_83);
t_94 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_93)) };
r_95 = k_std_map_insert_a965dc39_u(t_84, t_5, t_6.f_0, t_94);
}
_ => {
__nm_trap();
}
}
}
r_96 = r_95;
} else {
r_96 = t_5;
}
t_5 = r_96;
t_7 = (t_7).wrapping_add(1u64);
}
r_97 = t_5;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k0b6be630__nm_init() -> Arc<String> {
return Arc::new(String::from("single"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k0b6be630() -> Arc<String> { __nm_konst(18086065854606282834u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k0b6be630", k_strata_substrate_ui_section_shapes_4580cc46_u_k0b6be630__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("int")))) };
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e() -> Tstrata_types_Json { __nm_konst(1650659879988694011u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e", k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k17ad6050__nm_init() -> Arc<String> {
return Arc::new(String::from("depth"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k17ad6050() -> Arc<String> { __nm_konst(3553021879734218486u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k17ad6050", k_strata_substrate_ui_section_shapes_4580cc46_u_k17ad6050__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k21743109__nm_init() -> Arc<String> {
return Arc::new(String::from("shape"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k21743109() -> Arc<String> { __nm_konst(4126136566137594286u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k21743109", k_strata_substrate_ui_section_shapes_4580cc46_u_k21743109__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k668ea351__nm_init() -> Arc<String> {
return Arc::new(String::from("marks"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k668ea351() -> Arc<String> { __nm_konst(7469626512405483440u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k668ea351", k_strata_substrate_ui_section_shapes_4580cc46_u_k668ea351__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k7c3fe38a__nm_init() -> Arc<String> {
return Arc::new(String::from("aggregate"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k7c3fe38a() -> Arc<String> { __nm_konst(5852072635858579011u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k7c3fe38a", k_strata_substrate_ui_section_shapes_4580cc46_u_k7c3fe38a__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_k91ea987c__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_k91ea987c() -> Arc<String> { __nm_konst(6293121811650874633u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_k91ea987c", k_strata_substrate_ui_section_shapes_4580cc46_u_k91ea987c__nm_init) }

fn k_strata_substrate_ui_section_shapes_4580cc46_u_kead13cd6__nm_init() -> Arc<String> {
return Arc::new(String::from("joins"));
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_kead13cd6() -> Arc<String> { __nm_konst(9205583844142563381u64, "k_strata_substrate_ui_section_shapes_4580cc46_u_kead13cd6", k_strata_substrate_ui_section_shapes_4580cc46_u_kead13cd6__nm_init) }

pub fn k_strata_substrate_ui_text_of_b355fb82(mut a0: Tstrata_types_Json) -> Tstd_Option_ac72a09a {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_5 = k_strata_substrate_ui_text_of_b355fb82_k42c15874();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0;
r_5 = k_strata_substrate_ui_text_of_b355fb82_k42c15874();
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0;
r_5 = k_strata_substrate_ui_text_of_b355fb82_k42c15874();
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0;
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0;
r_5 = k_strata_substrate_ui_text_of_b355fb82_k42c15874();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0;
r_5 = k_strata_substrate_ui_text_of_b355fb82_k42c15874();
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

fn k_strata_substrate_ui_text_of_b355fb82_k42c15874__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_ui_text_of_b355fb82_k42c15874() -> Tstd_Option_ac72a09a { __nm_konst(16034291494758406948u64, "k_strata_substrate_ui_text_of_b355fb82_k42c15874", k_strata_substrate_ui_text_of_b355fb82_k42c15874__nm_init) }

pub fn k_strata_substrate_ui_title_text_7650227e(mut a0: Arc<String>) -> Arc<dyn Fn(Tstrata_types_Json) -> Arc<String>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<String> { k_strata_substrate_ui_title_text_7650227e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<String>>) };
}

fn k_strata_substrate_ui_title_text_7650227e_ke922a8dc__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_ui_title_text_7650227e_ke922a8dc() -> Arc<String> { __nm_konst(1193127112233523246u64, "k_strata_substrate_ui_title_text_7650227e_ke922a8dc", k_strata_substrate_ui_title_text_7650227e_ke922a8dc__nm_init) }

pub fn k_strata_substrate_ui_title_text_7650227e_l_0(mut cp_2: Arc<String>, mut a0: Tstrata_types_Json) -> Arc<String> {
let mut t_1: Arc<String> = Arc::new(String::new());
let mut t_3: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
t_1 = k_strata_substrate_ui_title_text_7650227e_ke922a8dc();
t_3 = Tstd_Tuple2_c93ae201 { f_0: t_1, f_1: cp_2 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a0, t_3);
}

pub fn k_strata_substrate_ui_title_text_7650227e_u(mut a0: Arc<String>, mut a1: Tstrata_types_Json) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut t_1: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
t_0 = k_strata_substrate_ui_title_text_7650227e_u_k2bb21160();
t_1 = Tstd_Tuple2_c93ae201 { f_0: t_0, f_1: a0 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a1, t_1);
}

fn k_strata_substrate_ui_title_text_7650227e_u_k2bb21160__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_ui_title_text_7650227e_u_k2bb21160() -> Arc<String> { __nm_konst(12002156216634490011u64, "k_strata_substrate_ui_title_text_7650227e_u_k2bb21160", k_strata_substrate_ui_title_text_7650227e_u_k2bb21160__nm_init) }

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u(mut a0: Tstrata_types_Json, mut a1: Tstd_Tuple2_c93ae201) -> Arc<String> {
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: Big = Big::default();
let mut t_11: u64 = 0u64;
let mut x_12: Arc<String> = Arc::new(String::new());
let mut t_13: Arc<String> = Arc::new(String::new());
let mut x_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut t_16: u8 = 0u8;
let mut t_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u64 = 0u64;
let mut t_20: Arc<String> = Arc::new(String::new());
let mut x_21: Arc<String> = Arc::new(String::new());
let mut t_22: Big = Big::default();
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u64 = 0u64;
let mut x_26: Arc<String> = Arc::new(String::new());
let mut t_27: Tstd_Tuple2_f5a56ca7 = Tstd_Tuple2_f5a56ca7::__nm_zero();
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_29: u8 = 0u8;
let mut v_30: Arc<String> = Arc::new(String::new());
let mut v_31: Arc<String> = Arc::new(String::new());
let mut v_32: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_33: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_34: Arc<String> = Arc::new(String::new());
let mut x_35: Arc<String> = Arc::new(String::new());
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: Big = Big::default();
let mut t_42: Big = Big::default();
let mut t_43: Big = Big::default();
let mut t_44: Big = Big::default();
let mut t_45: u64 = 0u64;
let mut x_46: Arc<String> = Arc::new(String::new());
let mut t_47: Arc<String> = Arc::new(String::new());
let mut t_48: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_49: Arc<String> = Arc::new(String::new());
let mut r_50: Arc<String> = Arc::new(String::new());
let mut tcp_a0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut tcp_a1: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0");
t_0 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_kc2751021();
x_1 = k_std_str_find_f01bda8b_u(a1.f_1.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
r_50 = __nm_cat(a1.f_0, &*{a1.f_1});
} else {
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
__nm_Tstrata_types_Json::C0 => {
r_34 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_29 = __f0;
r_34 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1();
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_30 = __f0;
r_34 = v_30;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_31 = __f0;
r_34 = v_31;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_32 = __f0;
r_34 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_33 = __f0;
r_34 = k_strata_substrate_ui_title_text_loop0_1105fe05_u_k50ed7de1();
}
_ => {
__nm_trap();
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
let mut t_0: Arc<String> = Arc::new(String::new());
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut v_4: u8 = 0u8;
let mut v_5: Arc<String> = Arc::new(String::new());
let mut v_6: Arc<String> = Arc::new(String::new());
let mut v_7: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_10: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_12: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_14: u8 = 0u8;
let mut v_15: Arc<String> = Arc::new(String::new());
let mut v_16: Arc<String> = Arc::new(String::new());
let mut v_17: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_20: Big = Big::default();
let mut t_21: Big = Big::default();
let mut t_22: u64 = 0u64;
let mut t_23: Arc<String> = Arc::new(String::new());
let mut t_24: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: u64 = 0u64;
let mut t_36: Arc<String> = Arc::new(String::new());
let mut t_37: Tstd_Tuple2_f5a56ca7 = Tstd_Tuple2_f5a56ca7::__nm_zero();
let mut r_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut tcp_a0: Tstd_Tuple2_f5a56ca7 = Tstd_Tuple2_f5a56ca7::__nm_zero();
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0/loop0");
t_0 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k9ddfae59();
x_1 = k_std_str_find_f01bda8b_u(a0.f_1.clone(), t_0);
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_13 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_4 = __f0;
r_13 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_5 = __f0;
r_13 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_6 = __f0;
r_13 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_7 = __f0;
r_13 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_std_map_get_a108ffd7_u(t_9, v_8, a0.f_1);
{ let __nm_s = t_10;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_12 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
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
__nm_trap();
}
}
}
r_38 = r_13;
} else {
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_27 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_14 = __f0;
r_27 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_15 = __f0;
r_27 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_16 = __f0;
r_27 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_17 = __f0;
r_27 = k_strata_substrate_ui_title_text_loop0_loo_4198c237_k7cbad943();
}
__nm_Tstrata_types_Json::C5(__f0) => {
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
__nm_trap();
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

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_substrate_ui_Narrow) -> Arc<String> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<String> = Arc::new(String::new());
let mut t_4: Arc<String> = Arc::new(String::new());
let mut t_5: Arc<String> = Arc::new(String::new());
let mut r_6: Arc<String> = Arc::new(String::new());
let mut v_7: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_8: Arc<String> = Arc::new(String::new());
let mut t_9: Arc<String> = Arc::new(String::new());
let mut t_10: Arc<String> = Arc::new(String::new());
let mut t_11: Arc<String> = Arc::new(String::new());
let mut v_12: Arc<Vec<Arc<String>>> = Arc::new(Vec::new());
let mut v_13: u64 = 0u64;
let mut v_14: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_15: Arc<String> = Arc::new(String::new());
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_FieldType::C0 => {
r_15 = k_strata_substrate_ui_type_name_b2d3f04f_u_k2c26d3fc();
}
__nm_Tstrata_types_FieldType::C1 => {
r_15 = k_strata_substrate_ui_type_name_b2d3f04f_u_k8b742ca9();
}
__nm_Tstrata_types_FieldType::C2 => {
r_15 = k_strata_substrate_ui_type_name_b2d3f04f_u_k39846b1d();
}
__nm_Tstrata_types_FieldType::C3 => {
r_15 = k_strata_substrate_ui_type_name_b2d3f04f_u_kb42f334b();
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0;
v_1 = __f1;
t_2 = k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(a1, v_0.clone());
if (t_2) != 0 {
t_3 = k_strata_substrate_ui_type_name_b2d3f04f_u_kad862e44();
t_4 = __nm_cat(t_3, &*{v_0.f_0});
t_5 = k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760();
r_6 = __nm_cat(t_4, &*{t_5});
} else {
r_6 = k_strata_substrate_ui_type_name_b2d3f04f_u_k08b2dfa4();
}
r_15 = r_6;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_7 = __f0;
t_8 = k_strata_substrate_ui_type_name_b2d3f04f_u_k70fff0e5();
t_9 = k_strata_substrate_ui_type_name_b2d3f04f_u(v_7, a1);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760();
r_15 = __nm_cat(t_10, &*{t_11});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_12 = __f0;
v_13 = __f1;
v_14 = __f2;
r_15 = k_strata_substrate_ui_type_name_b2d3f04f_u_k8f1e83f8();
}
__nm_Tstrata_types_FieldType::C7 => {
r_15 = k_strata_substrate_ui_type_name_b2d3f04f_u_k395288da();
}
_ => {
__nm_trap();
}
}
}
return r_15;
}

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k08b2dfa4__nm_init() -> Arc<String> {
return Arc::new(String::from("ref"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k08b2dfa4() -> Arc<String> { __nm_konst(15027015845016394894u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k08b2dfa4", k_strata_substrate_ui_type_name_b2d3f04f_u_k08b2dfa4__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k2c26d3fc__nm_init() -> Arc<String> {
return Arc::new(String::from("str"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k2c26d3fc() -> Arc<String> { __nm_konst(5033536253093700221u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k2c26d3fc", k_strata_substrate_ui_type_name_b2d3f04f_u_k2c26d3fc__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k395288da__nm_init() -> Arc<String> {
return Arc::new(String::from("language"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k395288da() -> Arc<String> { __nm_konst(17641772825650590088u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k395288da", k_strata_substrate_ui_type_name_b2d3f04f_u_k395288da__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k39846b1d__nm_init() -> Arc<String> {
return Arc::new(String::from("bool"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k39846b1d() -> Arc<String> { __nm_konst(15464710860872422780u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k39846b1d", k_strata_substrate_ui_type_name_b2d3f04f_u_k39846b1d__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k70fff0e5__nm_init() -> Arc<String> {
return Arc::new(String::from("list<"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k70fff0e5() -> Arc<String> { __nm_konst(11024114999005601630u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k70fff0e5", k_strata_substrate_ui_type_name_b2d3f04f_u_k70fff0e5__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k8b742ca9__nm_init() -> Arc<String> {
return Arc::new(String::from("int"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k8b742ca9() -> Arc<String> { __nm_konst(3719567306297857029u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k8b742ca9", k_strata_substrate_ui_type_name_b2d3f04f_u_k8b742ca9__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k8f1e83f8__nm_init() -> Arc<String> {
return Arc::new(String::from("file"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k8f1e83f8() -> Arc<String> { __nm_konst(5173390652752451693u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k8f1e83f8", k_strata_substrate_ui_type_name_b2d3f04f_u_k8f1e83f8__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760__nm_init() -> Arc<String> {
return Arc::new(String::from(">"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760() -> Arc<String> { __nm_konst(14232733403572407992u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760", k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_kad862e44__nm_init() -> Arc<String> {
return Arc::new(String::from("ref<"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_kad862e44() -> Arc<String> { __nm_konst(6538357215022959970u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_kad862e44", k_strata_substrate_ui_type_name_b2d3f04f_u_kad862e44__nm_init) }

fn k_strata_substrate_ui_type_name_b2d3f04f_u_kb42f334b__nm_init() -> Arc<String> {
return Arc::new(String::from("time"));
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u_kb42f334b() -> Arc<String> { __nm_konst(7787960097662942721u64, "k_strata_substrate_ui_type_name_b2d3f04f_u_kb42f334b", k_strata_substrate_ui_type_name_b2d3f04f_u_kb42f334b__nm_init) }

pub fn k_strata_substrate_ui_with_shape_67235d9d_u(mut a0: Tstrata_types_Json, mut a1: Tstrata_types_Json) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<String> = Arc::new(String::new());
let mut v_2: Arc<String> = Arc::new(String::new());
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>);
let mut t_6: Arc<String> = Arc::new(String::new());
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_8 = k_strata_substrate_ui_with_shape_67235d9d_u_k582dad3e();
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(v_1)) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(v_3)) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0;
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_6 = k_strata_substrate_ui_with_shape_67235d9d_u_k82c748ec();
t_7 = k_std_map_insert_a965dc39_u(t_5, v_4, t_6, a1);
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_7)) };
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

fn k_strata_substrate_ui_with_shape_67235d9d_u_k582dad3e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_substrate_ui_with_shape_67235d9d_u_k582dad3e() -> Tstrata_types_Json { __nm_konst(11946236583070110414u64, "k_strata_substrate_ui_with_shape_67235d9d_u_k582dad3e", k_strata_substrate_ui_with_shape_67235d9d_u_k582dad3e__nm_init) }

fn k_strata_substrate_ui_with_shape_67235d9d_u_k82c748ec__nm_init() -> Arc<String> {
return Arc::new(String::from("shape"));
}

pub fn k_strata_substrate_ui_with_shape_67235d9d_u_k82c748ec() -> Arc<String> { __nm_konst(1640559120768851814u64, "k_strata_substrate_ui_with_shape_67235d9d_u_k82c748ec", k_strata_substrate_ui_with_shape_67235d9d_u_k82c748ec__nm_init) }

