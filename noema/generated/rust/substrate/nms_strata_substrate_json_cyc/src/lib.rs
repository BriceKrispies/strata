#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_std_array::*;
use nms_std_char_cyc_1::*;
use nms_std_char_cyc_2::*;
use nms_std_char_cyc_3::*;
use nms_std_char_cyc_4::*;
use nms_std_char_cyc_5::*;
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
pub f_1: Arc<str>,
}

impl Tstrata_substrate_product_BundleError {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_BundleError { f_0: Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) }, f_1: Arc::<str>::from("") } }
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
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Tstd_Option_85a400cc,
pub f_3: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>,
pub f_4: Tstd_Option_dc91a3d8,
}

impl Tstrata_substrate_product_InstalledRecord {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_InstalledRecord { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) }, f_3: Arc::new(Vec::new()), f_4: Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) } } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_OwnedEntity {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
}

impl Tstrata_substrate_product_OwnedEntity {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_OwnedEntity { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from("") } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_product_PlatformRange {
pub f_0: Arc<str>,
pub f_1: Tstd_Option_ac72a09a,
}

impl Tstrata_substrate_product_PlatformRange {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_PlatformRange { f_0: Arc::<str>::from(""), f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Definition { f_0: Tstrata_substrate_ui_Manifest { f_0: Arc::<str>::from(""), f_1: 0u64, f_2: Arc::new(Vec::new()) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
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
pub f_0: Arc<str>,
pub f_1: u64,
pub f_2: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>,
}

impl Tstrata_substrate_ui_Manifest {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Manifest { f_0: Arc::<str>::from(""), f_1: 0u64, f_2: Arc::new(Vec::new()) } }
}

#[derive(Clone)]
pub struct Tstrata_substrate_ui_ManifestEntry {
pub f_0: Arc<str>,
pub f_1: Arc<str>,
pub f_2: Arc<str>,
pub f_3: Tstd_Option_ac72a09a,
pub f_4: Tstd_Option_ac72a09a,
pub f_5: Tstd_Option_ac72a09a,
pub f_6: Tstd_Option_ac72a09a,
pub f_7: Tstd_Option_ac72a09a,
pub f_8: Tstd_Option_fc93d43d,
}

impl Tstrata_substrate_ui_ManifestEntry {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_ManifestEntry { f_0: Arc::<str>::from(""), f_1: Arc::<str>::from(""), f_2: Arc::<str>::from(""), f_3: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_4: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_5: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_6: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_7: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_8: Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) } } }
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
pub fn __nm_zero() -> Self { Tstrata_substrate_ui_Viewer { f_0: Tstrata_types_TenantState { f_0: Tstrata_types_TenantId { f_0: Arc::<str>::from("") }, f_1: Arc::<str>::from(""), f_2: Tstrata_types_StateRevision { f_0: 0u64 }, f_3: 0u64, f_4: 0u64, f_5: Tstrata_types_TenantSchema { f_0: Tstrata_types_SchemaVersion { f_0: 0u64 }, f_1: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Option_d6ed177d { v: Arc::new(__nm_Tstd_Option_d6ed177d::C0) }, f_4: Tstd_Option_c530722e { v: Arc::new(__nm_Tstd_Option_c530722e::C0) }, f_5: Tstd_Option_e14a480e { v: Arc::new(__nm_Tstd_Option_e14a480e::C0) }, f_6: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Option_ebc7eed1 { v: Arc::new(__nm_Tstd_Option_ebc7eed1::C0) }, f_11: Tstd_Option_cd1e9084 { v: Arc::new(__nm_Tstd_Option_cd1e9084::C0) }, f_12: Tstd_Option_3723395b { v: Arc::new(__nm_Tstd_Option_3723395b::C0) }, f_13: Tstd_Option_d569fa66 { v: Arc::new(__nm_Tstd_Option_d569fa66::C0) }, f_14: Tstd_Option_036c948e { v: Arc::new(__nm_Tstd_Option_036c948e::C0) }, f_15: Tstd_Option_65b8b3a0 { v: Arc::new(__nm_Tstd_Option_65b8b3a0::C0) }, f_16: Tstd_Option_4aadd276 { v: Arc::new(__nm_Tstd_Option_4aadd276::C0) }, f_17: Tstd_Option_08182db2 { v: Arc::new(__nm_Tstd_Option_08182db2::C0) }, f_18: Tstd_Option_b7b7d024 { v: Arc::new(__nm_Tstd_Option_b7b7d024::C0) }, f_19: Tstd_Option_7acb0ed7 { v: Arc::new(__nm_Tstd_Option_7acb0ed7::C0) }, f_20: Tstd_Option_edc7e578 { v: Arc::new(__nm_Tstd_Option_edc7e578::C0) }, f_21: Tstd_Option_5ecd551b { v: Arc::new(__nm_Tstd_Option_5ecd551b::C0) }, f_22: Tstd_Option_ad3387a8 { v: Arc::new(__nm_Tstd_Option_ad3387a8::C0) }, f_23: Tstd_Option_8d0e0e39 { v: Arc::new(__nm_Tstd_Option_8d0e0e39::C0) }, f_24: Tstd_Option_a89b1db4 { v: Arc::new(__nm_Tstd_Option_a89b1db4::C0) } }, f_6: Tstd_Map_b4c7e4e8 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_4bb70482 { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Option_f1560149 { v: Arc::new(__nm_Tstd_Option_f1560149::C0) }, f_9: Tstd_Option_7f437f1b { v: Arc::new(__nm_Tstd_Option_7f437f1b::C0) }, f_10: Tstd_Option_ac97cff9 { v: Arc::new(__nm_Tstd_Option_ac97cff9::C0) } }, f_1: Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C0) }, f_2: 0u8, f_3: Tstd_Option_1e1b3699 { v: Arc::new(__nm_Tstd_Option_1e1b3699::C0) } } }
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
t_0 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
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

pub fn k_std_array_merge_d23d3c2f_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>, mut a2: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut x_0: Big = Big::default();
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: Big = Big::default();
let mut t_4: Arc<Vec<Big>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut t_8: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut t_11: u64 = 0u64;
let mut t_13: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_14: Big = Big::default();
let mut t_15: Big = Big::default();
let mut x_16: Big = Big::default();
let mut t_17: Big = Big::default();
let mut t_18: u8 = 0u8;
let mut t_19: Big = Big::default();
let mut t_20: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_21: Big = Big::default();
let mut t_22: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_23: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_24: u8 = 0u8;
let mut t_25: Big = Big::default();
let mut t_26: Big = Big::default();
let mut t_27: Big = Big::default();
let mut t_28: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_29: Big = Big::default();
let mut t_30: Big = Big::default();
let mut t_31: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_33: Big = Big::default();
let mut t_34: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_35: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Tstd_Ordering { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>);
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_39: Tstd_Ordering = Tstd_Ordering::__nm_zero();
let mut t_40: Big = Big::default();
let mut t_41: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_42: Big = Big::default();
let mut t_43: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_44: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_52: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: Big = Big::default();
let mut t_56: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_57: Big = Big::default();
let mut t_58: Big = Big::default();
let mut t_59: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_60: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut r_61: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut r_62: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
let mut r_63: Tstd_Tuple2_8e050a9b = Tstd_Tuple2_8e050a9b::__nm_zero();
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
x_1 = __nm_bofu((((a2.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_badd(x_0.clone(), x_1.clone());
t_4 = k_std_array_range_b5e8a0dd_u(t_2, t_3);
t_5 = Big::S(0i64);
t_6 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
t_7 = Tstd_Tuple2_8e050a9b { f_0: t_5, f_1: t_6 };
t_8 = t_7;
t_10 = 0u64;
t_11 = (t_4.len() as u64);
'l_L_12: loop {
__nm_tick("std.array.merge");
if ((((t_10) >= (t_11)) as u8)) != 0 {
break 'l_L_12;
} else {
}
t_9 = t_4[__nm_ix(t_10)].clone();
t_13 = t_8.f_1.clone();
t_14 = __nm_bofu((((t_13.len() as u64)) as u128));
t_15 = t_8.f_0.clone();
x_16 = __nm_bsub(t_14, t_15);
t_17 = t_8.f_0.clone();
t_18 = __nm_ble(x_0.clone(), t_17);
if (t_18) != 0 {
t_19 = t_8.f_0.clone();
t_20 = t_8.f_1.clone();
t_21 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_21, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_22 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_23 = { let mut __t = t_20; let __v = t_22; __nm_push("std.array.merge", &mut __t, __v); __t };
r_63 = Tstd_Tuple2_8e050a9b { f_0: t_19, f_1: t_23 };
} else {
t_24 = __nm_ble(x_1.clone(), x_16.clone());
if (t_24) != 0 {
t_25 = t_8.f_0.clone();
t_26 = Big::S(1i64);
t_27 = __nm_badd(t_25, t_26);
t_28 = t_8.f_1.clone();
t_29 = t_8.f_0.clone();
t_30 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_30, t_29.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_31 = a1[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
t_32 = { let mut __t = t_28; let __v = t_31; __nm_push("std.array.merge", &mut __t, __v); __t };
r_62 = Tstd_Tuple2_8e050a9b { f_0: t_27, f_1: t_32 };
} else {
t_33 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_33, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_34 = a2[__nm_ix(((__nm_btos(x_16.clone())) as u64))].clone();
t_35 = (&*(a0.clone()))(t_34);
t_36 = t_8.f_0.clone();
t_37 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_36.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_38 = a1[__nm_ix(((__nm_btos(t_36)) as u64))].clone();
t_39 = (&*(t_35))(t_38);
{ let __nm_s = t_39;
match &*__nm_s.v {
__nm_Tstd_Ordering::C0 => {
t_40 = t_8.f_0.clone();
t_41 = t_8.f_1.clone();
t_42 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_16.clone(), Big::S(0i64))) | (__nm_ble(t_42, x_16.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_43 = a2[__nm_ix(((__nm_btos(x_16)) as u64))].clone();
t_44 = { let mut __t = t_41; let __v = t_43; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_8e050a9b { f_0: t_40, f_1: t_44 };
}
__nm_Tstd_Ordering::C1 => {
t_45 = t_8.f_0.clone();
t_46 = Big::S(1i64);
t_47 = __nm_badd(t_45, t_46);
t_48 = t_8.f_1.clone();
t_49 = t_8.f_0.clone();
t_50 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_49.clone(), Big::S(0i64))) | (__nm_ble(t_50, t_49.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_51 = a1[__nm_ix(((__nm_btos(t_49)) as u64))].clone();
t_52 = { let mut __t = t_48; let __v = t_51; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_8e050a9b { f_0: t_47, f_1: t_52 };
}
__nm_Tstd_Ordering::C2 => {
t_53 = t_8.f_0.clone();
t_54 = Big::S(1i64);
t_55 = __nm_badd(t_53, t_54);
t_56 = t_8.f_1.clone();
t_57 = t_8.f_0.clone();
t_58 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_57.clone(), Big::S(0i64))) | (__nm_ble(t_58, t_57.clone())))) != 0 {
__nm_fail("std.array.merge", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_59 = a1[__nm_ix(((__nm_btos(t_57)) as u64))].clone();
t_60 = { let mut __t = t_56; let __v = t_59; __nm_push("std.array.merge", &mut __t, __v); __t };
r_61 = Tstd_Tuple2_8e050a9b { f_0: t_55, f_1: t_60 };
}
_ => {
__nm_trap();
}
}
}
r_62 = r_61;
}
r_63 = r_62;
}
t_8 = r_63;
t_10 = (t_10).wrapping_add(1u64);
}
return t_8.f_1.clone();
}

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
__nm_fail("std.array.sort", &*(Arc::<str>::from("division by zero")));
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_c01fad24_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*(Arc::<str>::from("array: out of bounds")));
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

pub fn k_strata_kernel_json_str_array_24b5415f_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<str>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<str> {
let mut t_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: u64 = 0u64;
let mut t_2: u64 = 0u64;
t_0 = Arc::new(Vec::<Arc<str>>::new());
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
return k_strata_kernel_json_str_join_b483ab00_u(t_0, Arc::<str>::from("["), Arc::<str>::from("]"));
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174(mut a0: Tstrata_substrate_product_InstalledRecord) -> Arc<str> {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut x_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_11: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut v_12: Tstrata_substrate_product_PlatformRange = Tstrata_substrate_product_PlatformRange::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_17: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<str>> = (Arc::new(|_p0: Tstrata_substrate_product_OwnedEntity| -> Arc<str> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<str>>);
let mut t_18: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut x_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_23: u64 = 0u64;
let mut t_24: Arc<dyn Fn(u64) -> Tstrata_types_Json> = (Arc::new(|_p0: u64| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>);
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut r_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_28: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_via_633b9aef_u(t_1, t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("\"product\":")), &*(t_3));
x_5 = { let mut __t = x_0; let __v = t_4; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_str_via_633b9aef_u(t_6, t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("\"version\":")), &*(t_8));
x_10 = { let mut __t = x_5; let __v = t_9; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
t_11 = a0.f_2.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstd_Option_85a400cc::C0 => {
r_15 = x_10;
}
__nm_Tstd_Option_85a400cc::C1(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_substrate_json_str_product_Platfo_8e2a1526(v_12);
t_14 = __nm_cat(&*(Arc::<str>::from("\"platform\":")), &*(t_13));
r_15 = { let mut __t = x_10; let __v = t_14; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_16 = r_15;
t_17 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<str> { k_strata_substrate_json_str_product_OwnedE_54eb1dbb(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<str>>) };
t_18 = a0.f_3.clone();
t_19 = k_strata_kernel_json_str_array_24b5415f_u(t_17, t_18);
t_20 = __nm_cat(&*(Arc::<str>::from("\"owns\":")), &*(t_19));
x_21 = { let mut __t = x_16; let __v = t_20; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
t_22 = a0.f_4.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_27 = x_21;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_25 = k_strata_kernel_json_str_via_557ae7ec_u(t_24, v_23);
t_26 = __nm_cat(&*(Arc::<str>::from("\"schema-version\":")), &*(t_25));
r_27 = { let mut __t = x_21; let __v = t_26; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_28 = r_27;
return k_strata_kernel_json_str_join_b483ab00_u(x_28, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<str> {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut x_10: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_via_633b9aef_u(t_1, t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("\"kind\":")), &*(t_3));
x_5 = { let mut __t = x_0; let __v = t_4; __nm_push("strata.substrate.json.str.product.OwnedEntity", &mut __t, __v); __t };
t_6 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_7 = a0.f_1.clone();
t_8 = k_strata_kernel_json_str_via_633b9aef_u(t_6, t_7);
t_9 = __nm_cat(&*(Arc::<str>::from("\"id\":")), &*(t_8));
x_10 = { let mut __t = x_5; let __v = t_9; __nm_push("strata.substrate.json.str.product.OwnedEntity", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_10, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526(mut a0: Tstrata_substrate_product_PlatformRange) -> Arc<str> {
let mut x_0: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_1: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut x_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut r_11: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_12: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
x_0 = Arc::new(Vec::<Arc<str>>::new());
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_via_633b9aef_u(t_1, t_2);
t_4 = __nm_cat(&*(Arc::<str>::from("\"min\":")), &*(t_3));
x_5 = { let mut __t = x_0; let __v = t_4; __nm_push("strata.substrate.json.str.product.PlatformRange", &mut __t, __v); __t };
t_6 = a0.f_1.clone();
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_11 = x_5;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_9 = k_strata_kernel_json_str_via_633b9aef_u(t_8, v_7);
t_10 = __nm_cat(&*(Arc::<str>::from("\"below\":")), &*(t_9));
r_11 = { let mut __t = x_5; let __v = t_10; __nm_push("strata.substrate.json.str.product.PlatformRange", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_12 = r_11;
return k_strata_kernel_json_str_join_b483ab00_u(x_12, Arc::<str>::from("{"), Arc::<str>::from("}"));
}

pub fn k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(mut a0: Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json {
let mut x_0: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_1: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_2: Arc<str> = Arc::<str>::from("");
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_9: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_12: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_13: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_17: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_42: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_43: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut v_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_46: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_47: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_48: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_49: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
x_0 = k_std_map_empty_0cbb3f3c();
t_1 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_2 = a0.f_0.clone();
t_3 = k_strata_kernel_json_str_a5e0b490(t_2);
x_4 = k_std_map_insert_a965dc39_u(t_1, x_0, Arc::<str>::from("kind"), t_3);
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = a0.f_1.clone();
t_7 = k_strata_kernel_json_str_a5e0b490(t_6);
x_8 = k_std_map_insert_a965dc39_u(t_5, x_4, Arc::<str>::from("id"), t_7);
t_9 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_10 = a0.f_2.clone();
t_11 = k_strata_kernel_json_str_a5e0b490(t_10);
x_12 = k_std_map_insert_a965dc39_u(t_9, x_8, Arc::<str>::from("hash"), t_11);
t_13 = a0.f_3.clone();
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_17 = x_12;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = k_strata_kernel_json_str_a5e0b490(v_14);
r_17 = k_std_map_insert_a965dc39_u(t_15, x_12, Arc::<str>::from("route"), t_16);
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = a0.f_4.clone();
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_23 = x_18;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = k_strata_kernel_json_str_a5e0b490(v_20);
r_23 = k_std_map_insert_a965dc39_u(t_21, x_18, Arc::<str>::from("view"), t_22);
}
_ => {
__nm_trap();
}
}
}
x_24 = r_23;
t_25 = a0.f_5.clone();
{ let __nm_s = t_25;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_29 = x_24;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_26 = __f0.clone();
t_27 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_28 = k_strata_kernel_json_str_a5e0b490(v_26);
r_29 = k_std_map_insert_a965dc39_u(t_27, x_24, Arc::<str>::from("title"), t_28);
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
t_31 = a0.f_6.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = k_strata_kernel_json_str_a5e0b490(v_32);
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("layout"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = a0.f_7.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_41 = x_36;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_38 = __f0.clone();
t_39 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_40 = k_strata_kernel_json_str_a5e0b490(v_38);
r_41 = k_std_map_insert_a965dc39_u(t_39, x_36, Arc::<str>::from("auth"), t_40);
}
_ => {
__nm_trap();
}
}
}
x_42 = r_41;
t_43 = a0.f_8.clone();
{ let __nm_s = t_43;
match &*__nm_s.v {
__nm_Tstd_Option_fc93d43d::C0 => {
r_48 = x_42;
}
__nm_Tstd_Option_fc93d43d::C1(__f0) => {
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_46 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_47 = k_strata_kernel_json_array_fdd6fec1_u(t_46, v_44);
r_48 = k_std_map_insert_a965dc39_u(t_45, x_42, Arc::<str>::from("query"), t_47);
}
_ => {
__nm_trap();
}
}
}
x_49 = r_48;
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_49)) };
}

pub fn k_strata_substrate_product_BundleError_inv_c219b889(mut a0: Arc<str>) -> Tstrata_substrate_product_BundleError {
let mut t_0: Tstrata_substrate_product_BundleErrorKind = Tstrata_substrate_product_BundleErrorKind::__nm_zero();
t_0 = Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) };
return Tstrata_substrate_product_BundleError { f_0: t_0, f_1: a0 };
}

pub fn k_strata_substrate_product_InstalledRecord_0a21f865(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<str> = Arc::<str>::from("");
t_0 = k_strata_substrate_json_str_product_Instal_1f7d1174(a0);
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_0)) };
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>) -> Tstd_Option_dd6e64c0 {
let mut t_0: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_1: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_2: Tstd_Option_a250239d = Tstd_Option_a250239d::__nm_zero();
let mut v_3: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_4: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstd_Option_eecd993a = Tstd_Option_eecd993a::__nm_zero();
let mut v_8: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_11: Tstrata_substrate_product_PlatformRange = Tstrata_substrate_product_PlatformRange::__nm_zero();
let mut r_12: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut t_13: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_24: Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity> = (Arc::new(|_p0: Tstrata_types_EntityRef| -> Tstrata_substrate_product_OwnedEntity { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity>);
let mut t_25: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut v_30: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_31: u64 = 0u64;
let mut r_32: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut t_33: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_34: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_35: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_36: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a1);
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_1 = __f0.clone();
t_2 = k_strata_kernel_products_get_a404526c_u(a0, v_1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_a250239d::C0 => {
r_34 = Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) };
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_0.clone();
t_5 = t_4.f_0.clone();
t_6 = v_3.f_1.clone();
t_7 = v_3.f_2.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_eecd993a::C0 => {
r_12 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_0.clone();
t_10 = v_8.f_1.clone();
t_11 = Tstrata_substrate_product_PlatformRange { f_0: t_9, f_1: t_10 };
r_12 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C1(t_11)) };
}
_ => {
__nm_trap();
}
}
}
t_13 = v_3.f_3.clone();
t_24 = { (Arc::new(move |_a0: Tstrata_types_EntityRef| -> Tstrata_substrate_product_OwnedEntity { k_strata_substrate_product_InstalledRecord_3a26176f_u_l_14(_a0) }) as Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity>) };
t_25 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
t_26 = 0u64;
t_27 = (t_13.len() as u64);
'l_L_28: loop {
__nm_tick("strata.substrate.product.InstalledRecord.of");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
{ let __v = (&*(t_24.clone()))(t_13[__nm_ix(t_26)].clone()); __nm_push("strata.substrate.product.InstalledRecord.of", &mut t_25, __v); }
t_26 = (t_26).wrapping_add(1u64);
}
t_29 = v_3.f_4.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstd_Option_5fb31810::C0 => {
r_32 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) };
}
__nm_Tstd_Option_5fb31810::C1(__f0) => {
v_30 = __f0.clone();
t_31 = v_30.f_0.clone();
r_32 = Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C1(t_31)) };
}
_ => {
__nm_trap();
}
}
}
t_33 = Tstrata_substrate_product_InstalledRecord { f_0: t_5, f_1: t_6, f_2: r_12, f_3: t_25, f_4: r_32 };
r_34 = Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C1(t_33)) };
}
_ => {
__nm_trap();
}
}
}
r_36 = r_34;
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_36;
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u_l_14(mut a0: Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity {
let mut t_15: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_17: u8 = 0u8;
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
t_15 = a0.f_0.clone();
t_16 = k_strata_kernel_json_types_EntityKind_855dc9bb(t_15);
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_22 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_17 = __f0.clone();
r_22 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_18 = __f0.clone();
r_22 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_19 = __f0.clone();
r_22 = v_19;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_20 = __f0.clone();
r_22 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_21 = __f0.clone();
r_22 = Arc::<str>::from("");
}
_ => {
__nm_trap();
}
}
}
t_23 = a0.f_1.clone();
return Tstrata_substrate_product_OwnedEntity { f_0: r_22, f_1: t_23 };
}

pub fn k_strata_substrate_product_InstalledRecord_a063514f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> {
let mut t_0: Arc<Vec<Tstrata_types_InstalledProduct>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_substrate_product_InstalledRecord>> = Arc::new(Vec::new());
let mut t_2: Arc<Vec<Tstrata_substrate_product_InstalledRecord>> = Arc::new(Vec::new());
let mut t_3: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstd_Option_dd6e64c0 = Tstd_Option_dd6e64c0::__nm_zero();
let mut v_10: Tstrata_substrate_product_InstalledRecord = Tstrata_substrate_product_InstalledRecord::__nm_zero();
let mut r_11: Arc<Vec<Tstrata_substrate_product_InstalledRecord>> = Arc::new(Vec::new());
t_0 = k_strata_kernel_products_list_1dc62269(a0.clone());
t_1 = Arc::new(Vec::<Tstrata_substrate_product_InstalledRecord>::new());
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
t_7 = t_3.f_0.clone();
t_8 = t_7.f_0.clone();
t_9 = k_strata_substrate_product_InstalledRecord_3a26176f_u(a0.clone(), t_8);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstd_Option_dd6e64c0::C0 => {
r_11 = t_2;
}
__nm_Tstd_Option_dd6e64c0::C1(__f0) => {
v_10 = __f0.clone();
r_11 = { let mut __t = t_2; let __v = v_10; __nm_push("strata.substrate.product.InstalledRecord.all", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
t_2 = r_11;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_d7f4570e {
let mut t_0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut t_3: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut t_4: Tstrata_substrate_product_OwnedEntity = Tstrata_substrate_product_OwnedEntity::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut v_10: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_11: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut v_12: Arc<str> = Arc::<str>::from("");
let mut r_13: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut v_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstrata_types_Result_815ecb07 = Tstrata_types_Result_815ecb07::__nm_zero();
let mut v_16: Arc<Vec<Tstrata_types_EntityRef>> = Arc::new(Vec::new());
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Result_5f6c40d2 = Tstrata_types_Result_5f6c40d2::__nm_zero();
let mut v_19: Tstrata_types_ProductId = Tstrata_types_ProductId::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstd_Option_85a400cc = Tstd_Option_85a400cc::__nm_zero();
let mut v_22: Tstrata_substrate_product_PlatformRange = Tstrata_substrate_product_PlatformRange::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_25: Tstrata_types_PlatformCompat = Tstrata_types_PlatformCompat::__nm_zero();
let mut r_26: Tstd_Option_eecd993a = Tstd_Option_eecd993a::__nm_zero();
let mut t_27: Tstd_Option_dc91a3d8 = Tstd_Option_dc91a3d8::__nm_zero();
let mut v_28: u64 = 0u64;
let mut t_29: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut r_30: Tstd_Option_5fb31810 = Tstd_Option_5fb31810::__nm_zero();
let mut t_31: Tstrata_types_InstalledProduct = Tstrata_types_InstalledProduct::__nm_zero();
let mut v_32: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Arc<str> = Arc::<str>::from("");
let mut t_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut r_39: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
let mut v_40: Arc<str> = Arc::<str>::from("");
let mut r_41: Tstrata_types_Result_d7f4570e = Tstrata_types_Result_d7f4570e::__nm_zero();
t_0 = a0.f_3.clone();
t_1 = Arc::new(Vec::<Tstrata_types_EntityRef>::new());
t_2 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.product.InstalledRecord.to_kernel");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_815ecb07::C0(__f0) => {
v_8 = __f0.clone();
t_9 = k_strata_substrate_product_OwnedEntity_ent_eacc170a(t_4);
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_Result_fbb5621c::C0(__f0) => {
v_10 = __f0.clone();
t_11 = { let mut __t = v_8; let __v = v_10; __nm_push("strata.substrate.product.InstalledRecord.to_kernel", &mut __t, __v); __t };
r_13 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C0(t_11)) };
}
__nm_Tstrata_types_Result_fbb5621c::C1(__f0) => {
v_12 = __f0.clone();
r_13 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C1(v_12)) };
}
_ => {
__nm_trap();
}
}
}
r_15 = r_13;
}
__nm_Tstrata_types_Result_815ecb07::C1(__f0) => {
v_14 = __f0.clone();
r_15 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C1(v_14)) };
}
_ => {
__nm_trap();
}
}
}
t_3 = r_15;
t_5 = (t_5).wrapping_add(1u64);
}
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstrata_types_Result_815ecb07::C0(__f0) => {
v_16 = __f0.clone();
t_17 = a0.f_0.clone();
t_18 = k_strata_kernel_model_ProductId_new_fad5771e(t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
v_19 = __f0.clone();
t_20 = a0.f_1.clone();
t_21 = a0.f_2.clone();
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstd_Option_85a400cc::C0 => {
r_26 = Tstd_Option_eecd993a { v: Arc::new(__nm_Tstd_Option_eecd993a::C0) };
}
__nm_Tstd_Option_85a400cc::C1(__f0) => {
v_22 = __f0.clone();
t_23 = v_22.f_0.clone();
t_24 = v_22.f_1.clone();
t_25 = Tstrata_types_PlatformCompat { f_0: t_23, f_1: t_24 };
r_26 = Tstd_Option_eecd993a { v: Arc::new(__nm_Tstd_Option_eecd993a::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
t_27 = a0.f_4.clone();
{ let __nm_s = t_27;
match &*__nm_s.v {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_30 = Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) };
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
v_28 = __f0.clone();
t_29 = Tstrata_types_SchemaVersion { f_0: v_28 };
r_30 = Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = Tstrata_types_InstalledProduct { f_0: v_19, f_1: t_20, f_2: r_26, f_3: v_16, f_4: r_30 };
r_39 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C0(t_31)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
v_32 = __f0.clone();
t_33 = a0.f_0.clone();
t_34 = k_strata_kernel_debug_str_366768f8(t_33);
t_35 = __nm_cat(&*(Arc::<str>::from("product ")), &*(t_34));
t_36 = __nm_cat(&*(t_35), &*(Arc::<str>::from(": ")));
t_37 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_32);
t_38 = __nm_cat(&*(t_36), &*(t_37));
r_39 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C1(t_38)) };
}
_ => {
__nm_trap();
}
}
}
r_41 = r_39;
}
__nm_Tstrata_types_Result_815ecb07::C1(__f0) => {
v_40 = __f0.clone();
r_41 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C1(v_40)) };
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut t_1: u8 = 0u8;
let mut t_2: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: u8 = 0u8;
let mut t_7: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: u8 = 0u8;
let mut t_17: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_18: Arc<str> = Arc::<str>::from("");
let mut t_19: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: u8 = 0u8;
let mut t_22: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: u8 = 0u8;
let mut t_27: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_30: Arc<str> = Arc::<str>::from("");
let mut t_31: u8 = 0u8;
let mut t_32: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_40: Arc<str> = Arc::<str>::from("");
let mut t_41: u8 = 0u8;
let mut t_42: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: u8 = 0u8;
let mut t_47: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_50: Arc<str> = Arc::<str>::from("");
let mut t_51: u8 = 0u8;
let mut t_52: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_53: Arc<str> = Arc::<str>::from("");
let mut t_54: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_55: Arc<str> = Arc::<str>::from("");
let mut t_56: u8 = 0u8;
let mut t_57: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_60: Arc<str> = Arc::<str>::from("");
let mut t_61: u8 = 0u8;
let mut t_62: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_63: Arc<str> = Arc::<str>::from("");
let mut t_64: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_65: Arc<str> = Arc::<str>::from("");
let mut t_66: u8 = 0u8;
let mut t_67: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_68: Arc<str> = Arc::<str>::from("");
let mut t_69: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_70: Arc<str> = Arc::<str>::from("");
let mut t_71: u8 = 0u8;
let mut t_72: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_73: Arc<str> = Arc::<str>::from("");
let mut t_74: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: u8 = 0u8;
let mut t_77: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_78: Arc<str> = Arc::<str>::from("");
let mut t_79: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: u8 = 0u8;
let mut t_82: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_83: Arc<str> = Arc::<str>::from("");
let mut t_84: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_85: Arc<str> = Arc::<str>::from("");
let mut t_86: u8 = 0u8;
let mut t_87: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_88: Arc<str> = Arc::<str>::from("");
let mut t_89: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_90: Arc<str> = Arc::<str>::from("");
let mut t_91: u8 = 0u8;
let mut t_92: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_93: Arc<str> = Arc::<str>::from("");
let mut t_94: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_95: Arc<str> = Arc::<str>::from("");
let mut t_96: u8 = 0u8;
let mut t_97: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_98: Arc<str> = Arc::<str>::from("");
let mut t_99: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_100: Arc<str> = Arc::<str>::from("");
let mut t_101: u8 = 0u8;
let mut t_102: Tstrata_types_EntityKind = Tstrata_types_EntityKind::__nm_zero();
let mut t_103: Arc<str> = Arc::<str>::from("");
let mut t_104: Tstrata_types_EntityRef = Tstrata_types_EntityRef::__nm_zero();
let mut t_105: Arc<str> = Arc::<str>::from("");
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: Arc<str> = Arc::<str>::from("");
let mut r_108: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_109: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_110: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_111: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_112: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_113: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_114: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_115: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_116: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_117: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_118: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_119: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_120: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_121: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_122: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_123: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_124: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_125: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_126: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_127: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
let mut r_128: Tstrata_types_Result_fbb5621c = Tstrata_types_Result_fbb5621c::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = __nm_seq(&*(t_0), &*(Arc::<str>::from("object")));
if (t_1) != 0 {
t_2 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) };
t_3 = a0.f_1.clone();
t_4 = Tstrata_types_EntityRef { f_0: t_2, f_1: t_3 };
r_128 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_4)) };
} else {
t_5 = a0.f_0.clone();
t_6 = __nm_seq(&*(t_5), &*(Arc::<str>::from("role")));
if (t_6) != 0 {
t_7 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) };
t_8 = a0.f_1.clone();
t_9 = Tstrata_types_EntityRef { f_0: t_7, f_1: t_8 };
r_127 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_9)) };
} else {
t_10 = a0.f_0.clone();
t_11 = __nm_seq(&*(t_10), &*(Arc::<str>::from("capability")));
if (t_11) != 0 {
t_12 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) };
t_13 = a0.f_1.clone();
t_14 = Tstrata_types_EntityRef { f_0: t_12, f_1: t_13 };
r_126 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_14)) };
} else {
t_15 = a0.f_0.clone();
t_16 = __nm_seq(&*(t_15), &*(Arc::<str>::from("policy")));
if (t_16) != 0 {
t_17 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) };
t_18 = a0.f_1.clone();
t_19 = Tstrata_types_EntityRef { f_0: t_17, f_1: t_18 };
r_125 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_19)) };
} else {
t_20 = a0.f_0.clone();
t_21 = __nm_seq(&*(t_20), &*(Arc::<str>::from("workflow")));
if (t_21) != 0 {
t_22 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) };
t_23 = a0.f_1.clone();
t_24 = Tstrata_types_EntityRef { f_0: t_22, f_1: t_23 };
r_124 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_24)) };
} else {
t_25 = a0.f_0.clone();
t_26 = __nm_seq(&*(t_25), &*(Arc::<str>::from("query")));
if (t_26) != 0 {
t_27 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) };
t_28 = a0.f_1.clone();
t_29 = Tstrata_types_EntityRef { f_0: t_27, f_1: t_28 };
r_123 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_29)) };
} else {
t_30 = a0.f_0.clone();
t_31 = __nm_seq(&*(t_30), &*(Arc::<str>::from("view")));
if (t_31) != 0 {
t_32 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) };
t_33 = a0.f_1.clone();
t_34 = Tstrata_types_EntityRef { f_0: t_32, f_1: t_33 };
r_122 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_34)) };
} else {
t_35 = a0.f_0.clone();
t_36 = __nm_seq(&*(t_35), &*(Arc::<str>::from("segment")));
if (t_36) != 0 {
t_37 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C7) };
t_38 = a0.f_1.clone();
t_39 = Tstrata_types_EntityRef { f_0: t_37, f_1: t_38 };
r_121 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_39)) };
} else {
t_40 = a0.f_0.clone();
t_41 = __nm_seq(&*(t_40), &*(Arc::<str>::from("setting")));
if (t_41) != 0 {
t_42 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) };
t_43 = a0.f_1.clone();
t_44 = Tstrata_types_EntityRef { f_0: t_42, f_1: t_43 };
r_120 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_44)) };
} else {
t_45 = a0.f_0.clone();
t_46 = __nm_seq(&*(t_45), &*(Arc::<str>::from("ledger-unit")));
if (t_46) != 0 {
t_47 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) };
t_48 = a0.f_1.clone();
t_49 = Tstrata_types_EntityRef { f_0: t_47, f_1: t_48 };
r_119 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_49)) };
} else {
t_50 = a0.f_0.clone();
t_51 = __nm_seq(&*(t_50), &*(Arc::<str>::from("ledger-pool")));
if (t_51) != 0 {
t_52 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) };
t_53 = a0.f_1.clone();
t_54 = Tstrata_types_EntityRef { f_0: t_52, f_1: t_53 };
r_118 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_54)) };
} else {
t_55 = a0.f_0.clone();
t_56 = __nm_seq(&*(t_55), &*(Arc::<str>::from("ledger-limit")));
if (t_56) != 0 {
t_57 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) };
t_58 = a0.f_1.clone();
t_59 = Tstrata_types_EntityRef { f_0: t_57, f_1: t_58 };
r_117 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_59)) };
} else {
t_60 = a0.f_0.clone();
t_61 = __nm_seq(&*(t_60), &*(Arc::<str>::from("mail-template")));
if (t_61) != 0 {
t_62 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) };
t_63 = a0.f_1.clone();
t_64 = Tstrata_types_EntityRef { f_0: t_62, f_1: t_63 };
r_116 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_64)) };
} else {
t_65 = a0.f_0.clone();
t_66 = __nm_seq(&*(t_65), &*(Arc::<str>::from("notice-template")));
if (t_66) != 0 {
t_67 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) };
t_68 = a0.f_1.clone();
t_69 = Tstrata_types_EntityRef { f_0: t_67, f_1: t_68 };
r_115 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_69)) };
} else {
t_70 = a0.f_0.clone();
t_71 = __nm_seq(&*(t_70), &*(Arc::<str>::from("token")));
if (t_71) != 0 {
t_72 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) };
t_73 = a0.f_1.clone();
t_74 = Tstrata_types_EntityRef { f_0: t_72, f_1: t_73 };
r_114 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_74)) };
} else {
t_75 = a0.f_0.clone();
t_76 = __nm_seq(&*(t_75), &*(Arc::<str>::from("trigger")));
if (t_76) != 0 {
t_77 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) };
t_78 = a0.f_1.clone();
t_79 = Tstrata_types_EntityRef { f_0: t_77, f_1: t_78 };
r_113 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_79)) };
} else {
t_80 = a0.f_0.clone();
t_81 = __nm_seq(&*(t_80), &*(Arc::<str>::from("automation")));
if (t_81) != 0 {
t_82 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) };
t_83 = a0.f_1.clone();
t_84 = Tstrata_types_EntityRef { f_0: t_82, f_1: t_83 };
r_112 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_84)) };
} else {
t_85 = a0.f_0.clone();
t_86 = __nm_seq(&*(t_85), &*(Arc::<str>::from("operation")));
if (t_86) != 0 {
t_87 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) };
t_88 = a0.f_1.clone();
t_89 = Tstrata_types_EntityRef { f_0: t_87, f_1: t_88 };
r_111 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_89)) };
} else {
t_90 = a0.f_0.clone();
t_91 = __nm_seq(&*(t_90), &*(Arc::<str>::from("ui-element")));
if (t_91) != 0 {
t_92 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) };
t_93 = a0.f_1.clone();
t_94 = Tstrata_types_EntityRef { f_0: t_92, f_1: t_93 };
r_110 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_94)) };
} else {
t_95 = a0.f_0.clone();
t_96 = __nm_seq(&*(t_95), &*(Arc::<str>::from("hold-rule")));
if (t_96) != 0 {
t_97 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) };
t_98 = a0.f_1.clone();
t_99 = Tstrata_types_EntityRef { f_0: t_97, f_1: t_98 };
r_109 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_99)) };
} else {
t_100 = a0.f_0.clone();
t_101 = __nm_seq(&*(t_100), &*(Arc::<str>::from("separation")));
if (t_101) != 0 {
t_102 = Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) };
t_103 = a0.f_1.clone();
t_104 = Tstrata_types_EntityRef { f_0: t_102, f_1: t_103 };
r_108 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_104)) };
} else {
t_105 = a0.f_0.clone();
t_106 = k_strata_kernel_debug_str_366768f8(t_105);
t_107 = __nm_cat(&*(t_106), &*(Arc::<str>::from(" is not a kind of entity")));
r_108 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C1(t_107)) };
}
r_109 = r_108;
}
r_110 = r_109;
}
r_111 = r_110;
}
r_112 = r_111;
}
r_113 = r_112;
}
r_114 = r_113;
}
r_115 = r_114;
}
r_116 = r_115;
}
r_117 = r_116;
}
r_118 = r_117;
}
r_119 = r_118;
}
r_120 = r_119;
}
r_121 = r_120;
}
r_122 = r_121;
}
r_123 = r_122;
}
r_124 = r_123;
}
r_125 = r_124;
}
r_126 = r_125;
}
r_127 = r_126;
}
r_128 = r_127;
}
return r_128;
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Arc<Vec<Tstrata_types_SegmentId>> { k_strata_substrate_product_SegmentChanges__1df6d540_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>>>) };
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_2: Arc<Vec<Tstrata_types_SegmentKey>> = Arc::new(Vec::new());
let mut t_5: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>);
let mut t_6: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
t_2 = cp_1.f_1.clone();
t_5 = { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_substrate_product_SegmentChanges__1df6d540_l_3(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
t_6 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_7 = 0u64;
t_8 = (t_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.product.SegmentChanges.removals");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(t_2[__nm_ix(t_7)].clone()); __nm_push("strata.substrate.product.SegmentChanges.removals", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
return t_6;
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_l_3(mut cp_4: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_4, a0);
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_u(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_0: Arc<Vec<Tstrata_types_SegmentKey>> = Arc::new(Vec::new());
let mut t_3: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId> = (Arc::new(|_p0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>);
let mut t_4: Arc<Vec<Tstrata_types_SegmentId>> = Arc::new(Vec::new());
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
t_0 = a0.f_1.clone();
t_3 = { let __c0 = a1; (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Tstrata_types_SegmentId { k_strata_substrate_product_SegmentChanges__1df6d540_u_l_1(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>) };
t_4 = Arc::new(Vec::<Tstrata_types_SegmentId>::new());
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.product.SegmentChanges.removals");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
{ let __v = (&*(t_3.clone()))(t_0[__nm_ix(t_5)].clone()); __nm_push("strata.substrate.product.SegmentChanges.removals", &mut t_4, __v); }
t_5 = (t_5).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_u_l_1(mut cp_2: Tstrata_types_TenantId, mut a0: Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId {
return k_strata_kernel_segments_derive_segment_id_5a47b808_u(cp_2, a0);
}

pub fn k_strata_substrate_product_SegmentChanges__5337e0f4(mut a0: Tstrata_substrate_product_SegmentChanges) -> u8 {
let mut t_0: Arc<Vec<Tstd_Tuple2_f973412c>> = Arc::new(Vec::new());
let mut t_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<Vec<Tstrata_types_SegmentKey>> = Arc::new(Vec::new());
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut r_7: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = __nm_bofu((((t_0.len() as u64)) as u128));
t_2 = Big::S(0i64);
t_3 = __nm_beq(t_1, t_2);
if (t_3) != 0 {
t_4 = a0.f_1.clone();
t_5 = __nm_bofu((((t_4.len() as u64)) as u128));
t_6 = Big::S(0i64);
r_7 = __nm_beq(t_5, t_6);
} else {
r_7 = 0u8;
}
return r_7;
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Result_71c52d90 { k_strata_substrate_product_SegmentChanges__e45e6091_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90>) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_l_0(mut cp_1: Tstrata_substrate_product_SegmentChanges, mut a0: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
let mut t_2: Arc<Vec<Tstd_Tuple2_f973412c>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut t_4: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_5: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_6: Tstd_Tuple2_f973412c = Tstd_Tuple2_f973412c::__nm_zero();
let mut t_7: u64 = 0u64;
let mut t_8: u64 = 0u64;
let mut v_10: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut t_11: Tstrata_types_SegmentDecl = Tstrata_types_SegmentDecl::__nm_zero();
let mut t_12: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
let mut x_15: u8 = 0u8;
let mut t_16: Tstrata_types_SegmentKey = Tstrata_types_SegmentKey::__nm_zero();
let mut t_17: Tstrata_types_SegmentDecl = Tstrata_types_SegmentDecl::__nm_zero();
let mut t_18: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_19: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_20: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut t_21: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut v_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_SegmentKey = Tstrata_types_SegmentKey::__nm_zero();
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_29: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut v_30: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_31: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
t_4 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_3)) };
t_5 = t_4;
t_7 = 0u64;
t_8 = (t_2.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.product.SegmentChanges.definitions");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_2[__nm_ix(t_7)].clone();
{ let __nm_s = t_5.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_71c52d90::C0(__f0) => {
v_10 = __f0.clone();
t_11 = t_6.f_1.clone();
t_12 = t_11.f_5.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13;
}
_ => {
__nm_trap();
}
}
}
x_15 = r_14;
t_16 = t_6.f_0.clone();
t_17 = t_6.f_1.clone();
t_18 = t_11.f_4.clone();
t_19 = k_strata_kernel_segments_from_decl_aa20516d_u(a0.clone(), t_16, t_17, t_18, x_15);
{ let __nm_s = t_19;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4b92de2::C0(__f0) => {
v_20 = __f0.clone();
t_21 = { let mut __t = v_10; let __v = v_20; __nm_push("strata.substrate.product.SegmentChanges.definitions", &mut __t, __v); __t };
r_29 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_21)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
v_22 = __f0.clone();
t_23 = t_6.f_0.clone();
t_24 = t_23.f_0.clone();
t_25 = __nm_cat(&*(Arc::<str>::from("the segment \"")), &*(t_24));
t_26 = __nm_cat(&*(t_25), &*(Arc::<str>::from("\": ")));
t_27 = __nm_cat(&*(t_26), &*(v_22));
t_28 = k_strata_substrate_product_BundleError_inv_c219b889(t_27);
r_29 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C1(t_28)) };
}
_ => {
__nm_trap();
}
}
}
r_31 = r_29;
}
__nm_Tstrata_types_Result_71c52d90::C1(__f0) => {
v_30 = __f0.clone();
r_31 = t_5;
}
_ => {
__nm_trap();
}
}
}
t_5 = r_31;
t_7 = (t_7).wrapping_add(1u64);
}
return t_5;
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
let mut t_0: Arc<Vec<Tstd_Tuple2_f973412c>> = Arc::new(Vec::new());
let mut t_1: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut t_2: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_3: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut t_4: Tstd_Tuple2_f973412c = Tstd_Tuple2_f973412c::__nm_zero();
let mut t_5: u64 = 0u64;
let mut t_6: u64 = 0u64;
let mut v_8: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut t_9: Tstrata_types_SegmentDecl = Tstrata_types_SegmentDecl::__nm_zero();
let mut t_10: Tstd_Option_eb5e3c8e = Tstd_Option_eb5e3c8e::__nm_zero();
let mut v_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
let mut x_13: u8 = 0u8;
let mut t_14: Tstrata_types_SegmentKey = Tstrata_types_SegmentKey::__nm_zero();
let mut t_15: Tstrata_types_SegmentDecl = Tstrata_types_SegmentDecl::__nm_zero();
let mut t_16: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_17: Tstrata_types_Result_c4b92de2 = Tstrata_types_Result_c4b92de2::__nm_zero();
let mut v_18: Tstrata_kernel_segments_Definition = Tstrata_kernel_segments_Definition::__nm_zero();
let mut t_19: Arc<Vec<Tstrata_kernel_segments_Definition>> = Arc::new(Vec::new());
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Tstrata_types_SegmentKey = Tstrata_types_SegmentKey::__nm_zero();
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Arc<str> = Arc::<str>::from("");
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut t_26: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_27: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
let mut v_28: Tstrata_substrate_product_BundleError = Tstrata_substrate_product_BundleError::__nm_zero();
let mut r_29: Tstrata_types_Result_71c52d90 = Tstrata_types_Result_71c52d90::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
t_2 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_1)) };
t_3 = t_2;
t_5 = 0u64;
t_6 = (t_0.len() as u64);
'l_L_7: loop {
__nm_tick("strata.substrate.product.SegmentChanges.definitions");
if ((((t_5) >= (t_6)) as u8)) != 0 {
break 'l_L_7;
} else {
}
t_4 = t_0[__nm_ix(t_5)].clone();
{ let __nm_s = t_3.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_71c52d90::C0(__f0) => {
v_8 = __f0.clone();
t_9 = t_4.f_1.clone();
t_10 = t_9.f_5.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
v_11 = __f0.clone();
r_12 = v_11;
}
_ => {
__nm_trap();
}
}
}
x_13 = r_12;
t_14 = t_4.f_0.clone();
t_15 = t_4.f_1.clone();
t_16 = t_9.f_4.clone();
t_17 = k_strata_kernel_segments_from_decl_aa20516d_u(a1.clone(), t_14, t_15, t_16, x_13);
{ let __nm_s = t_17;
match &*__nm_s.v {
__nm_Tstrata_types_Result_c4b92de2::C0(__f0) => {
v_18 = __f0.clone();
t_19 = { let mut __t = v_8; let __v = v_18; __nm_push("strata.substrate.product.SegmentChanges.definitions", &mut __t, __v); __t };
r_27 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_19)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
v_20 = __f0.clone();
t_21 = t_4.f_0.clone();
t_22 = t_21.f_0.clone();
t_23 = __nm_cat(&*(Arc::<str>::from("the segment \"")), &*(t_22));
t_24 = __nm_cat(&*(t_23), &*(Arc::<str>::from("\": ")));
t_25 = __nm_cat(&*(t_24), &*(v_20));
t_26 = k_strata_substrate_product_BundleError_inv_c219b889(t_25);
r_27 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C1(t_26)) };
}
_ => {
__nm_trap();
}
}
}
r_29 = r_27;
}
__nm_Tstrata_types_Result_71c52d90::C1(__f0) => {
v_28 = __f0.clone();
r_29 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_29;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0(mut a0: Tstrata_substrate_ui_Manifest) -> Arc<dyn Fn(Arc<str>) -> Tstd_Option_db508fe3> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> Tstd_Option_db508fe3 { k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Tstd_Option_db508fe3>) };
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(mut cp_1: Tstrata_substrate_ui_Manifest, mut a0: Arc<str>) -> Tstd_Option_db508fe3 {
let mut t_2: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_3: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_4: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_5: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<str> = Arc::<str>::from("");
let mut t_11: u8 = 0u8;
let mut t_12: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_13: Arc<str> = Arc::<str>::from("");
let mut r_14: u8 = 0u8;
let mut t_15: u8 = 0u8;
let mut r_16: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut v_17: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut r_18: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
t_2 = cp_1.f_2.clone();
t_3 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.ui.Manifest.screen_of_view");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
{ let __nm_s = t_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db508fe3::C0 => {
t_9 = t_5.f_0.clone();
t_10 = k_strata_substrate_ui_SCREEN_PART_c8bc6f79(0u8);
t_11 = __nm_seq(&*(t_9), &*(t_10));
t_12 = t_5.f_4.clone();
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_14 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_13 = __f0.clone();
r_14 = __nm_seq(&*(v_13), &*(a0.clone()));
}
_ => {
__nm_trap();
}
}
}
t_15 = ((t_11) & (r_14));
if (t_15) != 0 {
r_16 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C1(t_5)) };
} else {
r_16 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
}
r_18 = r_16;
}
__nm_Tstd_Option_db508fe3::C1(__f0) => {
v_17 = __f0.clone();
r_18 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_18;
t_6 = (t_6).wrapping_add(1u64);
}
return t_4;
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u(mut a0: Tstrata_substrate_ui_Manifest, mut a1: Arc<str>) -> Tstd_Option_db508fe3 {
let mut t_0: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_1: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_2: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut t_3: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_11: Arc<str> = Arc::<str>::from("");
let mut r_12: u8 = 0u8;
let mut t_13: u8 = 0u8;
let mut r_14: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
let mut v_15: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut r_16: Tstd_Option_db508fe3 = Tstd_Option_db508fe3::__nm_zero();
t_0 = a0.f_2.clone();
t_1 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.ui.Manifest.screen_of_view");
if ((((t_4) >= (t_5)) as u8)) != 0 {
break 'l_L_6;
} else {
}
t_3 = t_0[__nm_ix(t_4)].clone();
{ let __nm_s = t_2.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db508fe3::C0 => {
t_7 = t_3.f_0.clone();
t_8 = k_strata_substrate_ui_SCREEN_PART_c8bc6f79(0u8);
t_9 = __nm_seq(&*(t_7), &*(t_8));
t_10 = t_3.f_4.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_12 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_11 = __f0.clone();
r_12 = __nm_seq(&*(v_11), &*(a1.clone()));
}
_ => {
__nm_trap();
}
}
}
t_13 = ((t_9) & (r_12));
if (t_13) != 0 {
r_14 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C1(t_3)) };
} else {
r_14 = Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) };
}
r_16 = r_14;
}
__nm_Tstd_Option_db508fe3::C1(__f0) => {
v_15 = __f0.clone();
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

pub fn k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>, mut a2: Arc<str>) -> u8 {
let mut t_0: Tstd_Option_91649729 = Tstd_Option_91649729::__nm_zero();
let mut v_1: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_4: u8 = 0u8;
t_0 = a0.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_91649729::C0 => {
r_4 = 1u8;
}
__nm_Tstd_Option_91649729::C1(__f0) => {
v_1 = __f0.clone();
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = (&*(a1))(v_1);
r_4 = k_std_set_has_d3ea80de_u(t_2, t_3, a2);
}
_ => {
__nm_trap();
}
}
}
return r_4;
}

pub fn k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_QueryId) -> u8 {
let mut t_0: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut v_1: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut r_2: u8 = 0u8;
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_0c3d9270::C0 => {
r_2 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_substrate_ui_Viewer_may_query_73c92737_u(v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut t_0: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut v_1: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut r_2: u8 = 0u8;
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_0c3d9270::C0 => {
r_2 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut t_0: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut v_1: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut r_2: u8 = 0u8;
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_0c3d9270::C0 => {
r_2 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
v_1 = __f0.clone();
r_2 = k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u(v_1, a1);
}
_ => {
__nm_trap();
}
}
}
return r_2;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_UiErrorMessage) -> Tstd_Option_6aa346c5 {
let mut t_0: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut v_1: Tstrata_substrate_ui_Viewer = Tstrata_substrate_ui_Viewer::__nm_zero();
let mut t_2: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: u8 = 0u8;
let mut t_14: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_15: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_17: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_18: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_19: Big = Big::default();
let mut t_20: Big = Big::default();
let mut t_21: u8 = 0u8;
let mut t_22: u8 = 0u8;
let mut t_23: Big = Big::default();
let mut t_24: Big = Big::default();
let mut t_25: u8 = 0u8;
let mut t_26: u8 = 0u8;
let mut t_27: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_28: Big = Big::default();
let mut t_29: Big = Big::default();
let mut t_30: u8 = 0u8;
let mut t_31: Tstrata_types_UiErrorOn = Tstrata_types_UiErrorOn::__nm_zero();
let mut t_32: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut t_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_35: Tstd_Option_d20b2e08 = Tstd_Option_d20b2e08::__nm_zero();
let mut t_36: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_42: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_48: Tstrata_types_UiErrorOn = Tstrata_types_UiErrorOn::__nm_zero();
let mut t_49: Arc<str> = Arc::<str>::from("");
let mut t_50: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_51: Tstd_Option_d20b2e08 = Tstd_Option_d20b2e08::__nm_zero();
let mut t_52: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut r_53: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut r_54: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut r_55: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut r_56: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
t_0 = a0.f_0.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_0c3d9270::C0 => {
r_56 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(a1)) };
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
v_1 = __f0.clone();
t_2 = a1.f_5.clone();
t_3 = __nm_bofu((((t_2.len() as u64)) as u128));
t_4 = Big::S(0i64);
t_5 = __nm_beq(t_3, t_4);
if (t_5) != 0 {
r_16 = a1.f_5.clone();
} else {
t_14 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_6(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_15 = a1.f_5.clone();
r_16 = k_std_array_filter_f106dbf4_u(t_14, t_15);
}
x_17 = r_16;
t_18 = a1.f_5.clone();
t_19 = __nm_bofu((((t_18.len() as u64)) as u128));
t_20 = Big::S(0i64);
t_21 = __nm_beq(t_19, t_20);
t_22 = ((t_21) ^ (1u8));
t_23 = __nm_bofu((((x_17.len() as u64)) as u128));
t_24 = Big::S(0i64);
t_25 = __nm_beq(t_23, t_24);
t_26 = ((t_22) & (t_25));
if (t_26) != 0 {
r_55 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C0) };
} else {
t_27 = a1.f_1.clone();
t_28 = __nm_bofu((((t_27.len() as u64)) as u128));
t_29 = Big::S(0i64);
t_30 = __nm_beq(t_28, t_29);
if (t_30) != 0 {
t_31 = a1.f_0.clone();
t_32 = a1.f_1.clone();
t_33 = a1.f_2.clone();
t_34 = a1.f_3.clone();
t_35 = a1.f_4.clone();
t_36 = Tstrata_types_UiErrorMessage { f_0: t_31, f_1: t_32, f_2: t_33, f_3: t_34, f_4: t_35, f_5: x_17 };
r_54 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(t_36)) };
} else {
t_42 = { let __c0 = a0; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_37(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_43 = a1.f_1.clone();
x_44 = k_std_array_filter_f106dbf4_u(t_42, t_43);
t_45 = __nm_bofu((((x_44.len() as u64)) as u128));
t_46 = Big::S(0i64);
t_47 = __nm_beq(t_45, t_46);
if (t_47) != 0 {
r_53 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C0) };
} else {
t_48 = a1.f_0.clone();
t_49 = a1.f_2.clone();
t_50 = a1.f_3.clone();
t_51 = a1.f_4.clone();
t_52 = Tstrata_types_UiErrorMessage { f_0: t_48, f_1: x_44, f_2: t_49, f_3: t_50, f_4: t_51, f_5: x_17 };
r_53 = Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C1(t_52)) };
}
r_54 = r_53;
}
r_55 = r_54;
}
r_56 = r_55;
}
_ => {
__nm_trap();
}
}
}
return r_56;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_11(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_1.clone();
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_37(mut cp_40: Tstrata_substrate_ui_Narrow, mut a0: Arc<str>) -> u8 {
let mut t_38: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut v_39: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_41: u8 = 0u8;
t_38 = k_strata_substrate_ui_kind_object_b3016448(a0);
{ let __nm_s = t_38;
match &*__nm_s.v {
__nm_Tstd_Option_e247e6e2::C0 => {
r_41 = 1u8;
}
__nm_Tstd_Option_e247e6e2::C1(__f0) => {
v_39 = __f0.clone();
r_41 = k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(cp_40, v_39);
}
_ => {
__nm_trap();
}
}
}
return r_41;
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_6(mut cp_7: Tstrata_substrate_ui_Narrow, mut a0: Arc<str>) -> u8 {
let mut t_9: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_10: u8 = 0u8;
let mut t_12: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_13: u8 = 0u8;
t_9 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_8(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_10 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_7.clone(), t_9, a0.clone());
t_12 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_Narrow_message_64f2611c_u_l_11(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_13 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_7, t_12, a0);
return ((t_10) | (t_13));
}

pub fn k_strata_substrate_ui_Narrow_message_64f2611c_u_l_8(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_0.clone();
}

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_UiOutcome) -> Tstrata_types_UiOutcome {
let mut t_0: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut t_3: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_4: u8 = 0u8;
let mut r_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
t_0 = a1.f_1.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_1 = __f0.clone();
t_3 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_Narrow_outcome_497c8a17_u_l_2(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_4 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a0, t_3, v_1);
if (t_4) != 0 {
r_5 = a1.f_1.clone();
} else {
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
r_6 = r_5;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_UiOutcome { f_1: r_6, ..a1 };
}

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u_l_2(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2.clone();
}

pub fn k_strata_substrate_ui_SCREEN_PART_c8bc6f79(mut a0: u8) -> Arc<str> {
return Arc::<str>::from("screen");
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Kept {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_2: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_9: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_10: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: u8 = 0u8;
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut r_15: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_16: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_17: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_18: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_19: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_20: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_21: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_23: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_24: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_25: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_26: u64 = 0u64;
let mut t_27: u64 = 0u64;
let mut t_29: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_30: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_31: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_32: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_33: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_34: Arc<str> = Arc::<str>::from("");
let mut t_35: u8 = 0u8;
let mut t_36: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_37: Arc<str> = Arc::<str>::from("");
let mut t_38: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut r_39: u8 = 0u8;
let mut t_40: u8 = 0u8;
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_44: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_45: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_46: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_47: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_48: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_49: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_50: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_51: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_52: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_53: u64 = 0u64;
let mut t_54: u64 = 0u64;
let mut t_56: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_57: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_58: Tstrata_types_UiAuth = Tstrata_types_UiAuth::__nm_zero();
let mut t_59: u8 = 0u8;
let mut t_60: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_61: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_62: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_63: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_64: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_65: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut r_66: Tstd_Option_e7b653d4 = Tstd_Option_e7b653d4::__nm_zero();
let mut x_67: Tstd_Option_e7b653d4 = Tstd_Option_e7b653d4::__nm_zero();
let mut v_68: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_69: Big = Big::default();
let mut t_70: Big = Big::default();
let mut r_71: u8 = 0u8;
let mut x_72: u8 = 0u8;
let mut v_73: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_77: Arc<dyn Fn(Tstrata_types_ViewSection) -> u8> = (Arc::new(|_p0: Tstrata_types_ViewSection| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>);
let mut t_78: Arc<Vec<Tstrata_types_ViewSection>> = Arc::new(Vec::new());
let mut r_79: u8 = 0u8;
let mut x_80: u8 = 0u8;
let mut t_81: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_82: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_83: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_84: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_85: u64 = 0u64;
let mut t_86: u64 = 0u64;
let mut t_88: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_89: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_90: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<str> = Arc::<str>::from("");
let mut t_93: u8 = 0u8;
let mut t_94: u8 = 0u8;
let mut t_95: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_96: Arc<str> = Arc::<str>::from("");
let mut t_97: u8 = 0u8;
let mut t_98: u8 = 0u8;
let mut r_99: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut v_100: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_101: Arc<str> = Arc::<str>::from("");
let mut t_102: Arc<str> = Arc::<str>::from("");
let mut t_103: u8 = 0u8;
let mut t_104: u8 = 0u8;
let mut t_105: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_106: Arc<str> = Arc::<str>::from("");
let mut t_107: u8 = 0u8;
let mut t_108: u8 = 0u8;
let mut r_109: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut v_110: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_111: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_112: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_113: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut x_114: Tstd_Tuple2_63fbd647 = Tstd_Tuple2_63fbd647::__nm_zero();
let mut t_115: u8 = 0u8;
let mut t_116: u8 = 0u8;
let mut t_117: u8 = 0u8;
let mut t_118: u8 = 0u8;
let mut t_119: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_120: Arc<str> = Arc::<str>::from("");
let mut r_121: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut r_122: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut v_123: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_124: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_125: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_126: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_127: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_128: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut x_129: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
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
t_7 = t_3.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_1.clone();
t_11 = t_10.f_0.clone();
t_12 = k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(a0.clone(), t_11);
if (t_12) != 0 {
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = t_3.f_0.clone();
r_15 = k_std_set_insert_9d1a40e7_u(t_13, t_2, t_14);
} else {
r_15 = t_2;
}
r_20 = r_15;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_16 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_17 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_18 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_19 = __f0.clone();
r_20 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_20;
t_4 = (t_4).wrapping_add(1u64);
}
x_21 = t_2;
t_22 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_23 = k_std_set_empty_f00da84b();
t_24 = t_23;
t_26 = 0u64;
t_27 = (t_22.len() as u64);
'l_L_28: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
if ((((t_26) >= (t_27)) as u8)) != 0 {
break 'l_L_28;
} else {
}
t_25 = t_22[__nm_ix(t_26)].clone();
t_29 = t_25.f_1.clone();
{ let __nm_s = t_29;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_30 = __f0.clone();
r_47 = t_24;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_31 = __f0.clone();
r_47 = t_24;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_2.clone();
t_34 = t_33.f_0.clone();
t_35 = k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(a0.clone(), t_34);
t_36 = v_32.f_3.clone();
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_39 = 1u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_37 = __f0.clone();
t_38 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
r_39 = k_std_set_has_d3ea80de_u(t_38, x_21.clone(), v_37);
}
_ => {
__nm_trap();
}
}
}
t_40 = ((t_35) & (r_39));
if (t_40) != 0 {
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = t_25.f_0.clone();
r_43 = k_std_set_insert_9d1a40e7_u(t_41, t_24, t_42);
} else {
r_43 = t_24;
}
r_47 = r_43;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_44 = __f0.clone();
r_47 = t_24;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_45 = __f0.clone();
r_47 = t_24;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_46 = __f0.clone();
r_47 = t_24;
}
_ => {
__nm_trap();
}
}
}
t_24 = r_47;
t_26 = (t_26).wrapping_add(1u64);
}
x_48 = t_24;
t_49 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_50 = k_std_set_empty_f00da84b();
t_51 = t_50;
t_53 = 0u64;
t_54 = (t_49.len() as u64);
'l_L_55: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
if ((((t_53) >= (t_54)) as u8)) != 0 {
break 'l_L_55;
} else {
}
t_52 = t_49[__nm_ix(t_53)].clone();
t_56 = t_52.f_1.clone();
{ let __nm_s = t_56;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_57 = __f0.clone();
t_58 = v_57.f_4.clone();
t_59 = k_strata_substrate_ui_Viewer_may_open_2f1aab62_u(a0.clone(), t_58);
if (t_59) != 0 {
t_60 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_61 = a1.f_9.clone();
t_62 = v_57.f_1.clone();
t_63 = k_std_map_get_da988c1c_u(t_60, t_61, t_62);
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
r_66 = Tstd_Option_e7b653d4 { v: Arc::new(__nm_Tstd_Option_e7b653d4::C0) };
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_64 = __f0.clone();
t_65 = v_64.f_3.clone();
r_66 = Tstd_Option_e7b653d4 { v: Arc::new(__nm_Tstd_Option_e7b653d4::C1(t_65)) };
}
_ => {
__nm_trap();
}
}
}
x_67 = r_66;
{ let __nm_s = x_67.clone();
match &*__nm_s.v {
__nm_Tstd_Option_e7b653d4::C0 => {
r_71 = 0u8;
}
__nm_Tstd_Option_e7b653d4::C1(__f0) => {
v_68 = __f0.clone();
t_69 = Big::S(0i64);
t_70 = k_std_map_size_f1cf562f(v_68);
r_71 = __nm_blt(t_69, t_70);
}
_ => {
__nm_trap();
}
}
}
x_72 = r_71;
{ let __nm_s = x_67;
match &*__nm_s.v {
__nm_Tstd_Option_e7b653d4::C0 => {
r_79 = 0u8;
}
__nm_Tstd_Option_e7b653d4::C1(__f0) => {
v_73 = __f0.clone();
t_77 = { let __c0 = a0.clone(); (Arc::new(move |_a0: Tstrata_types_ViewSection| -> u8 { k_strata_substrate_ui_Viewer_kept_30c56ee2_u_l_74(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewSection) -> u8>) };
t_78 = k_std_map_values_20b7eab2(v_73);
r_79 = k_std_array_any_fafb3e2c_u(t_77, t_78);
}
_ => {
__nm_trap();
}
}
}
x_80 = r_79;
t_81 = k_strata_kernel_ui_elements_69a404f6(a1.clone());
t_82 = Tstd_Tuple2_63fbd647 { f_0: x_72, f_1: x_80 };
t_83 = t_82;
t_85 = 0u64;
t_86 = (t_81.len() as u64);
'l_L_87: loop {
__nm_tick("strata.substrate.ui.Viewer.kept");
if ((((t_85) >= (t_86)) as u8)) != 0 {
break 'l_L_87;
} else {
}
t_84 = t_81[__nm_ix(t_85)].clone();
t_88 = t_84.f_1.clone();
{ let __nm_s = t_88;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_89 = __f0.clone();
r_113 = t_83;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_90 = __f0.clone();
t_91 = v_90.f_0.clone();
t_92 = t_52.f_0.clone();
t_93 = __nm_seq(&*(t_91), &*(t_92));
if (t_93) != 0 {
t_94 = t_83.f_1.clone();
t_95 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_96 = t_84.f_0.clone();
t_97 = k_std_set_has_d3ea80de_u(t_95, x_21.clone(), t_96);
t_98 = ((t_94) | (t_97));
r_99 = Tstd_Tuple2_63fbd647 { f_0: 1u8, f_1: t_98 };
} else {
r_99 = t_83;
}
r_113 = r_99;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_100 = __f0.clone();
t_101 = v_100.f_0.clone();
t_102 = t_52.f_0.clone();
t_103 = __nm_seq(&*(t_101), &*(t_102));
if (t_103) != 0 {
t_104 = t_83.f_1.clone();
t_105 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_106 = t_84.f_0.clone();
t_107 = k_std_set_has_d3ea80de_u(t_105, x_48.clone(), t_106);
t_108 = ((t_104) | (t_107));
r_109 = Tstd_Tuple2_63fbd647 { f_0: 1u8, f_1: t_108 };
} else {
r_109 = t_83;
}
r_113 = r_109;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_110 = __f0.clone();
r_113 = t_83;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_111 = __f0.clone();
r_113 = t_83;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_112 = __f0.clone();
r_113 = t_83;
}
_ => {
__nm_trap();
}
}
}
t_83 = r_113;
t_85 = (t_85).wrapping_add(1u64);
}
x_114 = t_83;
t_115 = x_114.f_1.clone();
t_116 = x_114.f_0.clone();
t_117 = ((t_116) ^ (1u8));
t_118 = ((t_115) | (t_117));
if (t_118) != 0 {
t_119 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_120 = t_52.f_0.clone();
r_121 = k_std_set_insert_9d1a40e7_u(t_119, t_51, t_120);
} else {
r_121 = t_51;
}
r_122 = r_121;
} else {
r_122 = t_51;
}
r_128 = r_122;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_123 = __f0.clone();
r_128 = t_51;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_124 = __f0.clone();
r_128 = t_51;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_125 = __f0.clone();
r_128 = t_51;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_126 = __f0.clone();
r_128 = t_51;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_127 = __f0.clone();
r_128 = t_51;
}
_ => {
__nm_trap();
}
}
}
t_51 = r_128;
t_53 = (t_53).wrapping_add(1u64);
}
x_129 = t_51;
return Tstrata_substrate_ui_Kept { f_0: x_21, f_1: x_48, f_2: x_129 };
}

pub fn k_strata_substrate_ui_Viewer_kept_30c56ee2_u_l_74(mut cp_75: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ViewSection) -> u8 {
let mut t_76: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
t_76 = a0.f_0.clone();
return k_strata_substrate_ui_Viewer_may_query_73c92737_u(cp_75, t_76);
}

pub fn k_strata_substrate_ui_Viewer_may_invoke_f9866706_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Arc<str>) -> u8 {
let mut t_0: u8 = 0u8;
let mut t_1: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_2: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_3: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_4: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_5: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_6: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_7: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_8: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_9: Tstrata_types_TenantOperationInvokers = Tstrata_types_TenantOperationInvokers::__nm_zero();
let mut t_10: u8 = 0u8;
let mut t_11: Big = Big::default();
let mut t_12: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_14: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_15: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_16: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_17: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut r_20: u8 = 0u8;
let mut r_21: u8 = 0u8;
let mut t_22: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_23: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8> = (Arc::new(|_p0: Tstd_Tuple2_075b27df| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8>);
let mut t_29: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_30: Arc<Vec<Tstd_Tuple2_075b27df>> = Arc::new(Vec::new());
let mut r_31: u8 = 0u8;
let mut r_32: u8 = 0u8;
let mut r_33: u8 = 0u8;
t_0 = a0.f_2.clone();
if (t_0) != 0 {
t_1 = a0.f_0.clone();
t_2 = t_1.f_5.clone();
t_3 = t_2.f_12.clone();
{ let __nm_s = t_3;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_21 = 0u8;
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_6 = Tstrata_types_TenantOperationId { f_0: a1.clone() };
t_7 = k_std_map_get_086d788b_u(t_5, v_4, t_6);
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_20 = 0u8;
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_8 = __f0.clone();
t_9 = v_8.f_3.clone();
t_10 = t_9.f_0.clone();
t_11 = Big::S(0i64);
t_12 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_13 = t_9.f_1.clone();
t_14 = a0.f_0.clone();
t_15 = a0.f_1.clone();
t_16 = k_strata_kernel_rules_roles_of_b70b3808_u(t_14, t_15);
t_17 = k_std_set_inter_a80d9909_u(t_12, t_13, t_16);
t_18 = k_std_set_size_906a4d9b(t_17);
t_19 = __nm_blt(t_11, t_18);
r_20 = ((t_10) | (t_19));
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
if (r_21) != 0 {
t_22 = a0.f_3.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_31 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_23 = __f0.clone();
t_28 = { let __c0 = a1; (Arc::new(move |_a0: Tstd_Tuple2_075b27df| -> u8 { k_strata_substrate_ui_Viewer_may_invoke_f9866706_u_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstd_Tuple2_075b27df) -> u8>) };
t_29 = a0.f_0.clone();
t_30 = k_strata_kernel_agents_visible_operations_713587f8_u(t_29, v_23);
r_31 = k_std_array_any_5f8b51ab_u(t_28, t_30);
}
_ => {
__nm_trap();
}
}
}
r_32 = r_31;
} else {
r_32 = 0u8;
}
r_33 = r_32;
} else {
r_33 = 0u8;
}
return r_33;
}

pub fn k_strata_substrate_ui_Viewer_may_invoke_f9866706_u_l_24(mut cp_27: Arc<str>, mut a0: Tstd_Tuple2_075b27df) -> u8 {
let mut t_25: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_26: Arc<str> = Arc::<str>::from("");
t_25 = a0.f_0.clone();
t_26 = t_25.f_0.clone();
return __nm_seq(&*(t_26), &*(cp_27));
}

pub fn k_strata_substrate_ui_Viewer_may_open_2f1aab62_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_UiAuth) -> u8 {
let mut r_0: u8 = 0u8;
{ let __nm_s = a1;
match &*__nm_s.v {
__nm_Tstrata_types_UiAuth::C0 => {
r_0 = 1u8;
}
__nm_Tstrata_types_UiAuth::C1 => {
r_0 = a0.f_2.clone();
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
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_6: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_7: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_8: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_9: u8 = 0u8;
t_2 = cp_1.f_0.clone();
t_3 = t_2.f_5.clone();
t_4 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_5 = t_3.f_8.clone();
t_6 = k_std_map_get_44a7418e_u(t_4, t_5, a0);
{ let __nm_s = t_6;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_7 = __f0.clone();
t_8 = v_7.f_1.clone();
r_9 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(cp_1, t_8);
}
_ => {
__nm_trap();
}
}
}
return r_9;
}

pub fn k_strata_substrate_ui_Viewer_may_query_73c92737_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_QueryId) -> u8 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_3: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_4: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_5: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_6: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut r_7: u8 = 0u8;
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
t_2 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_3 = t_1.f_8.clone();
t_4 = k_std_map_get_44a7418e_u(t_2, t_3, a1);
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_7 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_5 = __f0.clone();
t_6 = v_5.f_1.clone();
r_7 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(a0, t_6);
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ObjectTypeId) -> u8 {
let mut x_7: Arc<dyn Fn(Tstrata_types_Principal) -> u8> = (Arc::new(|_p0: Tstrata_types_Principal| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>);
let mut t_8: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_9: u8 = 0u8;
let mut t_10: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_11: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_12: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_13: u8 = 0u8;
let mut r_14: u8 = 0u8;
x_7 = { let __c0 = cp_1.f_0.clone(); let __c1 = a0; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_2(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
t_8 = cp_1.f_1.clone();
t_9 = (&*(x_7.clone()))(t_8);
if (t_9) != 0 {
t_10 = cp_1.f_3.clone();
{ let __nm_s = t_10;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_13 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_11 = __f0.clone();
t_12 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_11)) };
r_13 = (&*(x_7))(t_12);
}
_ => {
__nm_trap();
}
}
}
r_14 = r_13;
} else {
r_14 = 0u8;
}
return r_14;
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_2(mut cp_3: Tstrata_types_TenantState, mut cp_5: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Principal) -> u8 {
let mut t_4: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_6: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
t_4 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_6 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_5)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_3, a0, t_4, t_6);
}

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut x_5: Arc<dyn Fn(Tstrata_types_Principal) -> u8> = (Arc::new(|_p0: Tstrata_types_Principal| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>);
let mut t_6: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_7: u8 = 0u8;
let mut t_8: Tstd_Option_1e1b3699 = Tstd_Option_1e1b3699::__nm_zero();
let mut v_9: Tstrata_types_PrincipalId = Tstrata_types_PrincipalId::__nm_zero();
let mut t_10: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut r_11: u8 = 0u8;
let mut r_12: u8 = 0u8;
x_5 = { let __c0 = a0.f_0.clone(); let __c1 = a1; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
t_6 = a0.f_1.clone();
t_7 = (&*(x_5.clone()))(t_6);
if (t_7) != 0 {
t_8 = a0.f_3.clone();
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_1e1b3699::C0 => {
r_11 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
v_9 = __f0.clone();
t_10 = Tstrata_types_Principal { v: Arc::new(__nm_Tstrata_types_Principal::C2(v_9)) };
r_11 = (&*(x_5))(t_10);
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

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_l_0(mut cp_1: Tstrata_types_TenantState, mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Principal) -> u8 {
let mut t_2: Tstrata_types_Action = Tstrata_types_Action::__nm_zero();
let mut t_4: Tstrata_types_Resource = Tstrata_types_Resource::__nm_zero();
t_2 = Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) };
t_4 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_3)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_1, a0, t_2, t_4);
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut t_0: Tstd_Option_28e54c83 = Tstd_Option_28e54c83::__nm_zero();
let mut v_1: Tstrata_types_Expr = Tstrata_types_Expr::__nm_zero();
let mut x_2: Arc<str> = Arc::<str>::from("");
let mut t_3: u8 = 0u8;
let mut t_4: u8 = 0u8;
let mut t_5: u8 = 0u8;
let mut t_6: u8 = 0u8;
let mut t_7: u8 = 0u8;
let mut t_8: u8 = 0u8;
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_11: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut x_12: Tstd_Set_a4e5261e = Tstd_Set_a4e5261e::__nm_zero();
let mut t_13: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_14: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_15: Tstd_Option_f8e46209 = Tstd_Option_f8e46209::__nm_zero();
let mut t_16: Tstd_Map_7ba94ddd = Tstd_Map_7ba94ddd::__nm_zero();
let mut t_17: Tstrata_types_Timestamp = Tstrata_types_Timestamp::__nm_zero();
let mut t_18: Tstrata_types_Principal = Tstrata_types_Principal::__nm_zero();
let mut t_19: Tstd_Option_af2ab5ca = Tstd_Option_af2ab5ca::__nm_zero();
let mut x_20: Tstrata_kernel_expr_Env = Tstrata_kernel_expr_Env::__nm_zero();
let mut t_21: Tstrata_types_Result_f9bc265d = Tstrata_types_Result_f9bc265d::__nm_zero();
let mut v_22: u8 = 0u8;
let mut v_23: Tstrata_types_EvalError = Tstrata_types_EvalError::__nm_zero();
let mut r_24: u8 = 0u8;
let mut r_25: u8 = 0u8;
let mut r_26: u8 = 0u8;
t_0 = a1.f_6.clone();
{ let __nm_s = t_0;
match &*__nm_s.v {
__nm_Tstd_Option_28e54c83::C0 => {
r_26 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
v_1 = __f0.clone();
x_2 = k_strata_kernel_json_str_types_Expr_b38783a3(v_1.clone());
t_3 = k_std_str_contains_d3ca5232_u(x_2.clone(), Arc::<str>::from("\"Var\""));
t_4 = k_std_str_contains_d3ca5232_u(x_2.clone(), Arc::<str>::from("\"Through\""));
t_5 = k_std_str_contains_d3ca5232_u(x_2.clone(), Arc::<str>::from("\"Param\""));
t_6 = k_std_str_contains_d3ca5232_u(x_2, Arc::<str>::from("\"Now\""));
t_7 = ((t_5) | (t_6));
t_8 = ((t_4) | (t_7));
t_9 = ((t_3) | (t_8));
if (t_9) != 0 {
r_25 = 1u8;
} else {
t_10 = a0.f_0.clone();
t_11 = a0.f_1.clone();
x_12 = k_strata_kernel_rules_roles_of_b70b3808_u(t_10, t_11);
t_13 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_14 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_15 = Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) };
t_16 = k_std_map_empty_a5915e25();
t_17 = Tstrata_types_Timestamp { f_0: (0u64 as i64) };
t_18 = a0.f_1.clone();
t_19 = Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) };
x_20 = Tstrata_kernel_expr_Env { f_0: t_13, f_1: t_14, f_2: t_15, f_3: t_16, f_4: t_17, f_5: t_18, f_6: x_12, f_7: t_19 };
t_21 = k_strata_kernel_expr_holds_7b3c8b1f_u(v_1, x_20);
{ let __nm_s = t_21;
match &*__nm_s.v {
__nm_Tstrata_types_Result_f9bc265d::C0(__f0) => {
v_22 = __f0.clone();
r_24 = v_22;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
v_23 = __f0.clone();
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

pub fn k_strata_substrate_ui_action_of_ec483613(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_action_of_ec483613_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_0(mut cp_38: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = a0; let __c1 = cp_38; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_action_of_ec483613_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_1(mut cp_36: Tstrata_substrate_ui_Narrow, mut cp_37: Tstrata_types_TenantSchema, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_36; let __c1 = a0; let __c2 = cp_37; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_action_of_ec483613_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_2(mut cp_6: Tstrata_substrate_ui_Narrow, mut cp_9: Arc<str>, mut cp_24: Tstrata_types_TenantSchema, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut v_3: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_4: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_5: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_8: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_10: u8 = 0u8;
let mut t_11: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut x_12: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_16: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_17: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_18: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_19: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_20: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_21: Tstd_Option_3624ff86 = Tstd_Option_3624ff86::__nm_zero();
let mut x_22: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut t_23: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_25: Arc<str> = Arc::<str>::from("");
let mut x_26: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_30: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut r_31: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
let mut v_32: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_33: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_34: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_35: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_3 = __f0.clone();
r_35 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_4 = __f0.clone();
r_35 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_5 = __f0.clone();
t_8 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_action_of_ec483613_l_7(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_10 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_6.clone(), t_8, cp_9);
if (t_10) != 0 {
t_11 = v_5.f_7.clone();
x_12 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u(cp_6.clone(), t_11);
t_13 = v_5.f_0.clone();
t_14 = v_5.f_1.clone();
t_15 = v_5.f_2.clone();
t_16 = v_5.f_3.clone();
t_17 = v_5.f_4.clone();
t_18 = v_5.f_5.clone();
t_19 = v_5.f_6.clone();
t_20 = v_5.f_8.clone();
t_21 = v_5.f_9.clone();
x_22 = Tstrata_types_UiAction { f_0: t_13, f_1: t_14, f_2: t_15, f_3: t_16, f_4: t_17, f_5: t_18, f_6: t_19, f_7: x_12, f_8: t_20, f_9: t_21 };
t_23 = v_5.f_2.clone();
t_25 = t_23.f_0.clone();
x_26 = k_strata_substrate_ui_operation_shape_29c57a22_u(cp_24, t_25, cp_6);
t_27 = v_5.f_0.clone();
t_28 = k_strata_kernel_json_types_UiAction_c921e25c(x_22);
t_29 = k_strata_substrate_ui_with_shape_67235d9d_u(t_28, x_26);
t_30 = Tstd_Tuple2_10f8778a { f_0: t_27, f_1: t_29 };
r_31 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_30)) };
} else {
r_31 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
r_35 = r_31;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_32 = __f0.clone();
r_35 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_33 = __f0.clone();
r_35 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_34 = __f0.clone();
r_35 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_35;
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_7(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_1.clone();
}

pub fn k_strata_substrate_ui_build_35c397a2_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_substrate_ui_Narrow) -> Tstrata_substrate_ui_Definition {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_8: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_9: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_10: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_11: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_12: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_13: Tstd_Option_6aa346c5 = Tstd_Option_6aa346c5::__nm_zero();
let mut v_14: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_19: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_23: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_25: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut t_26: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut t_27: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_28: u64 = 0u64;
let mut t_29: u64 = 0u64;
let mut t_31: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_32: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_34: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: u8 = 0u8;
let mut t_37: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_38: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_39: Arc<str> = Arc::<str>::from("");
let mut t_40: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>> = (Arc::new(|_p0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>);
let mut x_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>> = (Arc::new(|_p0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>);
let mut x_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Arc<str> = Arc::<str>::from("");
let mut t_46: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>> = (Arc::new(|_p0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>);
let mut x_47: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_48: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_50: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_52: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_55: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_56: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_57: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_58: Arc<str> = Arc::<str>::from("");
let mut t_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_61: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_64: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_65: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_66: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_67: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_68: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_69: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_71: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_72: Arc<str> = Arc::<str>::from("");
let mut t_73: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut x_74: Arc<str> = Arc::<str>::from("");
let mut t_75: Arc<str> = Arc::<str>::from("");
let mut t_76: Arc<str> = Arc::<str>::from("");
let mut t_77: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_78: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_79: Arc<str> = Arc::<str>::from("");
let mut t_80: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_81: Tstrata_types_UiScreenKind = Tstrata_types_UiScreenKind::__nm_zero();
let mut t_82: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_83: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_84: Tstrata_types_UiAuth = Tstrata_types_UiAuth::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_86: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_87: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_88: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut x_89: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_90: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_91: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_95: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut v_96: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_97: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_98: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_99: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_100: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_101: Tstd_Tuple2_2187883f = Tstd_Tuple2_2187883f::__nm_zero();
let mut t_102: Big = Big::default();
let mut t_103: Big = Big::default();
let mut t_104: u8 = 0u8;
let mut x_105: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut x_106: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_107: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>);
let mut t_108: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_109: Arc<str> = Arc::<str>::from("");
let mut t_110: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_111: u64 = 0u64;
let mut t_112: Tstrata_substrate_ui_Manifest = Tstrata_substrate_ui_Manifest::__nm_zero();
let mut t_113: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_114: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_115: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_116: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_117: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_118: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_119: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_120: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_121: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_122: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_123: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_124: Arc<str> = Arc::<str>::from("");
let mut t_125: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_126: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_127: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_128: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_129: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut t_130: Tstd_Option_fc93d43d = Tstd_Option_fc93d43d::__nm_zero();
let mut x_131: Tstrata_substrate_ui_ManifestEntry = Tstrata_substrate_ui_ManifestEntry::__nm_zero();
let mut t_132: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut x_133: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>> = Arc::new(Vec::new());
let mut t_134: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_135: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_136: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_137: Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>);
let mut t_138: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_139: Arc<str> = Arc::<str>::from("");
let mut t_140: Tstrata_types_SchemaVersion = Tstrata_types_SchemaVersion::__nm_zero();
let mut t_141: u64 = 0u64;
let mut t_142: Tstrata_substrate_ui_Manifest = Tstrata_substrate_ui_Manifest::__nm_zero();
let mut r_143: Tstrata_substrate_ui_Definition = Tstrata_substrate_ui_Definition::__nm_zero();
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
t_7 = t_3.f_1.clone();
{ let __nm_s = t_7;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_8 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_9 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_10 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_11 = __f0.clone();
r_20 = t_2;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_12 = __f0.clone();
t_13 = k_strata_substrate_ui_Narrow_message_64f2611c_u(a1.clone(), v_12);
{ let __nm_s = t_13;
match &*__nm_s.v {
__nm_Tstd_Option_6aa346c5::C0 => {
r_18 = t_2;
}
__nm_Tstd_Option_6aa346c5::C1(__f0) => {
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = t_3.f_0.clone();
t_17 = k_strata_kernel_json_types_UiErrorMessage_2d82e2c1(v_14);
r_18 = k_std_map_insert_a965dc39_u(t_15, t_2, t_16, t_17);
}
_ => {
__nm_trap();
}
}
}
r_20 = r_18;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_19 = __f0.clone();
r_20 = t_2;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_20;
t_4 = (t_4).wrapping_add(1u64);
}
x_21 = t_2;
t_22 = k_strata_kernel_ui_elements_69a404f6(a0.clone());
t_23 = Arc::new(Vec::<Tstrata_substrate_ui_ManifestEntry>::new());
t_24 = k_std_map_empty_0cbb3f3c();
t_25 = Tstd_Tuple2_2187883f { f_0: t_23, f_1: t_24 };
t_26 = t_25;
t_28 = 0u64;
t_29 = (t_22.len() as u64);
'l_L_30: loop {
__nm_tick("strata.substrate.ui.build");
if ((((t_28) >= (t_29)) as u8)) != 0 {
break 'l_L_30;
} else {
}
t_27 = t_22[__nm_ix(t_28)].clone();
t_31 = t_27.f_1.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_32 = __f0.clone();
t_34 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_build_35c397a2_u_l_33(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_35 = t_27.f_0.clone();
t_36 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(a1.clone(), t_34, t_35);
if (t_36) != 0 {
t_37 = v_32.f_1.clone();
x_38 = k_strata_substrate_ui_section_shapes_4580cc46_u(a0.clone(), t_37, a1.clone());
t_39 = t_27.f_0.clone();
t_40 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_form_of_5b4182b5(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_41 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_39, a1.clone(), t_40);
t_42 = t_27.f_0.clone();
t_43 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_action_of_ec483613(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_44 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_42, a1.clone(), t_43);
t_45 = t_27.f_0.clone();
t_46 = { (Arc::new(move |_a0: Tstrata_types_TenantSchema| -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> { k_strata_substrate_ui_live_of_50d8820a(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) };
x_47 = k_strata_substrate_ui_on_screen_885324c0_u(a0.clone(), t_45, a1.clone(), t_46);
t_48 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_50 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_52 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_55 = k_std_map_empty_0cbb3f3c();
t_56 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("screen"))) };
t_57 = k_std_map_insert_a965dc39_u(t_54, t_55, Arc::<str>::from("kind"), t_56);
t_58 = t_27.f_0.clone();
t_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_58)) };
t_60 = k_std_map_insert_a965dc39_u(t_53, t_57, Arc::<str>::from("id"), t_59);
t_61 = k_strata_kernel_json_types_UiScreen_94ceb609(v_32.clone());
t_62 = k_std_map_insert_a965dc39_u(t_52, t_60, Arc::<str>::from("screen"), t_61);
t_63 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_38)) };
t_64 = k_std_map_insert_a965dc39_u(t_51, t_62, Arc::<str>::from("sections"), t_63);
t_65 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_41)) };
t_66 = k_std_map_insert_a965dc39_u(t_50, t_64, Arc::<str>::from("forms"), t_65);
t_67 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_44)) };
t_68 = k_std_map_insert_a965dc39_u(t_49, t_66, Arc::<str>::from("actions"), t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_47)) };
t_70 = k_std_map_insert_a965dc39_u(t_48, t_68, Arc::<str>::from("live"), t_69);
x_71 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_70)) };
x_72 = k_strata_kernel_canon_hash_of_d98d0076(x_71.clone());
t_73 = v_32.f_1.clone();
x_74 = t_73.f_0.clone();
t_75 = t_27.f_0.clone();
t_76 = v_32.f_0.clone();
t_77 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_76)) };
t_78 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(x_74)) };
t_79 = v_32.f_2.clone();
t_80 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_79)) };
t_81 = v_32.f_3.clone();
t_82 = k_strata_kernel_json_types_UiScreenKind_3d2e1db9(t_81);
t_83 = k_strata_substrate_ui_text_of_b355fb82(t_82);
t_84 = v_32.f_4.clone();
t_85 = k_strata_kernel_json_types_UiAuth_d0fd9064(t_84);
t_86 = k_strata_substrate_ui_text_of_b355fb82(t_85);
t_87 = v_32.f_5.clone();
t_88 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C1(t_87)) };
x_89 = Tstrata_substrate_ui_ManifestEntry { f_0: Arc::<str>::from("screen"), f_1: t_75, f_2: x_72.clone(), f_3: t_77, f_4: t_78, f_5: t_80, f_6: t_83, f_7: t_86, f_8: t_88 };
t_90 = t_26.f_0.clone();
t_91 = { let mut __t = t_90; let __v = x_89; __nm_push("strata.substrate.ui.build", &mut __t, __v); __t };
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = t_26.f_1.clone();
t_94 = k_std_map_insert_a965dc39_u(t_92, t_93, x_72, x_71);
r_95 = Tstd_Tuple2_2187883f { f_0: t_91, f_1: t_94 };
} else {
r_95 = t_26;
}
r_101 = r_95;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_96 = __f0.clone();
r_101 = t_26;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_97 = __f0.clone();
r_101 = t_26;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_98 = __f0.clone();
r_101 = t_26;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_99 = __f0.clone();
r_101 = t_26;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_100 = __f0.clone();
r_101 = t_26;
}
_ => {
__nm_trap();
}
}
}
t_26 = r_101;
t_28 = (t_28).wrapping_add(1u64);
}
t_102 = k_std_map_size_a9803e75(x_21.clone());
t_103 = Big::S(0i64);
t_104 = __nm_beq(t_102, t_103);
if (t_104) != 0 {
x_105 = t_26.f_0.clone();
x_106 = t_26.f_1.clone();
t_107 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_108 = k_strata_kernel_json_array_1e416ad6_u(t_107, x_105.clone());
t_109 = k_strata_kernel_canon_hash_of_d98d0076(t_108);
t_110 = a0.f_0.clone();
t_111 = t_110.f_0.clone();
t_112 = Tstrata_substrate_ui_Manifest { f_0: t_109, f_1: t_111, f_2: x_105 };
r_143 = Tstrata_substrate_ui_Definition { f_0: t_112, f_1: x_106 };
} else {
t_113 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_114 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_115 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_116 = k_std_map_empty_0cbb3f3c();
t_117 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("errors"))) };
t_118 = k_std_map_insert_a965dc39_u(t_115, t_116, Arc::<str>::from("kind"), t_117);
t_119 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("errors"))) };
t_120 = k_std_map_insert_a965dc39_u(t_114, t_118, Arc::<str>::from("id"), t_119);
t_121 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(x_21)) };
t_122 = k_std_map_insert_a965dc39_u(t_113, t_120, Arc::<str>::from("messages"), t_121);
x_123 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_122)) };
x_124 = k_strata_kernel_canon_hash_of_d98d0076(x_123.clone());
t_125 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_126 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_127 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_128 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_129 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
t_130 = Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) };
x_131 = Tstrata_substrate_ui_ManifestEntry { f_0: Arc::<str>::from("errors"), f_1: Arc::<str>::from("errors"), f_2: x_124.clone(), f_3: t_125, f_4: t_126, f_5: t_127, f_6: t_128, f_7: t_129, f_8: t_130 };
t_132 = t_26.f_0.clone();
x_133 = { let mut __t = t_132; let __v = x_131; __nm_push("strata.substrate.ui.build", &mut __t, __v); __t };
t_134 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_135 = t_26.f_1.clone();
x_136 = k_std_map_insert_a965dc39_u(t_134, t_135, x_124, x_123);
t_137 = { (Arc::new(move |_a0: Tstrata_substrate_ui_ManifestEntry| -> Tstrata_types_Json { k_strata_substrate_json_ui_ManifestEntry_a0ef1b0a(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_ManifestEntry) -> Tstrata_types_Json>) };
t_138 = k_strata_kernel_json_array_1e416ad6_u(t_137, x_133.clone());
t_139 = k_strata_kernel_canon_hash_of_d98d0076(t_138);
t_140 = a0.f_0.clone();
t_141 = t_140.f_0.clone();
t_142 = Tstrata_substrate_ui_Manifest { f_0: t_139, f_1: t_141, f_2: x_133 };
r_143 = Tstrata_substrate_ui_Definition { f_0: t_142, f_1: x_136 };
}
return r_143;
}

pub fn k_strata_substrate_ui_build_35c397a2_u_l_33(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2.clone();
}

pub fn k_strata_substrate_ui_definition_40f6d044(mut a0: Tstrata_types_TenantSchema) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut t_1: Tstd_Option_91649729 = Tstd_Option_91649729::__nm_zero();
let mut t_2: Tstrata_substrate_ui_Narrow = Tstrata_substrate_ui_Narrow::__nm_zero();
t_0 = Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) };
t_1 = Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) };
t_2 = Tstrata_substrate_ui_Narrow { f_0: t_0, f_1: t_1 };
return k_strata_substrate_ui_build_35c397a2_u(a0, t_2);
}

pub fn k_strata_substrate_ui_definition_for_3cf60eaf(mut a0: Tstrata_substrate_ui_Viewer) -> Tstrata_substrate_ui_Definition {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_2: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Tstd_Option_0c3d9270 = Tstd_Option_0c3d9270::__nm_zero();
let mut t_5: Tstd_Option_91649729 = Tstd_Option_91649729::__nm_zero();
let mut t_6: Tstrata_substrate_ui_Narrow = Tstrata_substrate_ui_Narrow::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
x_2 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(a0.clone(), t_1);
t_3 = t_0.f_5.clone();
t_4 = Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C1(a0)) };
t_5 = Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C1(x_2)) };
t_6 = Tstrata_substrate_ui_Narrow { f_0: t_4, f_1: t_5 };
return k_strata_substrate_ui_build_35c397a2_u(t_3, t_6);
}

pub fn k_strata_substrate_ui_fingerprinted_53114fbd(mut a0: Tstd_Map_3e2222ea) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_1: Arc<str> = Arc::<str>::from("");
let mut t_2: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_3: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(a0.clone())) };
x_1 = k_strata_kernel_canon_hash_of_d98d0076(t_0);
t_2 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_3 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_1)) };
t_4 = k_std_map_insert_a965dc39_u(t_2, a0, Arc::<str>::from("fingerprint"), t_3);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_form_of_5b4182b5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_0(mut cp_35: Tstrata_types_TenantSchema, mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { let __c0 = a0; let __c1 = cp_35; (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_form_of_5b4182b5_l_1(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_1(mut cp_33: Tstrata_substrate_ui_Narrow, mut cp_34: Tstrata_types_TenantSchema, mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { let __c0 = cp_33; let __c1 = a0; let __c2 = cp_34; (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_form_of_5b4182b5_l_2(__c0.clone(), __c1.clone(), __c2.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_2(mut cp_5: Tstrata_substrate_ui_Narrow, mut cp_8: Arc<str>, mut cp_20: Tstrata_types_TenantSchema, mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut v_3: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_4: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7> = (Arc::new(|_p0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>);
let mut t_9: u8 = 0u8;
let mut t_10: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut x_11: Tstrata_types_UiOutcome = Tstrata_types_UiOutcome::__nm_zero();
let mut t_12: Arc<str> = Arc::<str>::from("");
let mut t_13: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_14: Arc<Vec<Tstrata_types_UiField>> = Arc::new(Vec::new());
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut t_16: Tstrata_types_UiErrorDisplay = Tstrata_types_UiErrorDisplay::__nm_zero();
let mut t_17: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut x_18: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut t_19: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut x_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut r_27: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
let mut v_28: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_29: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_30: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_31: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_32: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_3 = __f0.clone();
r_32 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_4 = __f0.clone();
t_7 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_form_of_5b4182b5_l_6(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_9 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_5.clone(), t_7, cp_8);
if (t_9) != 0 {
t_10 = v_4.f_4.clone();
x_11 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u(cp_5.clone(), t_10);
t_12 = v_4.f_0.clone();
t_13 = v_4.f_1.clone();
t_14 = v_4.f_2.clone();
t_15 = v_4.f_3.clone();
t_16 = v_4.f_5.clone();
t_17 = v_4.f_6.clone();
x_18 = Tstrata_types_UiForm { f_0: t_12, f_1: t_13, f_2: t_14, f_3: t_15, f_4: x_11, f_5: t_16, f_6: t_17 };
t_19 = v_4.f_1.clone();
t_21 = t_19.f_0.clone();
x_22 = k_strata_substrate_ui_operation_shape_29c57a22_u(cp_20, t_21, cp_5);
t_23 = v_4.f_0.clone();
t_24 = k_strata_kernel_json_types_UiForm_3b7013e9(x_18);
t_25 = k_strata_substrate_ui_with_shape_67235d9d_u(t_24, x_22);
t_26 = Tstd_Tuple2_10f8778a { f_0: t_23, f_1: t_25 };
r_27 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_26)) };
} else {
r_27 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
r_32 = r_27;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_28 = __f0.clone();
r_32 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_29 = __f0.clone();
r_32 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_30 = __f0.clone();
r_32 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_31 = __f0.clone();
r_32 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_6(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_0.clone();
}

pub fn k_strata_substrate_ui_kind_object_b3016448(mut a0: Arc<str>) -> Tstd_Option_e247e6e2 {
let mut x_0: Big = Big::default();
let mut t_1: Big = Big::default();
let mut t_2: u8 = 0u8;
let mut t_3: Big = Big::default();
let mut t_4: Big = Big::default();
let mut t_5: Big = Big::default();
let mut t_6: Big = Big::default();
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Big = Big::default();
let mut t_10: u64 = 0u64;
let mut x_11: Arc<str> = Arc::<str>::from("");
let mut x_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: u8 = 0u8;
let mut t_15: Big = Big::default();
let mut t_16: Big = Big::default();
let mut t_17: u64 = 0u64;
let mut r_18: Arc<str> = Arc::<str>::from("");
let mut x_19: Arc<str> = Arc::<str>::from("");
let mut t_20: Tstrata_types_Result_7a93bc8b = Tstrata_types_Result_7a93bc8b::__nm_zero();
let mut v_21: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_22: Tstrata_kernel_model_TypeConstraintViolation = Tstrata_kernel_model_TypeConstraintViolation::__nm_zero();
let mut r_23: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
let mut r_24: Tstd_Option_e247e6e2 = Tstd_Option_e247e6e2::__nm_zero();
x_0 = k_std_str_find_f01bda8b_u(a0.clone(), Arc::<str>::from(":"));
t_1 = Big::S(0i64);
t_2 = __nm_blt(x_0.clone(), t_1);
if (t_2) != 0 {
r_24 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
} else {
t_3 = Big::S(1i64);
t_4 = __nm_badd(x_0.clone(), t_3);
t_5 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
t_6 = __nm_bsub(t_5, x_0);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*(a0.clone()))) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*(a0.clone()), ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(a0.clone()), t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_11 = __nm_sslice(&*(a0), ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
x_12 = k_std_str_find_f01bda8b_u(x_11.clone(), Arc::<str>::from("."));
t_13 = Big::S(0i64);
t_14 = __nm_blt(x_12.clone(), t_13);
if (t_14) != 0 {
r_18 = x_11;
} else {
t_15 = Big::S(0i64);
t_16 = __nm_bofu(((__nm_sblen(&*(x_11.clone()))) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(x_12.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_15.clone()), x_12.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_17 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(x_12.clone())) as u64));
if ((((((__nm_sbound(&*(x_11.clone()), ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(x_11.clone()), t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
r_18 = __nm_sslice(&*(x_11), ((__nm_btos(t_15)) as u64), ((__nm_btos(x_12)) as u64));
}
x_19 = r_18;
t_20 = k_strata_kernel_model_ObjectTypeId_new_a0bd6147(x_19);
{ let __nm_s = t_20;
match &*__nm_s.v {
__nm_Tstrata_types_Result_7a93bc8b::C0(__f0) => {
v_21 = __f0.clone();
r_23 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C1(v_21)) };
}
__nm_Tstrata_types_Result_7a93bc8b::C1(__f0) => {
v_22 = __f0.clone();
r_23 = Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) };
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

pub fn k_strata_substrate_ui_live_of_50d8820a(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_live_of_50d8820a_l_0(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_0(mut a0: Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> {
return { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { k_strata_substrate_ui_live_of_50d8820a_l_1(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_1(mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> {
return { (Arc::new(move |_a0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { k_strata_substrate_ui_live_of_50d8820a_l_2(_a0) }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>) };
}

pub fn k_strata_substrate_ui_live_of_50d8820a_l_2(mut a0: Tstrata_types_UiElement) -> Tstd_Option_48120f70 {
let mut v_3: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut v_4: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_5: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_6: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_9: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut v_10: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_11: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_12: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_3 = __f0.clone();
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_4 = __f0.clone();
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_5 = __f0.clone();
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_6 = __f0.clone();
t_7 = v_6.f_0.clone();
t_8 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30(v_6);
t_9 = Tstd_Tuple2_10f8778a { f_0: t_7, f_1: t_8 };
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_9)) };
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_10 = __f0.clone();
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_11 = __f0.clone();
r_12 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_substrate_ui_lookup_shape_562970b8_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_QueryId, mut a2: Tstrata_types_AggregateId) -> Tstrata_types_Json {
let mut t_0: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_2: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_3: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_4: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut r_6: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_7: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut x_8: Tstd_Option_414b82b7 = Tstd_Option_414b82b7::__nm_zero();
let mut v_9: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_11: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_12: Tstrata_types_AggregateDef = Tstrata_types_AggregateDef::__nm_zero();
let mut r_13: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut x_14: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut t_15: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_18: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_20: Arc<str> = Arc::<str>::from("");
let mut r_21: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_22: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_26: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut r_28: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_29: Arc<str> = Arc::<str>::from("");
let mut r_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_31: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_32: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_33: Arc<str> = Arc::<str>::from("");
let mut r_34: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
let mut v_35: Arc<str> = Arc::<str>::from("");
let mut r_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = a0.f_8.clone();
t_2 = k_std_map_get_44a7418e_u(t_0, t_1, a1.clone());
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_1.clone();
t_5 = t_4.f_0.clone();
r_6 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_5)) };
}
_ => {
__nm_trap();
}
}
}
x_7 = r_6;
x_8 = k_strata_kernel_aggregates_section_aggrega_402e7555_u(a0, a1, a2.clone());
{ let __nm_s = x_8.clone();
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_10 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_9 = __f0.clone();
r_10 = v_9.f_3.clone();
}
_ => {
__nm_trap();
}
}
}
x_11 = r_10;
{ let __nm_s = x_8;
match &*__nm_s.v {
__nm_Tstd_Option_414b82b7::C0 => {
r_13 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
__nm_Tstd_Option_414b82b7::C1(__f0) => {
v_12 = __f0.clone();
r_13 = v_12.f_4.clone();
}
_ => {
__nm_trap();
}
}
}
x_14 = r_13;
t_15 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_18 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_19 = k_std_map_empty_0cbb3f3c();
{ let __nm_s = x_7;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_20 = __f0.clone();
r_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_20)) };
}
_ => {
__nm_trap();
}
}
}
t_22 = k_std_map_insert_a965dc39_u(t_18, t_19, Arc::<str>::from("object"), r_21);
t_23 = a2.f_0.clone();
t_24 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_23)) };
t_25 = k_std_map_insert_a965dc39_u(t_17, t_22, Arc::<str>::from("aggregate"), t_24);
{ let __nm_s = x_11;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_26 = __f0.clone();
t_27 = v_26.f_0.clone();
r_28 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_27)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_28;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_29 = __f0.clone();
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_29)) };
}
_ => {
__nm_trap();
}
}
}
t_31 = k_std_map_insert_a965dc39_u(t_16, t_25, Arc::<str>::from("key"), r_30);
{ let __nm_s = x_14;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_32 = __f0.clone();
t_33 = v_32.f_0.clone();
r_34 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_33)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_34;
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
v_35 = __f0.clone();
r_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_35)) };
}
_ => {
__nm_trap();
}
}
}
t_37 = k_std_map_insert_a965dc39_u(t_15, t_31, Arc::<str>::from("second"), r_36);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_37)) };
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ObjectTypeId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut x_0: Tstd_Option_15e9a4e0 = Tstd_Option_15e9a4e0::__nm_zero();
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>);
let mut t_2: Tstd_Map_8000f1a8 = Tstd_Map_8000f1a8::__nm_zero();
let mut x_3: Tstd_Option_c840c1c2 = Tstd_Option_c840c1c2::__nm_zero();
let mut t_4: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_5: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_8: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_9: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut x_10: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_11: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_12: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_13: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_14: Tstd_Option_0e9265c3 = Tstd_Option_0e9265c3::__nm_zero();
let mut v_15: Tstrata_types_FieldDef = Tstrata_types_FieldDef::__nm_zero();
let mut r_16: u8 = 0u8;
let mut r_17: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_18: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut r_19: Tstd_Option_e67dac91 = Tstd_Option_e67dac91::__nm_zero();
let mut v_20: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_21: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_24: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_25: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_26: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut v_27: Tstrata_types_ObjectTypeDef = Tstrata_types_ObjectTypeDef::__nm_zero();
let mut t_30: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> u8 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>);
let mut t_31: Tstd_Map_32c06dab = Tstd_Map_32c06dab::__nm_zero();
let mut t_32: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Tstrata_types_FieldDef>> = Arc::new(Vec::new());
let mut t_74: Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_FieldDef| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>);
let mut t_75: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_76: u64 = 0u64;
let mut t_77: u64 = 0u64;
let mut r_79: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_80: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
x_0 = k_strata_kernel_ui_presentation_of_79e1ccba_u(a0.clone(), a1.clone());
t_1 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_2 = a0.f_1.clone();
x_3 = k_std_map_get_72d7be2b_u(t_1, t_2, a1.clone());
t_4 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_5 = k_std_map_empty_0cbb3f3c();
t_6 = a1.f_0.clone();
t_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_6)) };
x_8 = k_std_map_insert_a965dc39_u(t_4, t_5, Arc::<str>::from("object"), t_7);
{ let __nm_s = x_3.clone();
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_19 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_9 = __f0.clone();
x_10 = k_strata_substrate_project_title_field_ec951105_u(v_9.clone(), x_0.clone());
{ let __nm_s = x_10;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_18 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_13 = v_9.f_2.clone();
t_14 = k_std_map_get_57f6cd71_u(t_12, t_13, v_11.clone());
{ let __nm_s = t_14;
match &*__nm_s.v {
__nm_Tstd_Option_0e9265c3::C0 => {
r_16 = 1u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
v_15 = __f0.clone();
r_16 = k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(a2.clone(), v_15);
}
_ => {
__nm_trap();
}
}
}
if (r_16) != 0 {
r_17 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C1(v_11)) };
} else {
r_17 = Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) };
}
r_18 = r_17;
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
{ let __nm_s = r_19;
match &*__nm_s.v {
__nm_Tstd_Option_e67dac91::C0 => {
r_24 = x_8;
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
v_20 = __f0.clone();
t_21 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_22 = v_20.f_0.clone();
t_23 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_22)) };
r_24 = k_std_map_insert_a965dc39_u(t_21, x_8, Arc::<str>::from("title"), t_23);
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
t_26 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
{ let __nm_s = x_3;
match &*__nm_s.v {
__nm_Tstd_Option_c840c1c2::C0 => {
r_79 = Arc::new(Vec::<Tstrata_types_Json>::new());
}
__nm_Tstd_Option_c840c1c2::C1(__f0) => {
v_27 = __f0.clone();
t_30 = { let __c0 = a2.clone(); (Arc::new(move |_a0: Tstrata_types_FieldDef| -> u8 { k_strata_substrate_ui_object_shape_e5001e25_u_l_28(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>) };
t_31 = v_27.f_2.clone();
t_32 = k_std_map_values_e3472a93(t_31);
t_33 = k_std_array_filter_429c75dc_u(t_30, t_32);
t_74 = { let __c0 = a2; let __c1 = x_0; (Arc::new(move |_a0: Tstrata_types_FieldDef| -> Tstrata_types_Json { k_strata_substrate_ui_object_shape_e5001e25_u_l_34(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>) };
t_75 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_76 = 0u64;
t_77 = (t_33.len() as u64);
'l_L_78: loop {
__nm_tick("strata.substrate.ui.object_shape");
if ((((t_76) >= (t_77)) as u8)) != 0 {
break 'l_L_78;
} else {
}
{ let __v = (&*(t_74.clone()))(t_33[__nm_ix(t_76)].clone()); __nm_push("strata.substrate.ui.object_shape", &mut t_75, __v); }
t_76 = (t_76).wrapping_add(1u64);
}
r_79 = t_75;
}
_ => {
__nm_trap();
}
}
}
t_80 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(r_79)) };
return k_std_map_insert_a965dc39_u(t_26, x_25, Arc::<str>::from("fields"), t_80);
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_l_28(mut cp_29: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_FieldDef) -> u8 {
return k_strata_substrate_ui_Narrow_may_read_fiel_3b6dc28a_u(cp_29, a0);
}

pub fn k_strata_substrate_ui_object_shape_e5001e25_u_l_34(mut cp_43: Tstrata_substrate_ui_Narrow, mut cp_51: Tstd_Option_15e9a4e0, mut a0: Tstrata_types_FieldDef) -> Tstrata_types_Json {
let mut t_35: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut t_38: Arc<str> = Arc::<str>::from("");
let mut t_39: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_40: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_41: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_42: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_46: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_47: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_48: u8 = 0u8;
let mut t_49: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_50: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut v_52: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut t_53: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>);
let mut t_54: Tstd_Map_b6eb4a85 = Tstd_Map_b6eb4a85::__nm_zero();
let mut t_55: Tstrata_types_FieldId = Tstrata_types_FieldId::__nm_zero();
let mut r_56: Tstd_Option_502d9016 = Tstd_Option_502d9016::__nm_zero();
let mut v_57: Tstrata_types_UiFieldDisplay = Tstrata_types_UiFieldDisplay::__nm_zero();
let mut t_58: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_59: Tstrata_types_UiDisplayType = Tstrata_types_UiDisplayType::__nm_zero();
let mut t_60: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_62: Tstd_Option_8bca4f8a = Tstd_Option_8bca4f8a::__nm_zero();
let mut v_63: Tstd_Map_f7883c28 = Tstd_Map_f7883c28::__nm_zero();
let mut t_64: Big = Big::default();
let mut t_65: Big = Big::default();
let mut t_66: u8 = 0u8;
let mut t_67: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_68: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_69: Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json> = (Arc::new(|_p0: Arc<str>| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>);
let mut t_70: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_72: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_73: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_35 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_36 = k_std_map_empty_0cbb3f3c();
t_37 = a0.f_0.clone();
t_38 = t_37.f_0.clone();
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_38)) };
x_40 = k_std_map_insert_a965dc39_u(t_35, t_36, Arc::<str>::from("id"), t_39);
t_41 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_42 = a0.f_2.clone();
t_44 = k_strata_substrate_ui_type_name_b2d3f04f_u(t_42, cp_43);
t_45 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_44)) };
x_46 = k_std_map_insert_a965dc39_u(t_41, x_40, Arc::<str>::from("type"), t_45);
t_47 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_48 = a0.f_3.clone();
t_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_48)) };
x_50 = k_std_map_insert_a965dc39_u(t_47, x_46, Arc::<str>::from("required"), t_49);
{ let __nm_s = cp_51;
match &*__nm_s.v {
__nm_Tstd_Option_15e9a4e0::C0 => {
r_56 = Tstd_Option_502d9016 { v: Arc::new(__nm_Tstd_Option_502d9016::C0) };
}
__nm_Tstd_Option_15e9a4e0::C1(__f0) => {
v_52 = __f0.clone();
t_53 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_54 = v_52.f_2.clone();
t_55 = a0.f_0.clone();
r_56 = k_std_map_get_f9cf6093_u(t_53, t_54, t_55);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_56;
match &*__nm_s.v {
__nm_Tstd_Option_502d9016::C0 => {
r_73 = x_50;
}
__nm_Tstd_Option_502d9016::C1(__f0) => {
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_59 = v_57.f_0.clone();
t_60 = k_strata_kernel_json_types_UiDisplayType_d7ad53bd(t_59);
x_61 = k_std_map_insert_a965dc39_u(t_58, x_50, Arc::<str>::from("displayType"), t_60);
t_62 = v_57.f_1.clone();
{ let __nm_s = t_62;
match &*__nm_s.v {
__nm_Tstd_Option_8bca4f8a::C0 => {
r_72 = x_61;
}
__nm_Tstd_Option_8bca4f8a::C1(__f0) => {
v_63 = __f0.clone();
t_64 = Big::S(0i64);
t_65 = k_std_map_size_a78ed819(v_63.clone());
t_66 = __nm_blt(t_64, t_65);
if (t_66) != 0 {
t_67 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_68 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_69 = { (Arc::new(move |_a0: Arc<str>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<str>) -> Tstrata_types_Json>) };
t_70 = k_strata_kernel_json_map_d0e81648_u(t_68, t_69, v_63);
r_71 = k_std_map_insert_a965dc39_u(t_67, x_61, Arc::<str>::from("props"), t_70);
} else {
r_71 = x_61;
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_72;
}
_ => {
__nm_trap();
}
}
}
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_73)) };
}

pub fn k_strata_substrate_ui_on_screen_885324c0_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_substrate_ui_Narrow, mut a3: Arc<dyn Fn(Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>>) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_3: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_4: u64 = 0u64;
let mut t_5: u64 = 0u64;
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> = (Arc::new(|_p0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { __nm_trap() }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>);
let mut t_8: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>);
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70> = (Arc::new(|_p0: Tstrata_types_UiElement| -> Tstd_Option_48120f70 { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>);
let mut t_11: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut t_12: Tstd_Option_48120f70 = Tstd_Option_48120f70::__nm_zero();
let mut v_13: Tstd_Tuple2_10f8778a = Tstd_Tuple2_10f8778a::__nm_zero();
let mut t_14: Arc<str> = Arc::<str>::from("");
let mut t_15: u8 = 0u8;
let mut t_16: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_17: Arc<str> = Arc::<str>::from("");
let mut t_18: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_19: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_20: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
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
t_9 = t_3.f_0.clone();
t_10 = (&*(t_8))(t_9);
t_11 = t_3.f_1.clone();
t_12 = (&*(t_10))(t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_48120f70::C0 => {
r_20 = t_2;
}
__nm_Tstd_Option_48120f70::C1(__f0) => {
v_13 = __f0.clone();
t_14 = v_13.f_0.clone();
t_15 = __nm_seq(&*(t_14), &*(a1.clone()));
if (t_15) != 0 {
t_16 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_17 = t_3.f_0.clone();
t_18 = v_13.f_1.clone();
r_19 = k_std_map_insert_a965dc39_u(t_16, t_2, t_17, t_18);
} else {
r_19 = t_2;
}
r_20 = r_19;
}
_ => {
__nm_trap();
}
}
}
t_2 = r_20;
t_4 = (t_4).wrapping_add(1u64);
}
return t_2;
}

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<str>, mut a2: Tstrata_substrate_ui_Narrow) -> Tstrata_types_Json {
let mut t_0: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_2: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_3: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_4: Tstd_Option_3723395b = Tstd_Option_3723395b::__nm_zero();
let mut v_5: Tstd_Map_4319e4a8 = Tstd_Map_4319e4a8::__nm_zero();
let mut t_6: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>);
let mut t_7: Tstrata_types_TenantOperationId = Tstrata_types_TenantOperationId::__nm_zero();
let mut t_8: Tstd_Option_113152d7 = Tstd_Option_113152d7::__nm_zero();
let mut v_9: Tstrata_types_TenantOperationDef = Tstrata_types_TenantOperationDef::__nm_zero();
let mut t_10: Arc<Vec<Tstrata_types_TenantOperationInput>> = Arc::new(Vec::new());
let mut t_27: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json> = (Arc::new(|_p0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>);
let mut t_28: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_29: u64 = 0u64;
let mut t_30: u64 = 0u64;
let mut x_32: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_37: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_38: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut x_39: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_40: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_41: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
t_0 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_1 = k_std_map_empty_0cbb3f3c();
t_2 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1.clone())) };
x_3 = k_std_map_insert_a965dc39_u(t_0, t_1, Arc::<str>::from("operation"), t_2);
t_4 = a0.f_12.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstd_Option_3723395b::C0 => {
r_41 = k_strata_substrate_ui_fingerprinted_53114fbd(x_3);
}
__nm_Tstd_Option_3723395b::C1(__f0) => {
v_5 = __f0.clone();
t_6 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_7 = Tstrata_types_TenantOperationId { f_0: a1.clone() };
t_8 = k_std_map_get_086d788b_u(t_6, v_5, t_7);
{ let __nm_s = t_8;
match &*__nm_s.v {
__nm_Tstd_Option_113152d7::C0 => {
r_40 = k_strata_substrate_ui_fingerprinted_53114fbd(x_3);
}
__nm_Tstd_Option_113152d7::C1(__f0) => {
v_9 = __f0.clone();
t_10 = v_9.f_2.clone();
t_27 = { let __c0 = a2; (Arc::new(move |_a0: Tstrata_types_TenantOperationInput| -> Tstrata_types_Json { k_strata_substrate_ui_operation_shape_29c57a22_u_l_11(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>) };
t_28 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_29 = 0u64;
t_30 = (t_10.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.ui.operation_shape");
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
{ let __v = (&*(t_27.clone()))(t_10[__nm_ix(t_29)].clone()); __nm_push("strata.substrate.ui.operation_shape", &mut t_28, __v); }
t_29 = (t_29).wrapping_add(1u64);
}
x_32 = t_28;
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_35 = k_std_map_empty_0cbb3f3c();
t_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(a1)) };
t_37 = k_std_map_insert_a965dc39_u(t_34, t_35, Arc::<str>::from("operation"), t_36);
t_38 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(x_32)) };
x_39 = k_std_map_insert_a965dc39_u(t_33, t_37, Arc::<str>::from("inputs"), t_38);
r_40 = k_strata_substrate_ui_fingerprinted_53114fbd(x_39);
}
_ => {
__nm_trap();
}
}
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

pub fn k_strata_substrate_ui_operation_shape_29c57a22_u_l_11(mut cp_20: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_TenantOperationInput) -> Tstrata_types_Json {
let mut t_12: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_13: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_14: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_15: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_16: Arc<str> = Arc::<str>::from("");
let mut t_17: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_18: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_19: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_23: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_24: u8 = 0u8;
let mut t_25: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_26: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_12 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_14 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_15 = k_std_map_empty_0cbb3f3c();
t_16 = a0.f_0.clone();
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_16)) };
t_18 = k_std_map_insert_a965dc39_u(t_14, t_15, Arc::<str>::from("name"), t_17);
t_19 = a0.f_1.clone();
t_21 = k_strata_substrate_ui_type_name_b2d3f04f_u(t_19, cp_20);
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_21)) };
t_23 = k_std_map_insert_a965dc39_u(t_13, t_18, Arc::<str>::from("type"), t_22);
t_24 = a0.f_2.clone();
t_25 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_24)) };
t_26 = k_std_map_insert_a965dc39_u(t_12, t_23, Arc::<str>::from("required"), t_25);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_26)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Option_e3f30334> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ViewId| -> Tstd_Option_e3f30334 { k_strata_substrate_ui_screen_view_access_087086f8_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Option_e3f30334>) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_l_0(mut cp_1: Tstrata_substrate_ui_Viewer, mut a0: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
let mut t_2: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_3: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_4: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_5: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_6: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_7: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_8: u64 = 0u64;
let mut t_9: u64 = 0u64;
let mut t_11: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_12: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_13: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<str> = Arc::<str>::from("");
let mut r_16: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_17: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_18: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_19: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_20: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_21: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_22: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_23: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_24: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_25: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut x_26: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_27: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_28: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_29: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_30: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_31: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_32: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut r_33: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut x_34: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_35: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_36: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_37: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_38: u64 = 0u64;
let mut t_39: u64 = 0u64;
let mut t_41: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_42: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_43: u8 = 0u8;
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut r_45: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_46: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_47: Big = Big::default();
let mut t_48: Big = Big::default();
let mut t_49: u8 = 0u8;
let mut t_53: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_54: u8 = 0u8;
let mut t_55: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_56: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_57: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_58: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_59: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
let mut r_60: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
t_2 = cp_1.f_0.clone();
t_3 = t_2.f_5.clone();
t_4 = k_strata_kernel_ui_elements_69a404f6(t_3);
t_5 = Arc::new(Vec::<Arc<str>>::new());
t_6 = t_5;
t_8 = 0u64;
t_9 = (t_4.len() as u64);
'l_L_10: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = t_7.f_1.clone();
{ let __nm_s = t_11;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_12 = __f0.clone();
t_13 = v_12.f_1.clone();
t_14 = k_strata_types_ViewId_eq_65b841fe_u(t_13, a0.clone());
if (t_14) != 0 {
t_15 = t_7.f_0.clone();
r_16 = { let mut __t = t_6; let __v = t_15; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_16 = t_6;
}
r_22 = r_16;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_17 = __f0.clone();
r_22 = t_6;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_18 = __f0.clone();
r_22 = t_6;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_19 = __f0.clone();
r_22 = t_6;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_20 = __f0.clone();
r_22 = t_6;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_21 = __f0.clone();
r_22 = t_6;
}
_ => {
__nm_trap();
}
}
}
t_6 = r_22;
t_8 = (t_8).wrapping_add(1u64);
}
x_23 = t_6;
t_24 = t_2.f_5.clone();
x_25 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(cp_1.clone(), t_24);
x_26 = x_25.f_2.clone();
t_27 = t_2.f_5.clone();
t_28 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_29 = t_27.f_9.clone();
t_30 = k_std_map_get_da988c1c_u(t_28, t_29, a0);
{ let __nm_s = t_30;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
r_33 = Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_31 = __f0.clone();
t_32 = v_31.f_3.clone();
r_33 = k_std_map_entries_c42aab45(t_32);
}
_ => {
__nm_trap();
}
}
}
x_34 = r_33;
t_35 = Arc::new(Vec::<Arc<str>>::new());
t_36 = t_35;
t_38 = 0u64;
t_39 = (x_34.len() as u64);
'l_L_40: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
if ((((t_38) >= (t_39)) as u8)) != 0 {
break 'l_L_40;
} else {
}
t_37 = x_34[__nm_ix(t_38)].clone();
t_41 = t_37.f_1.clone();
t_42 = t_41.f_0.clone();
t_43 = k_strata_substrate_ui_Viewer_may_query_73c92737_u(cp_1.clone(), t_42);
if (t_43) != 0 {
t_44 = t_37.f_0.clone();
r_45 = { let mut __t = t_36; let __v = t_44; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_45 = t_36;
}
t_36 = r_45;
t_38 = (t_38).wrapping_add(1u64);
}
x_46 = t_36;
t_47 = __nm_bofu((((x_23.len() as u64)) as u128));
t_48 = Big::S(0i64);
t_49 = __nm_beq(t_47, t_48);
if (t_49) != 0 {
r_60 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C0) };
} else {
t_53 = { let __c0 = x_26; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_ui_screen_view_access_087086f8_l_50(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_54 = k_std_array_any_2cbde623_u(t_53, x_23);
if (t_54) != 0 {
t_55 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_56 = k_std_set_of_array_7ceb5b19_u(t_55, x_46);
t_57 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_56)) };
r_59 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_57)) };
} else {
t_58 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
r_59 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_58)) };
}
r_60 = r_59;
}
return r_60;
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_l_50(mut cp_52: Tstd_Set_284063f7, mut a0: Arc<str>) -> u8 {
let mut t_51: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
t_51 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_51, cp_52, a0);
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ViewId) -> Tstd_Option_e3f30334 {
let mut t_0: Tstrata_types_TenantState = Tstrata_types_TenantState::__nm_zero();
let mut t_1: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_2: Arc<Vec<Tstd_Tuple2_8c469107>> = Arc::new(Vec::new());
let mut t_3: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_4: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_5: Tstd_Tuple2_8c469107 = Tstd_Tuple2_8c469107::__nm_zero();
let mut t_6: u64 = 0u64;
let mut t_7: u64 = 0u64;
let mut t_9: Tstrata_types_UiElement = Tstrata_types_UiElement::__nm_zero();
let mut v_10: Tstrata_types_UiScreen = Tstrata_types_UiScreen::__nm_zero();
let mut t_11: Tstrata_types_ViewId = Tstrata_types_ViewId::__nm_zero();
let mut t_12: u8 = 0u8;
let mut t_13: Arc<str> = Arc::<str>::from("");
let mut r_14: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_15: Tstrata_types_UiForm = Tstrata_types_UiForm::__nm_zero();
let mut v_16: Tstrata_types_UiAction = Tstrata_types_UiAction::__nm_zero();
let mut v_17: Tstrata_types_UiLiveBinding = Tstrata_types_UiLiveBinding::__nm_zero();
let mut v_18: Tstrata_types_UiErrorMessage = Tstrata_types_UiErrorMessage::__nm_zero();
let mut v_19: Tstrata_types_UiPresentation = Tstrata_types_UiPresentation::__nm_zero();
let mut r_20: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_21: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_22: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut x_23: Tstrata_substrate_ui_Kept = Tstrata_substrate_ui_Kept::__nm_zero();
let mut x_24: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_25: Tstrata_types_TenantSchema = Tstrata_types_TenantSchema::__nm_zero();
let mut t_26: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_27: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_28: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_29: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_30: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut r_31: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut x_32: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_33: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_34: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_35: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_36: u64 = 0u64;
let mut t_37: u64 = 0u64;
let mut t_39: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_40: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_41: u8 = 0u8;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut r_43: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut x_44: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: u8 = 0u8;
let mut t_51: Arc<dyn Fn(Arc<str>) -> u8> = (Arc::new(|_p0: Arc<str>| -> u8 { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> u8>);
let mut t_52: u8 = 0u8;
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Tstd_Set_284063f7 = Tstd_Set_284063f7::__nm_zero();
let mut t_55: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut t_56: Tstd_Option_c8e7db2b = Tstd_Option_c8e7db2b::__nm_zero();
let mut r_57: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
let mut r_58: Tstd_Option_e3f30334 = Tstd_Option_e3f30334::__nm_zero();
t_0 = a0.f_0.clone();
t_1 = t_0.f_5.clone();
t_2 = k_strata_kernel_ui_elements_69a404f6(t_1);
t_3 = Arc::new(Vec::<Arc<str>>::new());
t_4 = t_3;
t_6 = 0u64;
t_7 = (t_2.len() as u64);
'l_L_8: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
if ((((t_6) >= (t_7)) as u8)) != 0 {
break 'l_L_8;
} else {
}
t_5 = t_2[__nm_ix(t_6)].clone();
t_9 = t_5.f_1.clone();
{ let __nm_s = t_9;
match &*__nm_s.v {
__nm_Tstrata_types_UiElement::C0(__f0) => {
v_10 = __f0.clone();
t_11 = v_10.f_1.clone();
t_12 = k_strata_types_ViewId_eq_65b841fe_u(t_11, a1.clone());
if (t_12) != 0 {
t_13 = t_5.f_0.clone();
r_14 = { let mut __t = t_4; let __v = t_13; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_14 = t_4;
}
r_20 = r_14;
}
__nm_Tstrata_types_UiElement::C1(__f0) => {
v_15 = __f0.clone();
r_20 = t_4;
}
__nm_Tstrata_types_UiElement::C2(__f0) => {
v_16 = __f0.clone();
r_20 = t_4;
}
__nm_Tstrata_types_UiElement::C3(__f0) => {
v_17 = __f0.clone();
r_20 = t_4;
}
__nm_Tstrata_types_UiElement::C4(__f0) => {
v_18 = __f0.clone();
r_20 = t_4;
}
__nm_Tstrata_types_UiElement::C5(__f0) => {
v_19 = __f0.clone();
r_20 = t_4;
}
_ => {
__nm_trap();
}
}
}
t_4 = r_20;
t_6 = (t_6).wrapping_add(1u64);
}
x_21 = t_4;
t_22 = t_0.f_5.clone();
x_23 = k_strata_substrate_ui_Viewer_kept_30c56ee2_u(a0.clone(), t_22);
x_24 = x_23.f_2.clone();
t_25 = t_0.f_5.clone();
t_26 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_27 = t_25.f_9.clone();
t_28 = k_std_map_get_da988c1c_u(t_26, t_27, a1);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
r_31 = Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_29 = __f0.clone();
t_30 = v_29.f_3.clone();
r_31 = k_std_map_entries_c42aab45(t_30);
}
_ => {
__nm_trap();
}
}
}
x_32 = r_31;
t_33 = Arc::new(Vec::<Arc<str>>::new());
t_34 = t_33;
t_36 = 0u64;
t_37 = (x_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.ui.screen_view_access");
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = x_32[__nm_ix(t_36)].clone();
t_39 = t_35.f_1.clone();
t_40 = t_39.f_0.clone();
t_41 = k_strata_substrate_ui_Viewer_may_query_73c92737_u(a0.clone(), t_40);
if (t_41) != 0 {
t_42 = t_35.f_0.clone();
r_43 = { let mut __t = t_34; let __v = t_42; __nm_push("strata.substrate.ui.screen_view_access", &mut __t, __v); __t };
} else {
r_43 = t_34;
}
t_34 = r_43;
t_36 = (t_36).wrapping_add(1u64);
}
x_44 = t_34;
t_45 = __nm_bofu((((x_21.len() as u64)) as u128));
t_46 = Big::S(0i64);
t_47 = __nm_beq(t_45, t_46);
if (t_47) != 0 {
r_58 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C0) };
} else {
t_51 = { let __c0 = x_24; (Arc::new(move |_a0: Arc<str>| -> u8 { k_strata_substrate_ui_screen_view_access_087086f8_u_l_48(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<str>) -> u8>) };
t_52 = k_std_array_any_2cbde623_u(t_51, x_21);
if (t_52) != 0 {
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = k_std_set_of_array_7ceb5b19_u(t_53, x_44);
t_55 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C1(t_54)) };
r_57 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_55)) };
} else {
t_56 = Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) };
r_57 = Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_56)) };
}
r_58 = r_57;
}
return r_58;
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_u_l_48(mut cp_50: Tstd_Set_284063f7, mut a0: Arc<str>) -> u8 {
let mut t_49: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
t_49 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
return k_std_set_has_d3ea80de_u(t_49, cp_50, a0);
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ViewId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>);
let mut t_1: Tstd_Map_2cf67cf9 = Tstd_Map_2cf67cf9::__nm_zero();
let mut t_2: Tstd_Option_7596ef2f = Tstd_Option_7596ef2f::__nm_zero();
let mut v_3: Tstrata_types_ViewDef = Tstrata_types_ViewDef::__nm_zero();
let mut t_4: Tstd_Map_fbadeb07 = Tstd_Map_fbadeb07::__nm_zero();
let mut t_5: Arc<Vec<Tstd_Tuple2_12d38a66>> = Arc::new(Vec::new());
let mut t_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_7: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_8: Tstd_Tuple2_12d38a66 = Tstd_Tuple2_12d38a66::__nm_zero();
let mut t_9: u64 = 0u64;
let mut t_10: u64 = 0u64;
let mut t_12: Tstrata_types_ViewSection = Tstrata_types_ViewSection::__nm_zero();
let mut t_13: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_14: u8 = 0u8;
let mut t_15: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>> = (Arc::new(|_p0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>);
let mut t_16: Tstd_Map_83000ed9 = Tstd_Map_83000ed9::__nm_zero();
let mut t_17: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_18: Tstd_Option_deb6976a = Tstd_Option_deb6976a::__nm_zero();
let mut v_19: Tstrata_types_QueryDef = Tstrata_types_QueryDef::__nm_zero();
let mut t_20: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut x_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Tstd_Option_b8b0810d = Tstd_Option_b8b0810d::__nm_zero();
let mut v_23: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_24: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_25: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_26: Arc<str> = Arc::<str>::from("");
let mut t_27: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_28: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_29: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_30: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_31: Tstd_Option_1397fb54 = Tstd_Option_1397fb54::__nm_zero();
let mut v_32: Tstrata_types_TreeDef = Tstrata_types_TreeDef::__nm_zero();
let mut t_33: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_34: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_35: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_36: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_37: Tstd_Option_cc8dbedf = Tstd_Option_cc8dbedf::__nm_zero();
let mut v_38: Tstd_Map_cca7c101 = Tstd_Map_cca7c101::__nm_zero();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u8 = 0u8;
let mut t_42: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_43: Arc<Vec<Tstd_Tuple2_5e3756a3>> = Arc::new(Vec::new());
let mut t_44: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_45: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_46: Tstd_Tuple2_5e3756a3 = Tstd_Tuple2_5e3756a3::__nm_zero();
let mut t_47: u64 = 0u64;
let mut t_48: u64 = 0u64;
let mut t_50: Tstrata_types_RowMark = Tstrata_types_RowMark::__nm_zero();
let mut t_51: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_52: u8 = 0u8;
let mut t_53: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_54: Arc<str> = Arc::<str>::from("");
let mut t_55: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_56: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_57: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_58: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_59: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_60: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_61: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_62: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_63: Tstd_Option_6e9b9f74 = Tstd_Option_6e9b9f74::__nm_zero();
let mut v_64: Tstd_Map_55f0dfeb = Tstd_Map_55f0dfeb::__nm_zero();
let mut t_65: Big = Big::default();
let mut t_66: Big = Big::default();
let mut t_67: u8 = 0u8;
let mut t_68: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_69: Arc<Vec<Tstd_Tuple2_00fe6f7c>> = Arc::new(Vec::new());
let mut t_70: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_71: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_72: Tstd_Tuple2_00fe6f7c = Tstd_Tuple2_00fe6f7c::__nm_zero();
let mut t_73: u64 = 0u64;
let mut t_74: u64 = 0u64;
let mut t_76: Tstrata_types_RowJoin = Tstrata_types_RowJoin::__nm_zero();
let mut t_77: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_78: u8 = 0u8;
let mut t_79: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_80: Arc<str> = Arc::<str>::from("");
let mut t_81: Tstrata_types_QueryId = Tstrata_types_QueryId::__nm_zero();
let mut t_82: Tstrata_types_AggregateId = Tstrata_types_AggregateId::__nm_zero();
let mut t_83: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_84: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_85: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_86: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_87: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_88: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut x_89: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_90: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_91: Arc<str> = Arc::<str>::from("");
let mut t_92: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_93: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_94: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_95: u8 = 0u8;
let mut t_96: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_97: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_98: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_99: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_100: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_101: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_102: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
t_0 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_1 = a0.f_9.clone();
t_2 = k_std_map_get_da988c1c_u(t_0, t_1, a1);
{ let __nm_s = t_2;
match &*__nm_s.v {
__nm_Tstd_Option_7596ef2f::C0 => {
r_102 = k_std_map_empty_0cbb3f3c();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
v_3 = __f0.clone();
t_4 = v_3.f_3.clone();
t_5 = k_std_map_entries_c42aab45(t_4);
t_6 = k_std_map_empty_0cbb3f3c();
t_7 = t_6;
t_9 = 0u64;
t_10 = (t_5.len() as u64);
'l_L_11: loop {
__nm_tick("strata.substrate.ui.section_shapes");
if ((((t_9) >= (t_10)) as u8)) != 0 {
break 'l_L_11;
} else {
}
t_8 = t_5[__nm_ix(t_9)].clone();
t_12 = t_8.f_1.clone();
t_13 = t_12.f_0.clone();
t_14 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_13);
if (t_14) != 0 {
t_15 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_16 = a0.f_8.clone();
t_17 = t_12.f_0.clone();
t_18 = k_std_map_get_44a7418e_u(t_15, t_16, t_17);
{ let __nm_s = t_18;
match &*__nm_s.v {
__nm_Tstd_Option_deb6976a::C0 => {
r_100 = t_7;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
v_19 = __f0.clone();
t_20 = v_19.f_1.clone();
x_21 = k_strata_substrate_ui_object_shape_e5001e25_u(a0.clone(), t_20, a2.clone());
t_22 = t_12.f_5.clone();
{ let __nm_s = t_22;
match &*__nm_s.v {
__nm_Tstd_Option_b8b0810d::C0 => {
r_29 = x_21;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
v_23 = __f0.clone();
t_24 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_25 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_26 = v_23.f_0.clone();
t_27 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(t_26)) };
t_28 = k_std_map_insert_a965dc39_u(t_25, x_21, Arc::<str>::from("aggregate"), t_27);
r_29 = k_std_map_remove_4051ab66_u(t_24, t_28, Arc::<str>::from("fields"));
}
_ => {
__nm_trap();
}
}
}
x_30 = r_29;
t_31 = v_19.f_8.clone();
{ let __nm_s = t_31;
match &*__nm_s.v {
__nm_Tstd_Option_1397fb54::C0 => {
r_35 = x_30;
}
__nm_Tstd_Option_1397fb54::C1(__f0) => {
v_32 = __f0.clone();
t_33 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_34 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::<str>::from("int"))) };
r_35 = k_std_map_insert_a965dc39_u(t_33, x_30, Arc::<str>::from("depth"), t_34);
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
t_37 = t_12.f_6.clone();
{ let __nm_s = t_37;
match &*__nm_s.v {
__nm_Tstd_Option_cc8dbedf::C0 => {
r_61 = x_36;
}
__nm_Tstd_Option_cc8dbedf::C1(__f0) => {
v_38 = __f0.clone();
t_39 = k_std_map_size_b10a8f13(v_38.clone());
t_40 = Big::S(0i64);
t_41 = __nm_beq(t_39, t_40);
if (t_41) != 0 {
r_60 = x_36;
} else {
t_42 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_43 = k_std_map_entries_9d6fd27b(v_38);
t_44 = k_std_map_empty_0cbb3f3c();
t_45 = t_44;
t_47 = 0u64;
t_48 = (t_43.len() as u64);
'l_L_49: loop {
__nm_tick("strata.substrate.ui.section_shapes");
if ((((t_47) >= (t_48)) as u8)) != 0 {
break 'l_L_49;
} else {
}
t_46 = t_43[__nm_ix(t_47)].clone();
t_50 = t_46.f_1.clone();
t_51 = t_50.f_0.clone();
t_52 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_51);
if (t_52) != 0 {
t_53 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_54 = t_46.f_0.clone();
t_55 = t_50.f_0.clone();
t_56 = t_50.f_1.clone();
t_57 = k_strata_substrate_ui_lookup_shape_562970b8_u(a0.clone(), t_55, t_56);
r_58 = k_std_map_insert_a965dc39_u(t_53, t_45, t_54, t_57);
} else {
r_58 = t_45;
}
t_45 = r_58;
t_47 = (t_47).wrapping_add(1u64);
}
t_59 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_45)) };
r_60 = k_std_map_insert_a965dc39_u(t_42, x_36, Arc::<str>::from("marks"), t_59);
}
r_61 = r_60;
}
_ => {
__nm_trap();
}
}
}
x_62 = r_61;
t_63 = t_12.f_7.clone();
{ let __nm_s = t_63;
match &*__nm_s.v {
__nm_Tstd_Option_6e9b9f74::C0 => {
r_87 = x_62;
}
__nm_Tstd_Option_6e9b9f74::C1(__f0) => {
v_64 = __f0.clone();
t_65 = k_std_map_size_5c380548(v_64.clone());
t_66 = Big::S(0i64);
t_67 = __nm_beq(t_65, t_66);
if (t_67) != 0 {
r_86 = x_62;
} else {
t_68 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_69 = k_std_map_entries_45c2102e(v_64);
t_70 = k_std_map_empty_0cbb3f3c();
t_71 = t_70;
t_73 = 0u64;
t_74 = (t_69.len() as u64);
'l_L_75: loop {
__nm_tick("strata.substrate.ui.section_shapes");
if ((((t_73) >= (t_74)) as u8)) != 0 {
break 'l_L_75;
} else {
}
t_72 = t_69[__nm_ix(t_73)].clone();
t_76 = t_72.f_1.clone();
t_77 = t_76.f_0.clone();
t_78 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_77);
if (t_78) != 0 {
t_79 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_80 = t_72.f_0.clone();
t_81 = t_76.f_0.clone();
t_82 = t_76.f_1.clone();
t_83 = k_strata_substrate_ui_lookup_shape_562970b8_u(a0.clone(), t_81, t_82);
r_84 = k_std_map_insert_a965dc39_u(t_79, t_71, t_80, t_83);
} else {
r_84 = t_71;
}
t_71 = r_84;
t_73 = (t_73).wrapping_add(1u64);
}
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_71)) };
r_86 = k_std_map_insert_a965dc39_u(t_68, x_62, Arc::<str>::from("joins"), t_85);
}
r_87 = r_86;
}
_ => {
__nm_trap();
}
}
}
x_88 = r_87;
x_89 = k_strata_substrate_ui_fingerprinted_53114fbd(x_88);
t_90 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_91 = t_8.f_0.clone();
t_92 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_93 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_94 = k_std_map_empty_0cbb3f3c();
t_95 = t_12.f_4.clone();
t_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(t_95)) };
t_97 = k_std_map_insert_a965dc39_u(t_93, t_94, Arc::<str>::from("single"), t_96);
t_98 = k_std_map_insert_a965dc39_u(t_92, t_97, Arc::<str>::from("shape"), x_89);
t_99 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_98)) };
r_100 = k_std_map_insert_a965dc39_u(t_90, t_7, t_91, t_99);
}
_ => {
__nm_trap();
}
}
}
r_101 = r_100;
} else {
r_101 = t_7;
}
t_7 = r_101;
t_9 = (t_9).wrapping_add(1u64);
}
r_102 = t_7;
}
_ => {
__nm_trap();
}
}
}
return r_102;
}

pub fn k_strata_substrate_ui_text_of_b355fb82(mut a0: Tstrata_types_Json) -> Tstd_Option_ac72a09a {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_5: Tstd_Option_ac72a09a = Tstd_Option_ac72a09a::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
r_5 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}
_ => {
__nm_trap();
}
}
}
return r_5;
}

pub fn k_strata_substrate_ui_title_text_7650227e(mut a0: Arc<str>) -> Arc<dyn Fn(Tstrata_types_Json) -> Arc<str>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<str> { k_strata_substrate_ui_title_text_7650227e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<str>>) };
}

pub fn k_strata_substrate_ui_title_text_7650227e_l_0(mut cp_1: Arc<str>, mut a0: Tstrata_types_Json) -> Arc<str> {
let mut t_2: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
t_2 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from(""), f_1: cp_1 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a0, t_2);
}

pub fn k_strata_substrate_ui_title_text_7650227e_u(mut a0: Arc<str>, mut a1: Tstrata_types_Json) -> Arc<str> {
let mut t_0: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
t_0 = Tstd_Tuple2_c93ae201 { f_0: Arc::<str>::from(""), f_1: a0 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a1, t_0);
}

pub fn k_strata_substrate_ui_title_text_loop0_1105fe05_u(mut a0: Tstrata_types_Json, mut a1: Tstd_Tuple2_c93ae201) -> Arc<str> {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut t_5: Arc<str> = Arc::<str>::from("");
let mut t_6: Arc<str> = Arc::<str>::from("");
let mut t_7: Big = Big::default();
let mut t_8: Big = Big::default();
let mut t_9: Arc<str> = Arc::<str>::from("");
let mut t_10: Big = Big::default();
let mut t_11: Big = Big::default();
let mut t_12: Big = Big::default();
let mut t_13: Big = Big::default();
let mut t_14: Big = Big::default();
let mut t_15: u64 = 0u64;
let mut x_16: Arc<str> = Arc::<str>::from("");
let mut x_17: Big = Big::default();
let mut t_18: Big = Big::default();
let mut t_19: u8 = 0u8;
let mut t_20: Arc<str> = Arc::<str>::from("");
let mut t_21: Arc<str> = Arc::<str>::from("");
let mut t_22: Arc<str> = Arc::<str>::from("");
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u64 = 0u64;
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut x_28: Arc<str> = Arc::<str>::from("");
let mut t_29: Arc<str> = Arc::<str>::from("");
let mut t_30: Big = Big::default();
let mut t_31: Big = Big::default();
let mut t_32: Big = Big::default();
let mut t_33: u64 = 0u64;
let mut x_34: Arc<str> = Arc::<str>::from("");
let mut t_35: Tstd_Tuple2_f5a56ca7 = Tstd_Tuple2_f5a56ca7::__nm_zero();
let mut t_36: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_37: u8 = 0u8;
let mut v_38: Arc<str> = Arc::<str>::from("");
let mut v_39: Arc<str> = Arc::<str>::from("");
let mut v_40: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_41: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_42: Arc<str> = Arc::<str>::from("");
let mut x_43: Arc<str> = Arc::<str>::from("");
let mut t_44: Arc<str> = Arc::<str>::from("");
let mut t_45: Big = Big::default();
let mut t_46: Big = Big::default();
let mut t_47: Big = Big::default();
let mut t_48: Arc<str> = Arc::<str>::from("");
let mut t_49: Big = Big::default();
let mut t_50: Big = Big::default();
let mut t_51: Big = Big::default();
let mut t_52: Big = Big::default();
let mut t_53: Big = Big::default();
let mut t_54: Big = Big::default();
let mut t_55: u64 = 0u64;
let mut x_56: Arc<str> = Arc::<str>::from("");
let mut t_57: Arc<str> = Arc::<str>::from("");
let mut t_58: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
let mut r_59: Arc<str> = Arc::<str>::from("");
let mut r_60: Arc<str> = Arc::<str>::from("");
let mut tcp_a0: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut tcp_a1: Tstd_Tuple2_c93ae201 = Tstd_Tuple2_c93ae201::__nm_zero();
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0");
t_0 = a1.f_1.clone();
x_1 = k_std_str_find_f01bda8b_u(t_0, Arc::<str>::from("${"));
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
t_4 = a1.f_0.clone();
t_5 = a1.f_1.clone();
r_60 = __nm_cat(&*(t_4), &*(t_5));
} else {
t_6 = a1.f_1.clone();
t_7 = Big::S(2i64);
t_8 = __nm_badd(x_1.clone(), t_7);
t_9 = a1.f_1.clone();
t_10 = __nm_bofu(((__nm_sblen(&*(t_9))) as u128));
t_11 = Big::S(2i64);
t_12 = __nm_badd(x_1.clone(), t_11);
t_13 = __nm_bsub(t_10, t_12);
t_14 = __nm_bofu(((__nm_sblen(&*(t_6.clone()))) as u128));
if (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_13.clone(), Big::S(0i64))) | (((__nm_blt(t_14.clone(), t_8.clone())) | (__nm_blt(__nm_bsub(t_14.clone(), t_8.clone()), t_13.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_15 = (((__nm_btos(t_8.clone())) as u64)).wrapping_add(((__nm_btos(t_13.clone())) as u64));
if ((((((__nm_sbound(&*(t_6.clone()), ((__nm_btos(t_8.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_6.clone()), t_15)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_16 = __nm_sslice(&*(t_6), ((__nm_btos(t_8)) as u64), ((__nm_btos(t_13)) as u64));
x_17 = k_std_str_find_f01bda8b_u(x_16, Arc::<str>::from("}"));
t_18 = Big::S(0i64);
t_19 = __nm_blt(x_17.clone(), t_18);
if (t_19) != 0 {
t_20 = a1.f_0.clone();
t_21 = a1.f_1.clone();
r_59 = __nm_cat(&*(t_20), &*(t_21));
} else {
t_22 = a1.f_0.clone();
t_23 = a1.f_1.clone();
t_24 = Big::S(0i64);
t_25 = __nm_bofu(((__nm_sblen(&*(t_23.clone()))) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), t_24.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_26 = (((__nm_btos(t_24.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*(t_23.clone()), ((__nm_btos(t_24.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_23.clone()), t_26)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_27 = __nm_sslice(&*(t_23), ((__nm_btos(t_24)) as u64), ((__nm_btos(x_1.clone())) as u64));
x_28 = __nm_cat(&*(t_22), &*(t_27));
t_29 = a1.f_1.clone();
t_30 = Big::S(2i64);
t_31 = __nm_badd(x_1.clone(), t_30);
t_32 = __nm_bofu(((__nm_sblen(&*(t_29.clone()))) as u128));
if (((__nm_blt(t_31.clone(), Big::S(0i64))) | (((__nm_blt(x_17.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), t_31.clone())) | (__nm_blt(__nm_bsub(t_32.clone(), t_31.clone()), x_17.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_33 = (((__nm_btos(t_31.clone())) as u64)).wrapping_add(((__nm_btos(x_17.clone())) as u64));
if ((((((__nm_sbound(&*(t_29.clone()), ((__nm_btos(t_31.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_29.clone()), t_33)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_34 = __nm_sslice(&*(t_29), ((__nm_btos(t_31)) as u64), ((__nm_btos(x_17.clone())) as u64));
t_35 = Tstd_Tuple2_f5a56ca7 { f_0: a0.clone(), f_1: x_34 };
t_36 = k_strata_substrate_ui_title_text_loop0_loo_4198c237(t_35);
{ let __nm_s = t_36;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_42 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_37 = __f0.clone();
r_42 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_38 = __f0.clone();
r_42 = v_38;
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_39 = __f0.clone();
r_42 = v_39;
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_40 = __f0.clone();
r_42 = Arc::<str>::from("");
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_41 = __f0.clone();
r_42 = Arc::<str>::from("");
}
_ => {
__nm_trap();
}
}
}
x_43 = r_42;
t_44 = a1.f_1.clone();
t_45 = Big::S(3i64);
t_46 = __nm_badd(x_1.clone(), t_45);
t_47 = __nm_badd(t_46, x_17.clone());
t_48 = a1.f_1.clone();
t_49 = __nm_bofu(((__nm_sblen(&*(t_48))) as u128));
t_50 = Big::S(3i64);
t_51 = __nm_badd(x_1, t_50);
t_52 = __nm_badd(t_51, x_17);
t_53 = __nm_bsub(t_49, t_52);
t_54 = __nm_bofu(((__nm_sblen(&*(t_44.clone()))) as u128));
if (((__nm_blt(t_47.clone(), Big::S(0i64))) | (((__nm_blt(t_53.clone(), Big::S(0i64))) | (((__nm_blt(t_54.clone(), t_47.clone())) | (__nm_blt(__nm_bsub(t_54.clone(), t_47.clone()), t_53.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_55 = (((__nm_btos(t_47.clone())) as u64)).wrapping_add(((__nm_btos(t_53.clone())) as u64));
if ((((((__nm_sbound(&*(t_44.clone()), ((__nm_btos(t_47.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_44.clone()), t_55)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
x_56 = __nm_sslice(&*(t_44), ((__nm_btos(t_47)) as u64), ((__nm_btos(t_53)) as u64));
t_57 = __nm_cat(&*(x_28), &*(x_43));
t_58 = Tstd_Tuple2_c93ae201 { f_0: t_57, f_1: x_56 };
tcp_a0 = a0;
tcp_a1 = t_58;
a0 = tcp_a0;
a1 = tcp_a1;
continue 'l_tail;
}
r_60 = r_59;
}
return r_60;
}
}

pub fn k_strata_substrate_ui_title_text_loop0_loo_4198c237(mut a0: Tstd_Tuple2_f5a56ca7) -> Tstrata_types_Json {
let mut t_0: Arc<str> = Arc::<str>::from("");
let mut x_1: Big = Big::default();
let mut t_2: Big = Big::default();
let mut t_3: u8 = 0u8;
let mut t_4: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_5: u8 = 0u8;
let mut v_6: Arc<str> = Arc::<str>::from("");
let mut v_7: Arc<str> = Arc::<str>::from("");
let mut v_8: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_9: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_10: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_11: Arc<str> = Arc::<str>::from("");
let mut t_12: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_13: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_14: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_15: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_16: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut v_17: u8 = 0u8;
let mut v_18: Arc<str> = Arc::<str>::from("");
let mut v_19: Arc<str> = Arc::<str>::from("");
let mut v_20: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_21: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_22: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_23: Arc<str> = Arc::<str>::from("");
let mut t_24: Big = Big::default();
let mut t_25: Big = Big::default();
let mut t_26: u64 = 0u64;
let mut t_27: Arc<str> = Arc::<str>::from("");
let mut t_28: Tstd_Option_3ee93bd4 = Tstd_Option_3ee93bd4::__nm_zero();
let mut v_29: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_30: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut r_31: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut t_32: Arc<str> = Arc::<str>::from("");
let mut t_33: Big = Big::default();
let mut t_34: Big = Big::default();
let mut t_35: Arc<str> = Arc::<str>::from("");
let mut t_36: Big = Big::default();
let mut t_37: Big = Big::default();
let mut t_38: Big = Big::default();
let mut t_39: Big = Big::default();
let mut t_40: Big = Big::default();
let mut t_41: u64 = 0u64;
let mut t_42: Arc<str> = Arc::<str>::from("");
let mut t_43: Tstd_Tuple2_f5a56ca7 = Tstd_Tuple2_f5a56ca7::__nm_zero();
let mut r_44: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
let mut tcp_a0: Tstd_Tuple2_f5a56ca7 = Tstd_Tuple2_f5a56ca7::__nm_zero();
'l_tail: loop {
__nm_tick("strata.substrate.ui.title_text/loop0/loop0");
t_0 = a0.f_1.clone();
x_1 = k_std_str_find_f01bda8b_u(t_0, Arc::<str>::from("."));
t_2 = Big::S(0i64);
t_3 = __nm_blt(x_1.clone(), t_2);
if (t_3) != 0 {
t_4 = a0.f_0.clone();
{ let __nm_s = t_4;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_15 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_5 = __f0.clone();
r_15 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_6 = __f0.clone();
r_15 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_7 = __f0.clone();
r_15 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_8 = __f0.clone();
r_15 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_9 = __f0.clone();
t_10 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_11 = a0.f_1.clone();
t_12 = k_std_map_get_a108ffd7_u(t_10, v_9, t_11);
{ let __nm_s = t_12;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_14 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_13 = __f0.clone();
r_14 = v_13;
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
r_44 = r_15;
} else {
t_16 = a0.f_0.clone();
{ let __nm_s = t_16;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_17 = __f0.clone();
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_18 = __f0.clone();
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_19 = __f0.clone();
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_20 = __f0.clone();
r_31 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_21 = __f0.clone();
t_22 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_23 = a0.f_1.clone();
t_24 = Big::S(0i64);
t_25 = __nm_bofu(((__nm_sblen(&*(t_23.clone()))) as u128));
if (((__nm_blt(t_24.clone(), Big::S(0i64))) | (((__nm_blt(x_1.clone(), Big::S(0i64))) | (((__nm_blt(t_25.clone(), t_24.clone())) | (__nm_blt(__nm_bsub(t_25.clone(), t_24.clone()), x_1.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_26 = (((__nm_btos(t_24.clone())) as u64)).wrapping_add(((__nm_btos(x_1.clone())) as u64));
if ((((((__nm_sbound(&*(t_23.clone()), ((__nm_btos(t_24.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_23.clone()), t_26)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_27 = __nm_sslice(&*(t_23), ((__nm_btos(t_24)) as u64), ((__nm_btos(x_1.clone())) as u64));
t_28 = k_std_map_get_a108ffd7_u(t_22, v_21, t_27);
{ let __nm_s = t_28;
match &*__nm_s.v {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_30 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
v_29 = __f0.clone();
r_30 = v_29;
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
t_32 = a0.f_1.clone();
t_33 = Big::S(1i64);
t_34 = __nm_badd(x_1.clone(), t_33);
t_35 = a0.f_1.clone();
t_36 = __nm_bofu(((__nm_sblen(&*(t_35))) as u128));
t_37 = Big::S(1i64);
t_38 = __nm_badd(x_1, t_37);
t_39 = __nm_bsub(t_36, t_38);
t_40 = __nm_bofu(((__nm_sblen(&*(t_32.clone()))) as u128));
if (((__nm_blt(t_34.clone(), Big::S(0i64))) | (((__nm_blt(t_39.clone(), Big::S(0i64))) | (((__nm_blt(t_40.clone(), t_34.clone())) | (__nm_blt(__nm_bsub(t_40.clone(), t_34.clone()), t_39.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*(Arc::<str>::from("str.slice: range out of bounds")));
} else {
}
t_41 = (((__nm_btos(t_34.clone())) as u64)).wrapping_add(((__nm_btos(t_39.clone())) as u64));
if ((((((__nm_sbound(&*(t_32.clone()), ((__nm_btos(t_34.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*(t_32.clone()), t_41)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*(Arc::<str>::from("str.slice: not on character boundaries")));
} else {
}
t_42 = __nm_sslice(&*(t_32), ((__nm_btos(t_34)) as u64), ((__nm_btos(t_39)) as u64));
t_43 = Tstd_Tuple2_f5a56ca7 { f_0: r_31, f_1: t_42 };
tcp_a0 = t_43;
a0 = tcp_a0;
continue 'l_tail;
}
return r_44;
}
}

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_substrate_ui_Narrow) -> Arc<str> {
let mut v_0: Tstrata_types_ObjectTypeId = Tstrata_types_ObjectTypeId::__nm_zero();
let mut v_1: Tstrata_types_OnDelete = Tstrata_types_OnDelete::__nm_zero();
let mut t_2: u8 = 0u8;
let mut t_3: Arc<str> = Arc::<str>::from("");
let mut t_4: Arc<str> = Arc::<str>::from("");
let mut r_5: Arc<str> = Arc::<str>::from("");
let mut v_6: Tstrata_types_FieldType = Tstrata_types_FieldType::__nm_zero();
let mut t_7: Arc<str> = Arc::<str>::from("");
let mut t_8: Arc<str> = Arc::<str>::from("");
let mut v_9: Arc<Vec<Arc<str>>> = Arc::new(Vec::new());
let mut v_10: u64 = 0u64;
let mut v_11: Arc<Vec<Tstrata_types_RenditionDef>> = Arc::new(Vec::new());
let mut r_12: Arc<str> = Arc::<str>::from("");
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_FieldType::C0 => {
r_12 = Arc::<str>::from("str");
}
__nm_Tstrata_types_FieldType::C1 => {
r_12 = Arc::<str>::from("int");
}
__nm_Tstrata_types_FieldType::C2 => {
r_12 = Arc::<str>::from("bool");
}
__nm_Tstrata_types_FieldType::C3 => {
r_12 = Arc::<str>::from("time");
}
__nm_Tstrata_types_FieldType::C4(__f0, __f1) => {
v_0 = __f0.clone();
v_1 = __f1.clone();
t_2 = k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(a1, v_0.clone());
if (t_2) != 0 {
t_3 = v_0.f_0.clone();
t_4 = __nm_cat(&*(Arc::<str>::from("ref<")), &*(t_3));
r_5 = __nm_cat(&*(t_4), &*(Arc::<str>::from(">")));
} else {
r_5 = Arc::<str>::from("ref");
}
r_12 = r_5;
}
__nm_Tstrata_types_FieldType::C5(__f0) => {
v_6 = __f0.clone();
t_7 = k_strata_substrate_ui_type_name_b2d3f04f_u(v_6, a1);
t_8 = __nm_cat(&*(Arc::<str>::from("list<")), &*(t_7));
r_12 = __nm_cat(&*(t_8), &*(Arc::<str>::from(">")));
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
v_9 = __f0.clone();
v_10 = __f1.clone();
v_11 = __f2.clone();
r_12 = Arc::<str>::from("file");
}
__nm_Tstrata_types_FieldType::C7 => {
r_12 = Arc::<str>::from("language");
}
_ => {
__nm_trap();
}
}
}
return r_12;
}

pub fn k_strata_substrate_ui_with_shape_67235d9d_u(mut a0: Tstrata_types_Json, mut a1: Tstrata_types_Json) -> Tstrata_types_Json {
let mut v_0: u8 = 0u8;
let mut v_1: Arc<str> = Arc::<str>::from("");
let mut v_2: Arc<str> = Arc::<str>::from("");
let mut v_3: Arc<Vec<Tstrata_types_Json>> = Arc::new(Vec::new());
let mut v_4: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut t_5: Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>> = (Arc::new(|_p0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { __nm_trap() }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>);
let mut t_6: Tstd_Map_3e2222ea = Tstd_Map_3e2222ea::__nm_zero();
let mut r_7: Tstrata_types_Json = Tstrata_types_Json::__nm_zero();
{ let __nm_s = a0;
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}
__nm_Tstrata_types_Json::C1(__f0) => {
v_0 = __f0.clone();
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
v_1 = __f0.clone();
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(v_1)) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
v_2 = __f0.clone();
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
v_3 = __f0.clone();
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(v_3)) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
v_4 = __f0.clone();
t_5 = { (Arc::new(move |_a0: Arc<str>| -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<str>) -> Arc<dyn Fn(Arc<str>) -> Tstd_Ordering>>) };
t_6 = k_std_map_insert_a965dc39_u(t_5, v_4, Arc::<str>::from("shape"), a1);
r_7 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_6)) };
}
_ => {
__nm_trap();
}
}
}
return r_7;
}

