#![forbid(unsafe_code)]
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, unused_mut, unused_assignments, unused_variables, unused_parens, unused_braces, unreachable_code, unreachable_patterns, dead_code, unused_imports, clippy::all)]
use std::sync::Arc;
use nms_rt::*;
use nms_std::*;
use nms_strata_kernel_aggregates::*;
use nms_strata_kernel_automation::*;
use nms_strata_kernel_canon::*;
use nms_strata_kernel_debug_cyc::*;
use nms_strata_kernel_declared_types::*;
use nms_strata_kernel_definitions::*;
use nms_strata_kernel_expr_cyc::*;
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
use nms_strata_substrate_product::*;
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
pub struct Tstd_Tuple2_08d16738 {
pub f_0: Tstrata_types_Result_e7d1b428,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_08d16738 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_08d16738 { f_0: Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(Tstd_Map_19741f96 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0b505f21 {
pub f_0: Tstrata_types_Result_1af50578,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_0b505f21 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0b505f21 { f_0: Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C0(Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_0c066ac6 {
pub f_0: Tstrata_types_Result_a5070a23,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_0c066ac6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_0c066ac6 { f_0: Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C0(Tstd_Tuple5_1bae76c9 { f_0: Tstd_Map_d4f4b733 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_ca3cda9c { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_918c0c4a { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_19741f96 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Map_25bae264 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstd_Tuple2_26b73618 {
pub f_0: Tstrata_types_Result_e95f812c,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_26b73618 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_26b73618 { f_0: Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C0(Tstd_Map_074347ad { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_313657a9 {
pub f_0: Tstrata_types_Result_5e593781,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_313657a9 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_313657a9 { f_0: Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(Tstd_Map_d4f4b733 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_33874c05 {
pub f_0: Tstrata_types_Result_64a2a18d,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_33874c05 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_33874c05 { f_0: Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C0(Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_3e28698a {
pub f_0: Tstrata_types_Result_a3fcc7b6,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_3e28698a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_3e28698a { f_0: Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(Tstd_Map_b34b1416 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_4b8b992a {
pub f_0: Tstrata_types_Result_c923305f,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_4b8b992a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_4b8b992a { f_0: Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(Tstd_Map_918c0c4a { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_53688c0a {
pub f_0: Tstrata_types_Result_ba13e324,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_53688c0a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_53688c0a { f_0: Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(Tstd_Map_89c59361 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_57f12d19 {
pub f_0: Tstrata_types_Result_c86416eb,
pub f_1: Tstd_Map_31574068,
}

impl Tstd_Tuple2_57f12d19 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_57f12d19 { f_0: Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) }, f_1: Tstd_Map_31574068 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6a359e6d {
pub f_0: Tstrata_types_Result_381138ac,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_6a359e6d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6a359e6d { f_0: Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(Tstd_Map_4319e4a8 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6c0f117f {
pub f_0: Tstrata_types_Result_8686fe9c,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_6c0f117f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6c0f117f { f_0: Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C0(Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_6e974609 {
pub f_0: Tstrata_types_Result_527b125c,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_6e974609 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_6e974609 { f_0: Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(Tstd_Map_19a9c94d { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_89598b3a {
pub f_0: Tstrata_types_Result_d57cd77e,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_89598b3a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_89598b3a { f_0: Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C0(Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_8b11824a {
pub f_0: Tstrata_types_Result_689205c2,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_8b11824a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_8b11824a { f_0: Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C0(Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstd_Tuple2_93285e6e {
pub f_0: Tstrata_types_Result_d629980e,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_93285e6e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_93285e6e { f_0: Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C0(Tstd_Map_31574068 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9415a829 {
pub f_0: Tstrata_types_Result_5fa1f897,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_9415a829 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9415a829 { f_0: Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(Tstd_Map_a25d6b91 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9942f373 {
pub f_0: Tstrata_types_Result_f84ddcb6,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_9942f373 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9942f373 { f_0: Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(Tstd_Map_25bae264 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_9db3c99f {
pub f_0: Tstrata_types_Result_6816c1b3,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_9db3c99f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_9db3c99f { f_0: Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C0(Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_b3fa7ce5 {
pub f_0: Tstrata_types_Result_5ab8bf58,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_b3fa7ce5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b3fa7ce5 { f_0: Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C0(Tstd_Tuple3_e1a1c51f { f_0: Tstd_Map_a25d6b91 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_2d8a65c3 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_4319e4a8 { f_0: Arc::new(Vec::new()) } })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_b488f046 {
pub f_0: Tstrata_types_Result_68f31d50,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_b488f046 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_b488f046 { f_0: Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(Tstd_Map_f76c967d { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_befa5c50 {
pub f_0: Tstrata_types_Result_70bc78bf,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_befa5c50 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_befa5c50 { f_0: Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C0(Tstd_Map_3b27ed69 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_daa077fa {
pub f_0: Tstrata_types_Result_f397ee50,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_daa077fa {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_daa077fa { f_0: Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(Tstd_Map_6067714f { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstd_Tuple2_f348a204 {
pub f_0: Tstrata_types_Result_fa2f71ab,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_f348a204 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f348a204 { f_0: Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C0(Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f711689c {
pub f_0: Tstrata_types_Result_d894e8d5,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_f711689c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f711689c { f_0: Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(Tstd_Map_2d8a65c3 { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f84ccbfb {
pub f_0: Tstrata_types_Result_c86416eb,
pub f_1: Tstd_Set_284063f7,
}

impl Tstd_Tuple2_f84ccbfb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f84ccbfb { f_0: Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) }, f_1: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) } } }
}

#[derive(Clone)]
pub struct Tstd_Tuple2_f89c4f6b {
pub f_0: Tstrata_types_Result_1827b603,
pub f_1: Tstd_Map_3e2222ea,
}

impl Tstd_Tuple2_f89c4f6b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstd_Tuple2_f89c4f6b { f_0: Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(Tstd_Map_ca3cda9c { f_0: Arc::new(Vec::new()) })) }, f_1: Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) } } }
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
pub struct Tstrata_substrate_product_ProductBundle {
pub f_0: Arc<String>,
pub f_1: Arc<String>,
pub f_2: Tstd_Option_ac72a09a,
pub f_3: Tstd_Option_85a400cc,
pub f_4: Tstd_Map_8000f1a8,
pub f_5: Tstd_Map_d57eb5a3,
pub f_6: Tstd_Map_31574068,
pub f_7: Tstd_Map_c09b7cca,
pub f_8: Tstd_Map_83000ed9,
pub f_9: Tstd_Map_2cf67cf9,
pub f_10: Tstd_Map_c971934e,
pub f_11: Tstd_Map_89c59361,
pub f_12: Tstd_Map_6067714f,
pub f_13: Tstd_Map_19a9c94d,
pub f_14: Tstd_Map_a25d6b91,
pub f_15: Tstd_Map_2d8a65c3,
pub f_16: Tstd_Map_4319e4a8,
pub f_17: Tstd_Map_b34b1416,
pub f_18: Tstd_Map_f76c967d,
pub f_19: Tstd_Map_d4f4b733,
pub f_20: Tstd_Map_ca3cda9c,
pub f_21: Tstd_Map_918c0c4a,
pub f_22: Tstd_Map_19741f96,
pub f_23: Tstd_Map_25bae264,
pub f_24: Tstd_Map_3b27ed69,
pub f_25: Tstd_Set_284063f7,
pub f_26: Tstd_Map_074347ad,
pub f_27: Arc<Vec<Tstrata_substrate_product_Unbuilt>>,
}

impl Tstrata_substrate_product_ProductBundle {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_ProductBundle { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_3: Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) }, f_4: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_5: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Map_31574068 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_11: Tstd_Map_89c59361 { f_0: Arc::new(Vec::new()) }, f_12: Tstd_Map_6067714f { f_0: Arc::new(Vec::new()) }, f_13: Tstd_Map_19a9c94d { f_0: Arc::new(Vec::new()) }, f_14: Tstd_Map_a25d6b91 { f_0: Arc::new(Vec::new()) }, f_15: Tstd_Map_2d8a65c3 { f_0: Arc::new(Vec::new()) }, f_16: Tstd_Map_4319e4a8 { f_0: Arc::new(Vec::new()) }, f_17: Tstd_Map_b34b1416 { f_0: Arc::new(Vec::new()) }, f_18: Tstd_Map_f76c967d { f_0: Arc::new(Vec::new()) }, f_19: Tstd_Map_d4f4b733 { f_0: Arc::new(Vec::new()) }, f_20: Tstd_Map_ca3cda9c { f_0: Arc::new(Vec::new()) }, f_21: Tstd_Map_918c0c4a { f_0: Arc::new(Vec::new()) }, f_22: Tstd_Map_19741f96 { f_0: Arc::new(Vec::new()) }, f_23: Tstd_Map_25bae264 { f_0: Arc::new(Vec::new()) }, f_24: Tstd_Map_3b27ed69 { f_0: Arc::new(Vec::new()) }, f_25: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_26: Tstd_Map_074347ad { f_0: Arc::new(Vec::new()) }, f_27: Arc::new(Vec::new()) } }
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
pub struct Tstrata_substrate_product_Unbuilt {
pub f_0: Arc<String>,
pub f_1: Big,
}

impl Tstrata_substrate_product_Unbuilt {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_substrate_product_Unbuilt { f_0: Arc::new(String::new()), f_1: Big::default() } }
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
pub enum __nm_Tstrata_types_Result_060ccec5 {
C0(Tstrata_substrate_product_ProductBundle),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_060ccec5 { pub v: Arc<__nm_Tstrata_types_Result_060ccec5> }

impl Tstrata_types_Result_060ccec5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C0(Tstrata_substrate_product_ProductBundle { f_0: Arc::new(String::new()), f_1: Arc::new(String::new()), f_2: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) }, f_3: Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) }, f_4: Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) }, f_5: Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) }, f_6: Tstd_Map_31574068 { f_0: Arc::new(Vec::new()) }, f_7: Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) }, f_8: Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) }, f_9: Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) }, f_10: Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) }, f_11: Tstd_Map_89c59361 { f_0: Arc::new(Vec::new()) }, f_12: Tstd_Map_6067714f { f_0: Arc::new(Vec::new()) }, f_13: Tstd_Map_19a9c94d { f_0: Arc::new(Vec::new()) }, f_14: Tstd_Map_a25d6b91 { f_0: Arc::new(Vec::new()) }, f_15: Tstd_Map_2d8a65c3 { f_0: Arc::new(Vec::new()) }, f_16: Tstd_Map_4319e4a8 { f_0: Arc::new(Vec::new()) }, f_17: Tstd_Map_b34b1416 { f_0: Arc::new(Vec::new()) }, f_18: Tstd_Map_f76c967d { f_0: Arc::new(Vec::new()) }, f_19: Tstd_Map_d4f4b733 { f_0: Arc::new(Vec::new()) }, f_20: Tstd_Map_ca3cda9c { f_0: Arc::new(Vec::new()) }, f_21: Tstd_Map_918c0c4a { f_0: Arc::new(Vec::new()) }, f_22: Tstd_Map_19741f96 { f_0: Arc::new(Vec::new()) }, f_23: Tstd_Map_25bae264 { f_0: Arc::new(Vec::new()) }, f_24: Tstd_Map_3b27ed69 { f_0: Arc::new(Vec::new()) }, f_25: Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) }, f_26: Tstd_Map_074347ad { f_0: Arc::new(Vec::new()) }, f_27: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_1827b603 {
C0(Tstd_Map_ca3cda9c),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_1827b603 { pub v: Arc<__nm_Tstrata_types_Result_1827b603> }

impl Tstrata_types_Result_1827b603 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(Tstd_Map_ca3cda9c { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_1af50578 {
C0(Tstd_Map_2cf67cf9),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_1af50578 { pub v: Arc<__nm_Tstrata_types_Result_1af50578> }

impl Tstrata_types_Result_1af50578 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C0(Tstd_Map_2cf67cf9 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_381138ac {
C0(Tstd_Map_4319e4a8),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_381138ac { pub v: Arc<__nm_Tstrata_types_Result_381138ac> }

impl Tstrata_types_Result_381138ac {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(Tstd_Map_4319e4a8 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_426dc635 {
C0(Arc<Vec<Tstrata_types_Permission>>),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_426dc635 { pub v: Arc<__nm_Tstrata_types_Result_426dc635> }

impl Tstrata_types_Result_426dc635 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C0(Arc::new(Vec::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_48c63e4b {
C0(Tstd_Option_85a400cc),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_48c63e4b { pub v: Arc<__nm_Tstrata_types_Result_48c63e4b> }

impl Tstrata_types_Result_48c63e4b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C0(Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_527b125c {
C0(Tstd_Map_19a9c94d),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_527b125c { pub v: Arc<__nm_Tstrata_types_Result_527b125c> }

impl Tstrata_types_Result_527b125c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(Tstd_Map_19a9c94d { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5ab8bf58 {
C0(Tstd_Tuple3_e1a1c51f),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_5ab8bf58 { pub v: Arc<__nm_Tstrata_types_Result_5ab8bf58> }

impl Tstrata_types_Result_5ab8bf58 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C0(Tstd_Tuple3_e1a1c51f { f_0: Tstd_Map_a25d6b91 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_2d8a65c3 { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_4319e4a8 { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5e593781 {
C0(Tstd_Map_d4f4b733),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_5e593781 { pub v: Arc<__nm_Tstrata_types_Result_5e593781> }

impl Tstrata_types_Result_5e593781 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(Tstd_Map_d4f4b733 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_5fa1f897 {
C0(Tstd_Map_a25d6b91),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_5fa1f897 { pub v: Arc<__nm_Tstrata_types_Result_5fa1f897> }

impl Tstrata_types_Result_5fa1f897 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(Tstd_Map_a25d6b91 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_64a2a18d {
C0(Tstd_Map_d57eb5a3),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_64a2a18d { pub v: Arc<__nm_Tstrata_types_Result_64a2a18d> }

impl Tstrata_types_Result_64a2a18d {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C0(Tstd_Map_d57eb5a3 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_6816c1b3 {
C0(Tstd_Map_8000f1a8),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_6816c1b3 { pub v: Arc<__nm_Tstrata_types_Result_6816c1b3> }

impl Tstrata_types_Result_6816c1b3 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C0(Tstd_Map_8000f1a8 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_689205c2 {
C0(Tstd_Map_c971934e),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_689205c2 { pub v: Arc<__nm_Tstrata_types_Result_689205c2> }

impl Tstrata_types_Result_689205c2 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C0(Tstd_Map_c971934e { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_68f31d50 {
C0(Tstd_Map_f76c967d),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_68f31d50 { pub v: Arc<__nm_Tstrata_types_Result_68f31d50> }

impl Tstrata_types_Result_68f31d50 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(Tstd_Map_f76c967d { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_70bc78bf {
C0(Tstd_Map_3b27ed69),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_70bc78bf { pub v: Arc<__nm_Tstrata_types_Result_70bc78bf> }

impl Tstrata_types_Result_70bc78bf {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C0(Tstd_Map_3b27ed69 { f_0: Arc::new(Vec::new()) })) } }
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

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_8357a778 {
C0(Tstrata_substrate_product_PlatformRange),
C1(Arc<String>),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_8357a778 { pub v: Arc<__nm_Tstrata_types_Result_8357a778> }

impl Tstrata_types_Result_8357a778 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C0(Tstrata_substrate_product_PlatformRange { f_0: Arc::new(String::new()), f_1: Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_8686fe9c {
C0(Tstd_Map_c09b7cca),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_8686fe9c { pub v: Arc<__nm_Tstrata_types_Result_8686fe9c> }

impl Tstrata_types_Result_8686fe9c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C0(Tstd_Map_c09b7cca { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_8e9abfbe {
C0(Tstd_Map_3e2222ea),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_8e9abfbe { pub v: Arc<__nm_Tstrata_types_Result_8e9abfbe> }

impl Tstrata_types_Result_8e9abfbe {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(Tstd_Map_3e2222ea { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_9304903a {
C0(Arc<String>),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_9304903a { pub v: Arc<__nm_Tstrata_types_Result_9304903a> }

impl Tstrata_types_Result_9304903a {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C0(Arc::new(String::new()))) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_a3fcc7b6 {
C0(Tstd_Map_b34b1416),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_a3fcc7b6 { pub v: Arc<__nm_Tstrata_types_Result_a3fcc7b6> }

impl Tstrata_types_Result_a3fcc7b6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(Tstd_Map_b34b1416 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_a5070a23 {
C0(Tstd_Tuple5_1bae76c9),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_a5070a23 { pub v: Arc<__nm_Tstrata_types_Result_a5070a23> }

impl Tstrata_types_Result_a5070a23 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C0(Tstd_Tuple5_1bae76c9 { f_0: Tstd_Map_d4f4b733 { f_0: Arc::new(Vec::new()) }, f_1: Tstd_Map_ca3cda9c { f_0: Arc::new(Vec::new()) }, f_2: Tstd_Map_918c0c4a { f_0: Arc::new(Vec::new()) }, f_3: Tstd_Map_19741f96 { f_0: Arc::new(Vec::new()) }, f_4: Tstd_Map_25bae264 { f_0: Arc::new(Vec::new()) } })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_ba13e324 {
C0(Tstd_Map_89c59361),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_ba13e324 { pub v: Arc<__nm_Tstrata_types_Result_ba13e324> }

impl Tstrata_types_Result_ba13e324 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(Tstd_Map_89c59361 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_c86416eb {
C0(u8),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c86416eb { pub v: Arc<__nm_Tstrata_types_Result_c86416eb> }

impl Tstrata_types_Result_c86416eb {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_c923305f {
C0(Tstd_Map_918c0c4a),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_c923305f { pub v: Arc<__nm_Tstrata_types_Result_c923305f> }

impl Tstrata_types_Result_c923305f {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(Tstd_Map_918c0c4a { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_d57cd77e {
C0(Tstd_Set_284063f7),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_d57cd77e { pub v: Arc<__nm_Tstrata_types_Result_d57cd77e> }

impl Tstrata_types_Result_d57cd77e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C0(Tstd_Set_284063f7 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_d629980e {
C0(Tstd_Map_31574068),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_d629980e { pub v: Arc<__nm_Tstrata_types_Result_d629980e> }

impl Tstrata_types_Result_d629980e {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C0(Tstd_Map_31574068 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_d894e8d5 {
C0(Tstd_Map_2d8a65c3),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_d894e8d5 { pub v: Arc<__nm_Tstrata_types_Result_d894e8d5> }

impl Tstrata_types_Result_d894e8d5 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(Tstd_Map_2d8a65c3 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e7d1b428 {
C0(Tstd_Map_19741f96),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e7d1b428 { pub v: Arc<__nm_Tstrata_types_Result_e7d1b428> }

impl Tstrata_types_Result_e7d1b428 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(Tstd_Map_19741f96 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_e95f812c {
C0(Tstd_Map_074347ad),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_e95f812c { pub v: Arc<__nm_Tstrata_types_Result_e95f812c> }

impl Tstrata_types_Result_e95f812c {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C0(Tstd_Map_074347ad { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_eac5af0b {
C0(Tstd_Option_ac72a09a),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_eac5af0b { pub v: Arc<__nm_Tstrata_types_Result_eac5af0b> }

impl Tstrata_types_Result_eac5af0b {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C0(Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_f397ee50 {
C0(Tstd_Map_6067714f),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_f397ee50 { pub v: Arc<__nm_Tstrata_types_Result_f397ee50> }

impl Tstrata_types_Result_f397ee50 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(Tstd_Map_6067714f { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_f84ddcb6 {
C0(Tstd_Map_25bae264),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_f84ddcb6 { pub v: Arc<__nm_Tstrata_types_Result_f84ddcb6> }

impl Tstrata_types_Result_f84ddcb6 {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(Tstd_Map_25bae264 { f_0: Arc::new(Vec::new()) })) } }
}

#[derive(Clone)]
pub enum __nm_Tstrata_types_Result_fa2f71ab {
C0(Tstd_Map_83000ed9),
C1(Tstrata_substrate_product_BundleError),
}
#[derive(Clone)]
pub struct Tstrata_types_Result_fa2f71ab { pub v: Arc<__nm_Tstrata_types_Result_fa2f71ab> }

impl Tstrata_types_Result_fa2f71ab {
#[inline(never)]
pub fn __nm_zero() -> Self { Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C0(Tstd_Map_83000ed9 { f_0: Arc::new(Vec::new()) })) } }
}

pub fn k_std_array_concat_e9ba1a9f_u(mut a0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut t_0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_2: u64;
let mut t_3: u64;
t_0 = a0;
t_2 = 0u64;
t_3 = (a1.len() as u64);
'l_L_4: loop {
__nm_tick("std.array.concat");
let mut t_1: Tstrata_substrate_product_OwnedEntity;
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
let mut t_0: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_std_array_filter_5daa710c_u_k97954dab();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a1.len() as u64);
'l_L_5: loop {
__nm_tick("std.array.filter");
let mut t_2: Tstrata_substrate_product_OwnedEntity;
let mut t_6: u8;
let mut r_7: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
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
let mut x_0: Big;
let mut x_1: Big;
let mut t_2: Big;
let mut t_3: Big;
let mut t_4: Arc<Vec<Big>>;
let mut t_5: Tstd_Tuple2_8e050a9b;
let mut t_6: Tstd_Tuple2_8e050a9b;
let mut t_8: u64;
let mut t_9: u64;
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
let mut t_7: Big;
let mut t_11: Big;
let mut x_12: Big;
let mut t_13: u8;
let mut r_44: Tstd_Tuple2_8e050a9b;
if ((((t_8) >= (t_9)) as u8)) != 0 {
break 'l_L_10;
} else {
}
t_7 = t_4[__nm_ix(t_8)].clone();
t_11 = __nm_bofu((((t_6.f_1.len() as u64)) as u128));
x_12 = __nm_bsub(t_11, t_6.f_0.clone());
t_13 = __nm_ble(x_0.clone(), t_6.f_0.clone());
if (t_13) != 0 {
let mut t_14: Big;
let mut t_15: Tstrata_substrate_product_OwnedEntity;
let mut t_16: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
t_14 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_14, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_15 = a2[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_16 = { let mut __t = t_6.f_1; let __v = t_15; __nm_push("std.array.merge", &mut __t, __v); __t };
r_44 = Tstd_Tuple2_8e050a9b { f_0: t_6.f_0, f_1: t_16 };
} else {
let mut t_17: u8;
let mut r_43: Tstd_Tuple2_8e050a9b;
t_17 = __nm_ble(x_1.clone(), x_12.clone());
if (t_17) != 0 {
let mut t_18: Big;
let mut t_19: Big;
let mut t_20: Big;
let mut t_21: Tstrata_substrate_product_OwnedEntity;
let mut t_22: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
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
let mut t_23: Big;
let mut t_24: Tstrata_substrate_product_OwnedEntity;
let mut t_25: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>;
let mut t_26: Big;
let mut t_27: Tstrata_substrate_product_OwnedEntity;
let mut t_28: Tstd_Ordering;
let mut r_42: Tstd_Tuple2_8e050a9b;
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
let mut t_29: Big;
let mut t_30: Tstrata_substrate_product_OwnedEntity;
let mut t_31: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
t_29 = __nm_bofu((((a2.len() as u64)) as u128));
if (((__nm_blt(x_12.clone(), Big::S(0i64))) | (__nm_ble(t_29, x_12.clone())))) != 0 {
__nm_fail("std.array.merge", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_30 = a2[__nm_ix(((__nm_btos(x_12)) as u64))].clone();
t_31 = { let mut __t = t_6.f_1; let __v = t_30; __nm_push("std.array.merge", &mut __t, __v); __t };
r_42 = Tstd_Tuple2_8e050a9b { f_0: t_6.f_0, f_1: t_31 };
}
_ => {
let mut t_32: Big;
let mut t_33: Big;
let mut t_34: Big;
let mut t_35: Tstrata_substrate_product_OwnedEntity;
let mut t_36: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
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
let mut t_0: Big;
let mut t_1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
t_0 = Big::S(0i64);
t_1 = Arc::new(Vec::<Tstrata_substrate_product_OwnedEntity>::new());
return Tstd_Tuple2_8e050a9b { f_0: t_0, f_1: t_1 };
}

pub fn k_std_array_merge_d23d3c2f_u_k20954ebe() -> Tstd_Tuple2_8e050a9b { __nm_konst(2412934430096716397u64, "k_std_array_merge_d23d3c2f_u_k20954ebe", k_std_array_merge_d23d3c2f_u_k20954ebe__nm_init) }

pub fn k_std_array_sort_c01fad24_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Tstd_Ordering>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> {
let mut x_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_13: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
x_0 = __nm_bofu((((a1.len() as u64)) as u128));
t_1 = Big::S(1i64);
t_2 = __nm_ble(x_0.clone(), t_1);
if (t_2) != 0 {
r_13 = a1;
} else {
let mut t_3: Big;
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: Big;
let mut t_7: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_8: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_9: Big;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_12: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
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

pub fn k_strata_kernel_json_de_invalid_3608cc0f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8357a778 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
t_0 = k_strata_kernel_json_de_invalid_3608cc0f_u_k9ae3dffd();
t_1 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_2 = __nm_cat(t_0, &*{t_1});
t_3 = k_strata_kernel_json_de_invalid_3608cc0f_u_kc01597d5();
t_4 = __nm_cat(t_2, &*{t_3});
t_5 = __nm_cat(t_4, &*{a1});
return Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(t_5)) };
}

pub fn k_strata_kernel_json_str_array_24b5415f_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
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

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_318929c7 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_4: Tstrata_types_Result_318929c7;
let mut r_72: Tstrata_types_Result_318929c7;
t_0 = k_strata_kernel_json_de_str_172dcb3a(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_1: Arc<String>;
let mut t_2: Tstrata_substrate_bundle_PermissionSpec;
v_1 = __f0;
t_2 = Tstrata_substrate_bundle_PermissionSpec { v: Arc::new(__nm_Tstrata_substrate_bundle_PermissionSpec::C0(v_1)) };
r_4 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(t_2)) };
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_3: Arc<String>;
v_3 = __f0;
r_4 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_3)) };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_318929c7::C0(__f0) => {
let mut v_5: Tstrata_substrate_bundle_PermissionSpec;
v_5 = __f0;
r_72 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(v_5)) };
}
__nm_Tstrata_types_Result_318929c7::C1(__f0) => {
let mut r_68: Tstrata_types_Result_318929c7;
let mut r_71: Tstrata_types_Result_318929c7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_17: Tstd_Option_6287af5a;
let mut x_18: Tstd_Option_6287af5a;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<String>;
let mut t_21: Tstd_Option_3ee93bd4;
let mut r_26: Tstd_Option_583c48b4;
let mut x_27: Tstd_Option_583c48b4;
let mut x_28: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_35: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_36: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_43: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_44: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_45: Tstd_Option_28373926;
let mut t_46: Tstd_Option_28373926;
let mut t_48: u64;
let mut t_49: u64;
let mut r_67: Tstrata_types_Result_318929c7;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ked7e4944();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_17 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7c50c0c8();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
let mut t_16: Tstrata_types_Result_b458f903;
v_15 = __f0;
t_16 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_15);
r_17 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_16)) };
}
_ => {
__nm_trap();
}
}
}
x_18 = r_17;
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k03f494fe();
t_21 = k_std_map_get_a108ffd7_u(t_19, v_11, t_20);
{ let __nm_s = t_21;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_26 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k13492ce1();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_22: Tstrata_types_Json;
let mut t_23: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>;
let mut t_25: Tstrata_types_Result_2a77e3f6;
v_22 = __f0;
t_23 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering> { k_strata_types_ObjectAction_cmp_198a5e85(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3ca6d467 { k_strata_kernel_json_de_types_ObjectAction_cda21969(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>) };
t_25 = k_strata_kernel_json_de_set_303c93ac_u(t_23, t_24, v_22);
r_26 = Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C1(t_25)) };
}
_ => {
__nm_trap();
}
}
}
x_27 = r_26;
x_28 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d();
{ let __nm_s = x_18.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_35 = x_28;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_29: Tstrata_types_Result_b458f903;
let mut r_34: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_29 = __f0.clone();
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_34 = x_28;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: Arc<String>;
let mut t_33: Tstd_Tuple2_c93ae201;
v_31 = __f0;
t_32 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ked7e4944();
t_33 = Tstd_Tuple2_c93ae201 { f_0: t_32, f_1: v_31 };
r_34 = { let mut __t = x_28; let __v = t_33; __nm_push("strata.substrate.json.de.bundle.PermissionSpec", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
_ => {
__nm_trap();
}
}
}
x_36 = r_35;
{ let __nm_s = x_27.clone();
match &*__nm_s.v {
__nm_Tstd_Option_583c48b4::C0 => {
r_43 = x_36;
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_37: Tstrata_types_Result_2a77e3f6;
let mut r_42: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_37 = __f0.clone();
{ let __nm_s = v_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
r_42 = x_36;
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Tstd_Tuple2_c93ae201;
v_39 = __f0;
t_40 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k03f494fe();
t_41 = Tstd_Tuple2_c93ae201 { f_0: t_40, f_1: v_39 };
r_42 = { let mut __t = x_36; let __v = t_41; __nm_push("strata.substrate.json.de.bundle.PermissionSpec", &mut __t, __v); __t };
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
x_44 = r_43;
t_45 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7df669ac();
t_46 = t_45;
t_48 = 0u64;
t_49 = (x_44.len() as u64);
'l_L_50: loop {
__nm_tick("strata.substrate.json.de.bundle.PermissionSpec");
let mut t_47: Tstd_Tuple2_c93ae201;
let mut r_54: Tstd_Option_28373926;
if ((((t_48) >= (t_49)) as u8)) != 0 {
break 'l_L_50;
} else {
}
t_47 = x_44[__nm_ix(t_48)].clone();
{ let __nm_s = t_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_54 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_47)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_51: Tstd_Tuple2_c93ae201;
let mut t_52: u8;
let mut r_53: Tstd_Option_28373926;
v_51 = __f0.clone();
t_52 = __nm_slt(&*{t_47.f_0.clone()}, &*{v_51.f_0});
if (t_52) != 0 {
r_53 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_47)) };
} else {
r_53 = t_46;
}
r_54 = r_53;
}
_ => {
__nm_trap();
}
}
}
t_46 = r_54;
t_48 = (t_48).wrapping_add(1u64);
}
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_56: Tstrata_types_Result_b458f903;
let mut r_65: Tstrata_types_Result_318929c7;
{ let __nm_s = x_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_56 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_55: Tstrata_types_Result_b458f903;
v_55 = __f0;
r_56 = v_55;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_57: Tstrata_types_ObjectTypeId;
let mut r_59: Tstrata_types_Result_2a77e3f6;
let mut r_63: Tstrata_types_Result_318929c7;
v_57 = __f0;
{ let __nm_s = x_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_583c48b4::C0 => {
r_59 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442();
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_58: Tstrata_types_Result_2a77e3f6;
v_58 = __f0;
r_59 = v_58;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
let mut v_60: Tstd_Set_ce3f58bf;
let mut t_61: Tstrata_substrate_bundle_PermissionSpec;
v_60 = __f0;
t_61 = Tstrata_substrate_bundle_PermissionSpec { v: Arc::new(__nm_Tstrata_substrate_bundle_PermissionSpec::C1(v_57, v_60)) };
r_63 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(t_61)) };
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_62: Arc<String>;
v_62 = __f0;
r_63 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_62)) };
}
_ => {
__nm_trap();
}
}
}
r_65 = r_63;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_64: Arc<String>;
v_64 = __f0;
r_65 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_64)) };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_65;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_66: Tstd_Tuple2_c93ae201;
v_66 = __f0;
r_67 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_66.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
r_68 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e();
}
}
}
{ let __nm_s = r_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_318929c7::C0(__f0) => {
let mut v_69: Tstrata_substrate_bundle_PermissionSpec;
v_69 = __f0;
r_71 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(v_69)) };
}
__nm_Tstrata_types_Result_318929c7::C1(__f0) => {
r_71 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231();
}
_ => {
__nm_trap();
}
}
}
r_72 = r_71;
}
_ => {
__nm_trap();
}
}
}
return r_72;
}

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k03f494fe__nm_init() -> Arc<String> {
return Arc::new(String::from("actions"));
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k03f494fe() -> Arc<String> { __nm_konst(8941231822037127716u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k03f494fe", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k03f494fe__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442__nm_init() -> Tstrata_types_Result_2a77e3f6 {
return Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(Arc::new(String::from("missing field `actions`")))) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442() -> Tstrata_types_Result_2a77e3f6 { __nm_konst(16238951142653956662u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k13492ce1__nm_init() -> Tstd_Option_583c48b4 {
return Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C0) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k13492ce1() -> Tstd_Option_583c48b4 { __nm_konst(175559467213237777u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k13492ce1", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k13492ce1__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231__nm_init() -> Tstrata_types_Result_318929c7 {
return Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(Arc::new(String::from("data did not match any variant of untagged enum PermissionSpec")))) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231() -> Tstrata_types_Result_318929c7 { __nm_konst(17428059726933100919u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7c50c0c8__nm_init() -> Tstd_Option_6287af5a {
return Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7c50c0c8() -> Tstd_Option_6287af5a { __nm_konst(5205951144208355883u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7c50c0c8", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7c50c0c8__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7df669ac__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7df669ac() -> Tstd_Option_28373926 { __nm_konst(4593837739588182075u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7df669ac", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k7df669ac__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(Arc::new(String::from("missing field `object`")))) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534() -> Tstrata_types_Result_b458f903 { __nm_konst(16878287220709010266u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e__nm_init() -> Tstrata_types_Result_318929c7 {
return Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(Arc::new(String::new()))) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e() -> Tstrata_types_Result_318929c7 { __nm_konst(10699391115982771959u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ked7e4944__nm_init() -> Arc<String> {
return Arc::new(String::from("object"));
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ked7e4944() -> Arc<String> { __nm_konst(3837272023604205682u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ked7e4944", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ked7e4944__nm_init) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(15550360102591700268u64, "k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d", k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d__nm_init) }

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_8357a778 {
let mut r_114: Tstrata_types_Result_8357a778;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_7: Arc<Vec<Tstrata_types_Json>>;
v_7 = __f0.clone();
r_114 = k_strata_substrate_json_de_product_Platfor_b8bb0954_o0(v_7);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
v_39 = __f0.clone();
r_114 = k_strata_substrate_json_de_product_Platfor_b8bb0954_o1(v_39);
}
_ => {
let mut t_0: Arc<String>;
t_0 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kce43c654();
r_114 = k_strata_kernel_json_de_invalid_3608cc0f_u(a0, t_0);
}
}
}
return r_114;
}

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k0a3896e0__nm_init() -> Tstd_Option_6afa7963 {
return Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k0a3896e0() -> Tstd_Option_6afa7963 { __nm_konst(12893602290400660098u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k0a3896e0", k_strata_substrate_json_de_product_Platfor_b8bb0954_k0a3896e0__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k1c1aa048__nm_init() -> Tstd_Option_28373926 {
return Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k1c1aa048() -> Tstd_Option_28373926 { __nm_konst(8022109120761698398u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k1c1aa048", k_strata_substrate_json_de_product_Platfor_b8bb0954_k1c1aa048__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66__nm_init() -> Arc<String> {
return Arc::new(String::from("below"));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66() -> Arc<String> { __nm_konst(434941015267088918u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66", k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd__nm_init() -> Arc<String> {
return Arc::new(String::from("min"));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd() -> Arc<String> { __nm_konst(5543553600388293993u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd", k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k5ac238c9__nm_init() -> Arc<String> {
return Arc::new(String::from("`, expected `min` or `below`"));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k5ac238c9() -> Arc<String> { __nm_konst(10990661893149826313u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k5ac238c9", k_strata_substrate_json_de_product_Platfor_b8bb0954_k5ac238c9__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k617a3c49__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown field `"));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k617a3c49() -> Arc<String> { __nm_konst(7464126883522453335u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k617a3c49", k_strata_substrate_json_de_product_Platfor_b8bb0954_k617a3c49__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k730c170d__nm_init() -> Arc<String> {
return Arc::new(String::from(", expected fewer elements in array"));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k730c170d() -> Arc<String> { __nm_konst(18387528799032920728u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k730c170d", k_strata_substrate_json_de_product_Platfor_b8bb0954_k730c170d__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("missing field `min`")))) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc() -> Tstrata_types_Result_bf59562b { __nm_konst(4250180247894355978u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc", k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(Arc::new(String::from("invalid length 0, expected struct PlatformRange with 2 elements")))) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4() -> Tstrata_types_Result_bf59562b { __nm_konst(17889412201241365214u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4", k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k8b8073d9__nm_init() -> Tstd_Option_f2e77094 {
return Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k8b8073d9() -> Tstd_Option_f2e77094 { __nm_konst(17449842517339196260u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_k8b8073d9", k_strata_substrate_json_de_product_Platfor_b8bb0954_k8b8073d9__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __nm_konst(6956884814567355757u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd", k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kc3891771__nm_init() -> Arc<String> {
return Arc::new(String::from("invalid length "));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kc3891771() -> Arc<String> { __nm_konst(17940175760130199795u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_kc3891771", k_strata_substrate_json_de_product_Platfor_b8bb0954_kc3891771__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f() -> Tstrata_types_Result_d2fe202b { __nm_konst(1406616934768003559u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f", k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f__nm_init) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kce43c654__nm_init() -> Arc<String> {
return Arc::new(String::from("struct PlatformRange"));
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kce43c654() -> Arc<String> { __nm_konst(5448554414331366065u64, "k_strata_substrate_json_de_product_Platfor_b8bb0954_kce43c654", k_strata_substrate_json_de_product_Platfor_b8bb0954_kce43c654__nm_init) }

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_o0(mut v_7: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_8357a778 {
let mut x_8: Big;
let mut t_9: Big;
let mut t_10: u8;
let mut r_14: Tstrata_types_Result_bf59562b;
let mut x_15: Tstrata_types_Result_bf59562b;
let mut r_38: Tstrata_types_Result_8357a778;
let mut r_114: Tstrata_types_Result_8357a778;
x_8 = __nm_bofu((((v_7.len() as u64)) as u128));
t_9 = Big::S(0i64);
t_10 = __nm_blt(t_9, x_8.clone());
if (t_10) != 0 {
let mut t_11: Big;
let mut t_12: Big;
let mut t_13: Tstrata_types_Json;
t_11 = Big::S(0i64);
t_12 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_11.clone(), Big::S(0i64))) | (__nm_ble(t_12, t_11.clone())))) != 0 {
__nm_fail("strata.substrate.json.de.product.PlatformRange", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_13 = v_7[__nm_ix(((__nm_btos(t_11)) as u64))].clone();
r_14 = k_strata_kernel_json_de_str_172dcb3a(t_13);
} else {
r_14 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4();
}
x_15 = r_14;
{ let __nm_s = x_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_16: Arc<String>;
let mut t_17: Big;
let mut t_18: u8;
let mut r_23: Tstrata_types_Result_d2fe202b;
let mut x_24: Tstrata_types_Result_d2fe202b;
let mut r_36: Tstrata_types_Result_8357a778;
v_16 = __f0;
t_17 = Big::S(1i64);
t_18 = __nm_blt(t_17, x_8.clone());
if (t_18) != 0 {
let mut t_19: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_20: Big;
let mut t_21: Big;
let mut t_22: Tstrata_types_Json;
t_19 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_20 = Big::S(1i64);
t_21 = __nm_bofu((((v_7.len() as u64)) as u128));
if (((__nm_blt(t_20.clone(), Big::S(0i64))) | (__nm_ble(t_21, t_20.clone())))) != 0 {
__nm_fail("strata.substrate.json.de.product.PlatformRange", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_22 = {v_7}[__nm_ix(((__nm_btos(t_20)) as u64))].clone();
r_23 = k_strata_kernel_json_de_option_67999e6b_u(t_19, t_22);
} else {
r_23 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f();
}
x_24 = r_23;
{ let __nm_s = x_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_25: Tstd_Option_ac72a09a;
let mut t_26: Big;
let mut t_27: u8;
let mut r_34: Tstrata_types_Result_8357a778;
v_25 = __f0;
t_26 = Big::S(2i64);
t_27 = __nm_blt(t_26, x_8.clone());
if (t_27) != 0 {
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Arc<String>;
t_28 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kc3891771();
t_29 = __nm_bdec(x_8);
t_30 = __nm_cat(t_28, &*{t_29});
t_31 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k730c170d();
t_32 = __nm_cat(t_30, &*{t_31});
r_34 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(t_32)) };
} else {
let mut t_33: Tstrata_substrate_product_PlatformRange;
t_33 = Tstrata_substrate_product_PlatformRange { f_0: v_16, f_1: v_25 };
r_34 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C0(t_33)) };
}
r_36 = r_34;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_35: Arc<String>;
v_35 = __f0;
r_36 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_35)) };
}
_ => {
__nm_trap();
}
}
}
r_38 = r_36;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_37: Arc<String>;
v_37 = __f0;
r_38 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_37)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_38;
return r_114;
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_o1(mut v_39: Tstd_Map_3e2222ea) -> Tstrata_types_Result_8357a778 {
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Arc<String>;
let mut t_42: Tstd_Option_3ee93bd4;
let mut r_45: Tstd_Option_f2e77094;
let mut x_46: Tstd_Option_f2e77094;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<String>;
let mut t_49: Tstd_Option_3ee93bd4;
let mut r_53: Tstd_Option_6afa7963;
let mut x_54: Tstd_Option_6afa7963;
let mut x_55: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_62: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_63: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_70: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_71: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_72: Arc<Vec<Arc<String>>>;
let mut t_73: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_75: u64;
let mut t_76: u64;
let mut x_90: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_91: Tstd_Option_28373926;
let mut t_92: Tstd_Option_28373926;
let mut t_94: u64;
let mut t_95: u64;
let mut r_113: Tstrata_types_Result_8357a778;
let mut r_114: Tstrata_types_Result_8357a778;
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd();
t_42 = k_std_map_get_a108ffd7_u(t_40, v_39.clone(), t_41);
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_45 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k8b8073d9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_43: Tstrata_types_Json;
let mut t_44: Tstrata_types_Result_bf59562b;
v_43 = __f0;
t_44 = k_strata_kernel_json_de_str_172dcb3a(v_43);
r_45 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_44)) };
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66();
t_49 = k_std_map_get_a108ffd7_u(t_47, v_39.clone(), t_48);
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_53 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k0a3896e0();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_50: Tstrata_types_Json;
let mut t_51: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_52: Tstrata_types_Result_d2fe202b;
v_50 = __f0;
t_51 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_52 = k_strata_kernel_json_de_option_67999e6b_u(t_51, v_50);
r_53 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_52)) };
}
_ => {
__nm_trap();
}
}
}
x_54 = r_53;
x_55 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd();
{ let __nm_s = x_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_62 = x_55;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_56: Tstrata_types_Result_bf59562b;
let mut r_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_56 = __f0.clone();
{ let __nm_s = v_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_61 = x_55;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Tstd_Tuple2_c93ae201;
v_58 = __f0;
t_59 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd();
t_60 = Tstd_Tuple2_c93ae201 { f_0: t_59, f_1: v_58 };
r_61 = { let mut __t = x_55; let __v = t_60; __nm_push("strata.substrate.json.de.product.PlatformRange", &mut __t, __v); __t };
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
x_63 = r_62;
{ let __nm_s = x_54.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_70 = x_63;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_64: Tstrata_types_Result_d2fe202b;
let mut r_69: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_64 = __f0.clone();
{ let __nm_s = v_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_69 = x_63;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Tstd_Tuple2_c93ae201;
v_66 = __f0;
t_67 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66();
t_68 = Tstd_Tuple2_c93ae201 { f_0: t_67, f_1: v_66 };
r_69 = { let mut __t = x_63; let __v = t_68; __nm_push("strata.substrate.json.de.product.PlatformRange", &mut __t, __v); __t };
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
x_71 = r_70;
t_72 = k_std_map_keys_8a6066dc(v_39);
t_73 = x_71;
t_75 = 0u64;
t_76 = (t_72.len() as u64);
'l_L_77: loop {
__nm_tick("strata.substrate.json.de.product.PlatformRange");
let mut t_74: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: u8;
let mut r_83: u8;
let mut r_89: Arc<Vec<Tstd_Tuple2_c93ae201>>;
if ((((t_75) >= (t_76)) as u8)) != 0 {
break 'l_L_77;
} else {
}
t_74 = t_72[__nm_ix(t_75)].clone();
t_78 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k1d097f66();
t_79 = __nm_seq(&*{t_74.clone()}, &*{t_78});
if (t_79) != 0 {
r_83 = 1u8;
} else {
let mut t_80: Arc<String>;
let mut t_81: u8;
let mut r_82: u8;
t_80 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k49deb5dd();
t_81 = __nm_seq(&*{t_74.clone()}, &*{t_80});
if (t_81) != 0 {
r_82 = 1u8;
} else {
r_82 = 0u8;
}
r_83 = r_82;
}
if (r_83) != 0 {
r_89 = t_73;
} else {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
let mut t_87: Arc<String>;
let mut t_88: Tstd_Tuple2_c93ae201;
t_84 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k617a3c49();
t_85 = __nm_cat(t_84, &*{t_74.clone()});
t_86 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k5ac238c9();
t_87 = __nm_cat(t_85, &*{t_86});
t_88 = Tstd_Tuple2_c93ae201 { f_0: t_74, f_1: t_87 };
r_89 = { let mut __t = t_73; let __v = t_88; __nm_push("strata.substrate.json.de.product.PlatformRange", &mut __t, __v); __t };
}
t_73 = r_89;
t_75 = (t_75).wrapping_add(1u64);
}
x_90 = t_73;
t_91 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k1c1aa048();
t_92 = t_91;
t_94 = 0u64;
t_95 = (x_90.len() as u64);
'l_L_96: loop {
__nm_tick("strata.substrate.json.de.product.PlatformRange");
let mut t_93: Tstd_Tuple2_c93ae201;
let mut r_100: Tstd_Option_28373926;
if ((((t_94) >= (t_95)) as u8)) != 0 {
break 'l_L_96;
} else {
}
t_93 = x_90[__nm_ix(t_94)].clone();
{ let __nm_s = t_92.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_100 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_93)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_97: Tstd_Tuple2_c93ae201;
let mut t_98: u8;
let mut r_99: Tstd_Option_28373926;
v_97 = __f0.clone();
t_98 = __nm_slt(&*{t_93.f_0.clone()}, &*{v_97.f_0});
if (t_98) != 0 {
r_99 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_93)) };
} else {
r_99 = t_92;
}
r_100 = r_99;
}
_ => {
__nm_trap();
}
}
}
t_92 = r_100;
t_94 = (t_94).wrapping_add(1u64);
}
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_102: Tstrata_types_Result_bf59562b;
let mut r_111: Tstrata_types_Result_8357a778;
{ let __nm_s = x_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_102 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_101: Tstrata_types_Result_bf59562b;
v_101 = __f0;
r_102 = v_101;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_102;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_103: Arc<String>;
let mut r_105: Tstrata_types_Result_d2fe202b;
let mut r_109: Tstrata_types_Result_8357a778;
v_103 = __f0;
{ let __nm_s = x_54;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_105 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_104: Tstrata_types_Result_d2fe202b;
v_104 = __f0;
r_105 = v_104;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_106: Tstd_Option_ac72a09a;
let mut t_107: Tstrata_substrate_product_PlatformRange;
v_106 = __f0;
t_107 = Tstrata_substrate_product_PlatformRange { f_0: v_103, f_1: v_106 };
r_109 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C0(t_107)) };
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_108: Arc<String>;
v_108 = __f0;
r_109 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_108)) };
}
_ => {
__nm_trap();
}
}
}
r_111 = r_109;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_110: Arc<String>;
v_110 = __f0;
r_111 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_110)) };
}
_ => {
__nm_trap();
}
}
}
r_113 = r_111;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_112: Tstd_Tuple2_c93ae201;
v_112 = __f0;
r_113 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_112.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_114 = r_113;
return r_114;
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174(mut a0: Tstrata_substrate_product_InstalledRecord) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut x_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Arc<Vec<Arc<String>>>;
let mut r_15: Arc<Vec<Arc<String>>>;
let mut x_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<String>;
let mut t_18: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut x_21: Arc<Vec<Arc<String>>>;
let mut r_27: Arc<Vec<Arc<String>>>;
let mut x_28: Arc<Vec<Arc<String>>>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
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
let mut v_11: Tstrata_substrate_product_PlatformRange;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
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
let mut v_22: u64;
let mut t_23: Arc<String>;
let mut t_24: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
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
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut x_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<String>;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut x_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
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
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut x_5: Arc<Vec<Arc<String>>>;
let mut r_11: Arc<Vec<Arc<String>>>;
let mut x_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<String>;
let mut t_14: Arc<String>;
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
let mut v_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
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

pub fn k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164();
}

fn k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<Vec<Arc<String>>>;
let mut t_6: Arc<Vec<Arc<String>>>;
let mut t_7: Arc<Vec<Arc<String>>>;
let mut t_8: Arc<Vec<Arc<String>>>;
let mut t_9: Arc<Vec<Arc<String>>>;
let mut t_10: Arc<Vec<Arc<String>>>;
let mut t_11: Arc<Vec<Arc<String>>>;
let mut t_12: Arc<Vec<Arc<String>>>;
let mut t_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<Vec<Arc<String>>>;
let mut t_15: Arc<Vec<Arc<String>>>;
let mut t_16: Arc<Vec<Arc<String>>>;
let mut t_17: Arc<Vec<Arc<String>>>;
let mut t_18: Arc<Vec<Arc<String>>>;
let mut t_19: Arc<Vec<Arc<String>>>;
let mut t_20: Arc<Vec<Arc<String>>>;
let mut t_21: Arc<Vec<Arc<String>>>;
let mut t_22: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("objects")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("roles")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("role-permissions")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("policies")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = Arc::new(String::from("queries")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = Arc::new(String::from("views")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = Arc::new(String::from("workflows")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = Arc::new(String::from("mail-templates")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = Arc::new(String::from("notice-templates")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = Arc::new(String::from("tokens")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = Arc::new(String::from("triggers")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = Arc::new(String::from("automations")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = Arc::new(String::from("operations")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = Arc::new(String::from("holds")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = Arc::new(String::from("separations")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = Arc::new(String::from("capabilities")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = Arc::new(String::from("settings")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = Arc::new(String::from("ledger-units")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = Arc::new(String::from("ledger-pools")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = Arc::new(String::from("ledger-limits")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = Arc::new(String::from("segments")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = Arc::new(String::from("event-kinds")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
return { let mut __t = t_22; let __v = Arc::new(String::from("ui")); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
}

pub fn k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164() -> Arc<Vec<Arc<String>>> { __nm_konst(17680875017426104687u64, "k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164", k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164__nm_init) }

pub fn k_strata_substrate_product_BUNDLE_MEMBERS_62efc325(mut a0: u8) -> Arc<Vec<Arc<String>>> {
return k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63();
}

fn k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63__nm_init() -> Arc<Vec<Arc<String>>> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<Vec<Arc<String>>>;
let mut t_2: Arc<Vec<Arc<String>>>;
let mut t_3: Arc<Vec<Arc<String>>>;
let mut t_4: Arc<Vec<Arc<String>>>;
t_0 = Arc::new(Vec::<Arc<String>>::new());
t_1 = { let mut __t = t_0; let __v = Arc::new(String::from("name")); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = Arc::new(String::from("version")); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = Arc::new(String::from("product")); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = Arc::new(String::from("platform")); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = Arc::new(String::from("content")); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
}

pub fn k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63() -> Arc<Vec<Arc<String>>> { __nm_konst(7070137561606020962u64, "k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63", k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63__nm_init) }

pub fn k_strata_substrate_product_BundleError_inv_c219b889(mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_0: Tstrata_substrate_product_BundleErrorKind;
t_0 = k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea();
return Tstrata_substrate_product_BundleError { f_0: t_0, f_1: a0 };
}

fn k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea__nm_init() -> Tstrata_substrate_product_BundleErrorKind {
return Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) };
}

pub fn k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea() -> Tstrata_substrate_product_BundleErrorKind { __nm_konst(16529950837168167844u64, "k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea", k_strata_substrate_product_BundleError_inv_c219b889_kf5cd99ea__nm_init) }

pub fn k_strata_substrate_product_InstalledRecord_0a21f865(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_bf59562b {
let mut t_0: Arc<String>;
t_0 = k_strata_substrate_json_str_product_Instal_1f7d1174(a0);
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C0(t_0)) };
}

pub fn k_strata_substrate_product_InstalledRecord_3a26176f_u(mut a0: Tstrata_types_TenantSchema, mut a1: Arc<String>) -> Tstd_Option_dd6e64c0 {
let mut t_0: Tstrata_types_Result_5f6c40d2;
let mut r_26: Tstd_Option_dd6e64c0;
t_0 = k_strata_kernel_model_ProductId_new_fad5771e(a1);
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
let mut v_1: Tstrata_types_ProductId;
let mut t_2: Tstd_Option_a250239d;
let mut r_24: Tstd_Option_dd6e64c0;
v_1 = __f0;
t_2 = k_strata_kernel_products_get_a404526c_u(a0, v_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_a250239d::C0 => {
r_24 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k3dc8a788();
}
__nm_Tstd_Option_a250239d::C1(__f0) => {
let mut v_3: Tstrata_types_InstalledProduct;
let mut t_4: Arc<String>;
let mut r_7: Tstd_Option_85a400cc;
let mut t_16: Arc<dyn Fn(Tstrata_types_EntityRef) -> Tstrata_substrate_product_OwnedEntity>;
let mut t_17: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>;
let mut t_18: u64;
let mut t_19: u64;
let mut r_22: Tstd_Option_dc91a3d8;
let mut t_23: Tstrata_substrate_product_InstalledRecord;
v_3 = __f0;
t_4 = v_3.f_0.f_0;
{ let __nm_s = v_3.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eecd993a::C0 => {
r_7 = k_strata_substrate_product_InstalledRecord_3a26176f_u_kde7aa481();
}
__nm_Tstd_Option_eecd993a::C1(__f0) => {
let mut v_5: Tstrata_types_PlatformCompat;
let mut t_6: Tstrata_substrate_product_PlatformRange;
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
let mut v_21: Tstrata_types_SchemaVersion;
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
let mut t_9: Tstrata_types_Json;
let mut r_15: Arc<String>;
t_9 = k_strata_kernel_json_types_EntityKind_855dc9bb(a0.f_0);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_12: Arc<String>;
v_12 = __f0;
r_15 = v_12;
}
_ => {
r_15 = k_strata_substrate_product_InstalledRecord_3a26176f_u_k2dcad60e();
}
}
}
return Tstrata_substrate_product_OwnedEntity { f_0: r_15, f_1: a0.f_1 };
}

pub fn k_strata_substrate_product_InstalledRecord_a063514f(mut a0: Tstrata_types_TenantSchema) -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> {
let mut t_0: Arc<Vec<Tstrata_types_InstalledProduct>>;
let mut t_1: Arc<Vec<Tstrata_substrate_product_InstalledRecord>>;
let mut t_2: Arc<Vec<Tstrata_substrate_product_InstalledRecord>>;
let mut t_4: u64;
let mut t_5: u64;
t_0 = k_strata_kernel_products_list_1dc62269(a0.clone());
t_1 = k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e();
t_2 = t_1;
t_4 = 0u64;
t_5 = (t_0.len() as u64);
'l_L_6: loop {
__nm_tick("strata.substrate.product.InstalledRecord.all");
let mut t_3: Tstrata_types_InstalledProduct;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Option_dd6e64c0;
let mut r_10: Arc<Vec<Tstrata_substrate_product_InstalledRecord>>;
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
let mut v_9: Tstrata_substrate_product_InstalledRecord;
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
let mut t_0: Tstrata_types_Result_815ecb07;
let mut t_1: Tstrata_types_Result_815ecb07;
let mut t_3: u64;
let mut t_4: u64;
let mut r_34: Tstrata_types_Result_d7f4570e;
t_0 = k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_3.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.product.InstalledRecord.to_kernel");
let mut t_2: Tstrata_substrate_product_OwnedEntity;
let mut r_13: Tstrata_types_Result_815ecb07;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_3[__nm_ix(t_3)].clone();
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_815ecb07::C0(__f0) => {
let mut v_6: Arc<Vec<Tstrata_types_EntityRef>>;
let mut t_7: Tstrata_types_Result_fbb5621c;
let mut r_11: Tstrata_types_Result_815ecb07;
v_6 = __f0;
t_7 = k_strata_substrate_product_OwnedEntity_ent_eacc170a(t_2);
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_fbb5621c::C0(__f0) => {
let mut v_8: Tstrata_types_EntityRef;
let mut t_9: Arc<Vec<Tstrata_types_EntityRef>>;
v_8 = __f0;
t_9 = { let mut __t = v_6; let __v = v_8; __nm_push("strata.substrate.product.InstalledRecord.to_kernel", &mut __t, __v); __t };
r_11 = Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C0(t_9)) };
}
__nm_Tstrata_types_Result_fbb5621c::C1(__f0) => {
let mut v_10: Arc<String>;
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
let mut v_12: Arc<String>;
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
let mut v_14: Arc<Vec<Tstrata_types_EntityRef>>;
let mut t_15: Tstrata_types_Result_5f6c40d2;
let mut r_32: Tstrata_types_Result_d7f4570e;
v_14 = __f0;
t_15 = k_strata_kernel_model_ProductId_new_fad5771e(a0.f_0.clone());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5f6c40d2::C0(__f0) => {
let mut v_16: Tstrata_types_ProductId;
let mut r_19: Tstd_Option_eecd993a;
let mut r_22: Tstd_Option_5fb31810;
let mut t_23: Tstrata_types_InstalledProduct;
v_16 = __f0;
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_85a400cc::C0 => {
r_19 = k_strata_substrate_product_InstalledRecord_b5b3db08_k0f84076c();
}
__nm_Tstd_Option_85a400cc::C1(__f0) => {
let mut v_17: Tstrata_substrate_product_PlatformRange;
let mut t_18: Tstrata_types_PlatformCompat;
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
let mut v_20: u64;
let mut t_21: Tstrata_types_SchemaVersion;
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
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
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
let mut v_33: Arc<String>;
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
let mut t_0: Arc<Vec<Tstrata_types_EntityRef>>;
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
let mut t_0: Arc<String>;
let mut t_1: u8;
let mut r_107: Tstrata_types_Result_fbb5621c;
t_0 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd315b667();
t_1 = __nm_seq(&*{a0.f_0.clone()}, &*{t_0});
if (t_1) != 0 {
let mut t_2: Tstrata_types_EntityKind;
let mut t_3: Tstrata_types_EntityRef;
t_2 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb49e6758();
t_3 = Tstrata_types_EntityRef { f_0: t_2, f_1: a0.f_1 };
r_107 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_3)) };
} else {
r_107 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o0(a0);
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

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o0(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut r_106: Tstrata_types_Result_fbb5621c;
let mut r_107: Tstrata_types_Result_fbb5621c;
t_4 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k609f33f7();
t_5 = __nm_seq(&*{a0.f_0.clone()}, &*{t_4});
if (t_5) != 0 {
let mut t_6: Tstrata_types_EntityKind;
let mut t_7: Tstrata_types_EntityRef;
t_6 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k74df1d99();
t_7 = Tstrata_types_EntityRef { f_0: t_6, f_1: a0.f_1 };
r_106 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_7)) };
} else {
r_106 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o1(a0);
}
r_107 = r_106;
return r_107;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o1(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut r_105: Tstrata_types_Result_fbb5621c;
let mut r_106: Tstrata_types_Result_fbb5621c;
t_8 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kce201ed3();
t_9 = __nm_seq(&*{a0.f_0.clone()}, &*{t_8});
if (t_9) != 0 {
let mut t_10: Tstrata_types_EntityKind;
let mut t_11: Tstrata_types_EntityRef;
t_10 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4f18db6d();
t_11 = Tstrata_types_EntityRef { f_0: t_10, f_1: a0.f_1 };
r_105 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_11)) };
} else {
r_105 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o2(a0);
}
r_106 = r_105;
return r_106;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o2(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_12: Arc<String>;
let mut t_13: u8;
let mut r_104: Tstrata_types_Result_fbb5621c;
let mut r_105: Tstrata_types_Result_fbb5621c;
t_12 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k22d2a79d();
t_13 = __nm_seq(&*{a0.f_0.clone()}, &*{t_12});
if (t_13) != 0 {
let mut t_14: Tstrata_types_EntityKind;
let mut t_15: Tstrata_types_EntityRef;
t_14 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kccf39d25();
t_15 = Tstrata_types_EntityRef { f_0: t_14, f_1: a0.f_1 };
r_104 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_15)) };
} else {
r_104 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o3(a0);
}
r_105 = r_104;
return r_105;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o3(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_16: Arc<String>;
let mut t_17: u8;
let mut r_103: Tstrata_types_Result_fbb5621c;
let mut r_104: Tstrata_types_Result_fbb5621c;
t_16 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5a560dce();
t_17 = __nm_seq(&*{a0.f_0.clone()}, &*{t_16});
if (t_17) != 0 {
let mut t_18: Tstrata_types_EntityKind;
let mut t_19: Tstrata_types_EntityRef;
t_18 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3eeed5b5();
t_19 = Tstrata_types_EntityRef { f_0: t_18, f_1: a0.f_1 };
r_103 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_19)) };
} else {
r_103 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o4(a0);
}
r_104 = r_103;
return r_104;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o4(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_20: Arc<String>;
let mut t_21: u8;
let mut r_102: Tstrata_types_Result_fbb5621c;
let mut r_103: Tstrata_types_Result_fbb5621c;
t_20 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kf334e054();
t_21 = __nm_seq(&*{a0.f_0.clone()}, &*{t_20});
if (t_21) != 0 {
let mut t_22: Tstrata_types_EntityKind;
let mut t_23: Tstrata_types_EntityRef;
t_22 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k00073665();
t_23 = Tstrata_types_EntityRef { f_0: t_22, f_1: a0.f_1 };
r_102 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_23)) };
} else {
let mut t_24: Arc<String>;
let mut t_25: u8;
let mut r_101: Tstrata_types_Result_fbb5621c;
t_24 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k298628a7();
t_25 = __nm_seq(&*{a0.f_0.clone()}, &*{t_24});
if (t_25) != 0 {
let mut t_26: Tstrata_types_EntityKind;
let mut t_27: Tstrata_types_EntityRef;
t_26 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ka4e8fb05();
t_27 = Tstrata_types_EntityRef { f_0: t_26, f_1: a0.f_1 };
r_101 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_27)) };
} else {
let mut t_28: Arc<String>;
let mut t_29: u8;
let mut r_100: Tstrata_types_Result_fbb5621c;
t_28 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kd9815dc6();
t_29 = __nm_seq(&*{a0.f_0.clone()}, &*{t_28});
if (t_29) != 0 {
let mut t_30: Tstrata_types_EntityKind;
let mut t_31: Tstrata_types_EntityRef;
t_30 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8f08e4ea();
t_31 = Tstrata_types_EntityRef { f_0: t_30, f_1: a0.f_1 };
r_100 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_31)) };
} else {
let mut t_32: Arc<String>;
let mut t_33: u8;
let mut r_99: Tstrata_types_Result_fbb5621c;
t_32 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k742d22a1();
t_33 = __nm_seq(&*{a0.f_0.clone()}, &*{t_32});
if (t_33) != 0 {
let mut t_34: Tstrata_types_EntityKind;
let mut t_35: Tstrata_types_EntityRef;
t_34 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k668cd59b();
t_35 = Tstrata_types_EntityRef { f_0: t_34, f_1: a0.f_1 };
r_99 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_35)) };
} else {
let mut t_36: Arc<String>;
let mut t_37: u8;
let mut r_98: Tstrata_types_Result_fbb5621c;
t_36 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k6f45a13e();
t_37 = __nm_seq(&*{a0.f_0.clone()}, &*{t_36});
if (t_37) != 0 {
let mut t_38: Tstrata_types_EntityKind;
let mut t_39: Tstrata_types_EntityRef;
t_38 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k07f46473();
t_39 = Tstrata_types_EntityRef { f_0: t_38, f_1: a0.f_1 };
r_98 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_39)) };
} else {
let mut t_40: Arc<String>;
let mut t_41: u8;
let mut r_97: Tstrata_types_Result_fbb5621c;
t_40 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kfe5e18ea();
t_41 = __nm_seq(&*{a0.f_0.clone()}, &*{t_40});
if (t_41) != 0 {
let mut t_42: Tstrata_types_EntityKind;
let mut t_43: Tstrata_types_EntityRef;
t_42 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kca3f6a17();
t_43 = Tstrata_types_EntityRef { f_0: t_42, f_1: a0.f_1 };
r_97 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_43)) };
} else {
let mut t_44: Arc<String>;
let mut t_45: u8;
let mut r_96: Tstrata_types_Result_fbb5621c;
t_44 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k45edc8b3();
t_45 = __nm_seq(&*{a0.f_0.clone()}, &*{t_44});
if (t_45) != 0 {
let mut t_46: Tstrata_types_EntityKind;
let mut t_47: Tstrata_types_EntityRef;
t_46 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k944fd7d8();
t_47 = Tstrata_types_EntityRef { f_0: t_46, f_1: a0.f_1 };
r_96 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_47)) };
} else {
let mut t_48: Arc<String>;
let mut t_49: u8;
let mut r_95: Tstrata_types_Result_fbb5621c;
t_48 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k8a40fcbf();
t_49 = __nm_seq(&*{a0.f_0.clone()}, &*{t_48});
if (t_49) != 0 {
let mut t_50: Tstrata_types_EntityKind;
let mut t_51: Tstrata_types_EntityRef;
t_50 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke1b8c3fd();
t_51 = Tstrata_types_EntityRef { f_0: t_50, f_1: a0.f_1 };
r_95 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_51)) };
} else {
let mut t_52: Arc<String>;
let mut t_53: u8;
let mut r_94: Tstrata_types_Result_fbb5621c;
t_52 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2857d925();
t_53 = __nm_seq(&*{a0.f_0.clone()}, &*{t_52});
if (t_53) != 0 {
let mut t_54: Tstrata_types_EntityKind;
let mut t_55: Tstrata_types_EntityRef;
t_54 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kab03063a();
t_55 = Tstrata_types_EntityRef { f_0: t_54, f_1: a0.f_1 };
r_94 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_55)) };
} else {
let mut t_56: Arc<String>;
let mut t_57: u8;
let mut r_93: Tstrata_types_Result_fbb5621c;
t_56 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kff60dfd4();
t_57 = __nm_seq(&*{a0.f_0.clone()}, &*{t_56});
if (t_57) != 0 {
let mut t_58: Tstrata_types_EntityKind;
let mut t_59: Tstrata_types_EntityRef;
t_58 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k7044795d();
t_59 = Tstrata_types_EntityRef { f_0: t_58, f_1: a0.f_1 };
r_93 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: u8;
let mut r_92: Tstrata_types_Result_fbb5621c;
t_60 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k3d690e1b();
t_61 = __nm_seq(&*{a0.f_0.clone()}, &*{t_60});
if (t_61) != 0 {
let mut t_62: Tstrata_types_EntityKind;
let mut t_63: Tstrata_types_EntityRef;
t_62 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k08818dc0();
t_63 = Tstrata_types_EntityRef { f_0: t_62, f_1: a0.f_1 };
r_92 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_63)) };
} else {
let mut t_64: Arc<String>;
let mut t_65: u8;
let mut r_91: Tstrata_types_Result_fbb5621c;
t_64 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1841f943();
t_65 = __nm_seq(&*{a0.f_0.clone()}, &*{t_64});
if (t_65) != 0 {
let mut t_66: Tstrata_types_EntityKind;
let mut t_67: Tstrata_types_EntityRef;
t_66 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_kb0a070e5();
t_67 = Tstrata_types_EntityRef { f_0: t_66, f_1: a0.f_1 };
r_91 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_67)) };
} else {
let mut t_68: Arc<String>;
let mut t_69: u8;
let mut r_90: Tstrata_types_Result_fbb5621c;
t_68 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k920d69d2();
t_69 = __nm_seq(&*{a0.f_0.clone()}, &*{t_68});
if (t_69) != 0 {
let mut t_70: Tstrata_types_EntityKind;
let mut t_71: Tstrata_types_EntityRef;
t_70 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k0f24affb();
t_71 = Tstrata_types_EntityRef { f_0: t_70, f_1: a0.f_1 };
r_90 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_71)) };
} else {
let mut t_72: Arc<String>;
let mut t_73: u8;
let mut r_89: Tstrata_types_Result_fbb5621c;
t_72 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k4a9fe59c();
t_73 = __nm_seq(&*{a0.f_0.clone()}, &*{t_72});
if (t_73) != 0 {
let mut t_74: Tstrata_types_EntityKind;
let mut t_75: Tstrata_types_EntityRef;
t_74 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k2752d3a7();
t_75 = Tstrata_types_EntityRef { f_0: t_74, f_1: a0.f_1 };
r_89 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_75)) };
} else {
let mut t_76: Arc<String>;
let mut t_77: u8;
let mut r_88: Tstrata_types_Result_fbb5621c;
t_76 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k5c928734();
t_77 = __nm_seq(&*{a0.f_0.clone()}, &*{t_76});
if (t_77) != 0 {
let mut t_78: Tstrata_types_EntityKind;
let mut t_79: Tstrata_types_EntityRef;
t_78 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke8b7f356();
t_79 = Tstrata_types_EntityRef { f_0: t_78, f_1: a0.f_1 };
r_88 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_79)) };
} else {
let mut t_80: Arc<String>;
let mut t_81: u8;
let mut r_87: Tstrata_types_Result_fbb5621c;
t_80 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_ke6d35520();
t_81 = __nm_seq(&*{a0.f_0.clone()}, &*{t_80});
if (t_81) != 0 {
let mut t_82: Tstrata_types_EntityKind;
let mut t_83: Tstrata_types_EntityRef;
t_82 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_k1ab14726();
t_83 = Tstrata_types_EntityRef { f_0: t_82, f_1: a0.f_1 };
r_87 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_83)) };
} else {
let mut t_84: Arc<String>;
let mut t_85: Arc<String>;
let mut t_86: Arc<String>;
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
return r_103;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488(mut a0: Arc<String>) -> Tstrata_types_Result_060ccec5 {
let mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_4: Tstrata_types_Result_9fb7268b;
let mut r_471: Tstrata_types_Result_060ccec5;
x_3 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_ProductBundle_f_3efa7488_l_0(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_4 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
let mut v_5: Tstrata_types_Json;
v_5 = __f0;
r_471 = k_strata_substrate_product_ProductBundle_f_3efa7488_o0(v_5, x_3);
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
let mut v_469: Arc<String>;
let mut t_470: Tstrata_substrate_product_BundleError;
v_469 = __f0;
t_470 = (&*(x_3))(v_469);
r_471 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_470)) };
}
_ => {
__nm_trap();
}
}
}
return r_471;
}

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k00579722__nm_init() -> Arc<String> {
return Arc::new(String::from(", which the bundle does not declare in roles"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k00579722() -> Arc<String> { __nm_konst(17315878310191852624u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k00579722", k_strata_substrate_product_ProductBundle_f_3efa7488_k00579722__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k019f3d05__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant bundle: "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k019f3d05() -> Arc<String> { __nm_konst(15884677352463979947u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k019f3d05", k_strata_substrate_product_ProductBundle_f_3efa7488_k019f3d05__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k0da8758d__nm_init() -> Arc<String> {
return Arc::new(String::from("notice-templates"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k0da8758d() -> Arc<String> { __nm_konst(8874375739589616285u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k0da8758d", k_strata_substrate_product_ProductBundle_f_3efa7488_k0da8758d__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k15a4bf6b__nm_init() -> Arc<String> {
return Arc::new(String::from("policies"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k15a4bf6b() -> Arc<String> { __nm_konst(11661010752632294963u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k15a4bf6b", k_strata_substrate_product_ProductBundle_f_3efa7488_k15a4bf6b__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9__nm_init() -> Tstrata_types_Result_eac5af0b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
return Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C0(t_0)) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9() -> Tstrata_types_Result_eac5af0b { __nm_konst(13181673003073510234u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9", k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k2237aa3b__nm_init() -> Arc<String> {
return Arc::new(String::from("content must be an object of sections"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k2237aa3b() -> Arc<String> { __nm_konst(17706252824896075484u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k2237aa3b", k_strata_substrate_product_ProductBundle_f_3efa7488_k2237aa3b__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k2498a18f__nm_init() -> Arc<String> {
return Arc::new(String::from("content"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k2498a18f() -> Arc<String> { __nm_konst(4599864432624289391u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k2498a18f", k_strata_substrate_product_ProductBundle_f_3efa7488_k2498a18f__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k24add0d2__nm_init() -> Arc<String> {
return Arc::new(String::from("product must be lower-case words joined by hyphens, not "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k24add0d2() -> Arc<String> { __nm_konst(7574494991558881682u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k24add0d2", k_strata_substrate_product_ProductBundle_f_3efa7488_k24add0d2__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k25b2faf9__nm_init() -> Arc<String> {
return Arc::new(String::from("content has the section "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k25b2faf9() -> Arc<String> { __nm_konst(2870866283406191772u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k25b2faf9", k_strata_substrate_product_ProductBundle_f_3efa7488_k25b2faf9__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e() -> Tstd_Option_ac72a09a { __nm_konst(2163102614072148647u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e", k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k2beefa70__nm_init() -> Arc<String> {
return Arc::new(String::from("ui"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k2beefa70() -> Arc<String> { __nm_konst(8724275453421698296u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k2beefa70", k_strata_substrate_product_ProductBundle_f_3efa7488_k2beefa70__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k3140c589__nm_init() -> Arc<String> {
return Arc::new(String::from("unknown member "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k3140c589() -> Arc<String> { __nm_konst(11112599723576161568u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k3140c589", k_strata_substrate_product_ProductBundle_f_3efa7488_k3140c589__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k37e61fa7__nm_init() -> Arc<String> {
return Arc::new(String::from("roles"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k37e61fa7() -> Arc<String> { __nm_konst(16324508242923348804u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k37e61fa7", k_strata_substrate_product_ProductBundle_f_3efa7488_k37e61fa7__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4795b04f__nm_init() -> Arc<String> {
return Arc::new(String::from("; a bundle has "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4795b04f() -> Arc<String> { __nm_konst(7724261727244586183u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k4795b04f", k_strata_substrate_product_ProductBundle_f_3efa7488_k4795b04f__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k47c275dd__nm_init() -> Arc<String> {
return Arc::new(String::from("views"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k47c275dd() -> Arc<String> { __nm_konst(5388527799863332451u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k47c275dd", k_strata_substrate_product_ProductBundle_f_3efa7488_k47c275dd__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4898906a__nm_init() -> Arc<String> {
return Arc::new(String::from("event-kinds"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4898906a() -> Arc<String> { __nm_konst(17609342489500091578u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k4898906a", k_strata_substrate_product_ProductBundle_f_3efa7488_k4898906a__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4898f64f__nm_init() -> Arc<String> {
return Arc::new(String::from("role-permissions gives permissions to "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4898f64f() -> Arc<String> { __nm_konst(17698579634686986156u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k4898f64f", k_strata_substrate_product_ProductBundle_f_3efa7488_k4898f64f__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4b394987__nm_init() -> Arc<String> {
return Arc::new(String::from("separations"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k4b394987() -> Arc<String> { __nm_konst(2348460956073446193u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k4b394987", k_strata_substrate_product_ProductBundle_f_3efa7488_k4b394987__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k55cfbd30__nm_init() -> Arc<String> {
return Arc::new(String::from("objects"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k55cfbd30() -> Arc<String> { __nm_konst(9605609176155202777u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k55cfbd30", k_strata_substrate_product_ProductBundle_f_3efa7488_k55cfbd30__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k5b902da3__nm_init() -> Arc<String> {
return Arc::new(String::from("queries"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k5b902da3() -> Arc<String> { __nm_konst(16850497823175205797u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k5b902da3", k_strata_substrate_product_ProductBundle_f_3efa7488_k5b902da3__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k777883d3__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k777883d3() -> Arc<String> { __nm_konst(10366161348948481205u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k777883d3", k_strata_substrate_product_ProductBundle_f_3efa7488_k777883d3__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k7bcd7c69__nm_init() -> Arc<String> {
return Arc::new(String::from("platform: "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k7bcd7c69() -> Arc<String> { __nm_konst(1798150973729154827u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k7bcd7c69", k_strata_substrate_product_ProductBundle_f_3efa7488_k7bcd7c69__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k81bf2d7f__nm_init() -> Arc<String> {
return Arc::new(String::from("mail-templates"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k81bf2d7f() -> Arc<String> { __nm_konst(3076283316665480840u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k81bf2d7f", k_strata_substrate_product_ProductBundle_f_3efa7488_k81bf2d7f__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k94e2a69a__nm_init() -> Arc<String> {
return Arc::new(String::from("the document must be an object"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k94e2a69a() -> Arc<String> { __nm_konst(11993547265462735815u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k94e2a69a", k_strata_substrate_product_ProductBundle_f_3efa7488_k94e2a69a__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7() -> Tstrata_types_Result_6525f067 { __nm_konst(1554385548362067462u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7", k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_ka273609f__nm_init() -> Tstd_Option_9106fc70 {
return Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_ka273609f() -> Tstd_Option_9106fc70 { __nm_konst(15612597085078492814u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_ka273609f", k_strata_substrate_product_ProductBundle_f_3efa7488_ka273609f__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_ka6755125__nm_init() -> Arc<String> {
return Arc::new(String::from("product"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_ka6755125() -> Arc<String> { __nm_konst(1066798280950712140u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_ka6755125", k_strata_substrate_product_ProductBundle_f_3efa7488_ka6755125__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kaea45b3a__nm_init() -> Arc<String> {
return Arc::new(String::from("holds"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kaea45b3a() -> Arc<String> { __nm_konst(16507475188210687069u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kaea45b3a", k_strata_substrate_product_ProductBundle_f_3efa7488_kaea45b3a__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kb32e1157__nm_init() -> Arc<String> {
return Arc::new(String::from("tokens"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kb32e1157() -> Arc<String> { __nm_konst(9354823653579467499u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kb32e1157", k_strata_substrate_product_ProductBundle_f_3efa7488_kb32e1157__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kba3d018f__nm_init() -> Arc<String> {
return Arc::new(String::from(", "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kba3d018f() -> Arc<String> { __nm_konst(2945383691486232933u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kba3d018f", k_strata_substrate_product_ProductBundle_f_3efa7488_kba3d018f__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kbbd6a039__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kbbd6a039() -> Arc<String> { __nm_konst(12827024220108915586u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kbbd6a039", k_strata_substrate_product_ProductBundle_f_3efa7488_kbbd6a039__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kbc47145c__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate: "));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kbc47145c() -> Arc<String> { __nm_konst(10203123591761653628u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kbc47145c", k_strata_substrate_product_ProductBundle_f_3efa7488_kbc47145c__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40__nm_init() -> Arc<String> {
return Arc::new(String::from(" must be a non-empty string"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40() -> Arc<String> { __nm_konst(4258597982008283184u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40", k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kc23eaeb0__nm_init() -> Arc<String> {
return Arc::new(String::from("version"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kc23eaeb0() -> Arc<String> { __nm_konst(14729478968096498886u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kc23eaeb0", k_strata_substrate_product_ProductBundle_f_3efa7488_kc23eaeb0__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kc9cb3e0c__nm_init() -> Arc<String> {
return Arc::new(String::from(", which is not a section of a bundle"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kc9cb3e0c() -> Arc<String> { __nm_konst(5934250086371015301u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kc9cb3e0c", k_strata_substrate_product_ProductBundle_f_3efa7488_kc9cb3e0c__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kcc9f9689__nm_init() -> Arc<String> {
return Arc::new(String::from("segments"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kcc9f9689() -> Arc<String> { __nm_konst(16177799571427439559u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kcc9f9689", k_strata_substrate_product_ProductBundle_f_3efa7488_kcc9f9689__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kd3b5447d__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kd3b5447d() -> Arc<String> { __nm_konst(12789152906864409069u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kd3b5447d", k_strata_substrate_product_ProductBundle_f_3efa7488_kd3b5447d__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kdbf4f5d4__nm_init() -> Arc<String> {
return Arc::new(String::from("template"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kdbf4f5d4() -> Arc<String> { __nm_konst(2009142170869529038u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kdbf4f5d4", k_strata_substrate_product_ProductBundle_f_3efa7488_kdbf4f5d4__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kdf7b030a__nm_init() -> Arc<String> {
return Arc::new(String::new());
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kdf7b030a() -> Arc<String> { __nm_konst(6727334293697292037u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kdf7b030a", k_strata_substrate_product_ProductBundle_f_3efa7488_kdf7b030a__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_ke330ca7a__nm_init() -> Arc<String> {
return Arc::new(String::from("platform"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_ke330ca7a() -> Arc<String> { __nm_konst(15293265550522750586u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_ke330ca7a", k_strata_substrate_product_ProductBundle_f_3efa7488_ke330ca7a__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kec255746__nm_init() -> Arc<String> {
return Arc::new(String::from("workflows"));
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kec255746() -> Arc<String> { __nm_konst(4937690926801376029u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kec255746", k_strata_substrate_product_ProductBundle_f_3efa7488_kec255746__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c__nm_init() -> Tstrata_types_Result_48c63e4b {
let mut t_0: Tstd_Option_85a400cc;
t_0 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) };
return Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C0(t_0)) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c() -> Tstrata_types_Result_48c63e4b { __nm_konst(9767700564400587549u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c", k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c__nm_init) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3__nm_init() -> Arc<Vec<Tstrata_substrate_product_Unbuilt>> {
return Arc::new(Vec::<Tstrata_substrate_product_Unbuilt>::new());
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3() -> Arc<Vec<Tstrata_substrate_product_Unbuilt>> { __nm_konst(11768837401080779406u64, "k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3", k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3__nm_init) }

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_0(mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
t_1 = k_strata_substrate_product_ProductBundle_f_3efa7488_k019f3d05();
t_2 = __nm_cat(t_1, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_2);
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_190(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_191(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_191(mut cp_193: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_192: Tstrata_types_Result_6525f067;
t_192 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_192, f_1: cp_193 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_21(mut cp_23: Tstd_Map_3e2222ea, mut cp_25: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut a0: Arc<String>) -> Tstrata_types_Result_9304903a {
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_24: Tstd_Option_3ee93bd4;
let mut r_57: Tstrata_types_Result_9304903a;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_24 = k_std_map_get_a108ffd7_u(t_22, cp_23, a0.clone());
{ let __nm_s = t_24;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Tstrata_substrate_product_BundleError;
t_26 = k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40();
t_27 = __nm_cat(a0, &*{t_26});
t_28 = (&*(cp_25))(t_27);
r_57 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C1(t_28)) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_29: Tstrata_types_Json;
let mut r_56: Tstrata_types_Result_9304903a;
v_29 = __f0;
{ let __nm_s = v_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_41: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: u8;
let mut r_47: Tstrata_types_Result_9304903a;
v_41 = __f0;
t_42 = k_strata_substrate_product_ProductBundle_f_3efa7488_kdf7b030a();
t_43 = __nm_seq(&*{v_41.clone()}, &*{t_42});
if (t_43) != 0 {
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Tstrata_substrate_product_BundleError;
t_44 = k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40();
t_45 = __nm_cat(a0, &*{t_44});
t_46 = (&*(cp_25))(t_45);
r_47 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C1(t_46)) };
} else {
r_47 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C0(v_41)) };
}
r_56 = r_47;
}
_ => {
let mut t_30: Arc<String>;
let mut t_31: Arc<String>;
let mut t_32: Tstrata_substrate_product_BundleError;
t_30 = k_strata_substrate_product_ProductBundle_f_3efa7488_kbe57be40();
t_31 = __nm_cat(a0, &*{t_30});
t_32 = (&*(cp_25))(t_31);
r_56 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C1(t_32)) };
}
}
}
r_57 = r_56;
}
_ => {
__nm_trap();
}
}
}
return r_57;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_217(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_218(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_218(mut cp_220: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_219: Tstrata_types_Result_6525f067;
t_219 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_219, f_1: cp_220 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_232(mut a0: Tstrata_types_TemplateId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_237(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_238(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_238(mut cp_240: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_239: Tstrata_types_Result_6525f067;
t_239 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_239, f_1: cp_240 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_242(mut a0: Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_247(mut a0: Tstrata_types_TemplateId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_252(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_253(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_253(mut cp_255: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_254: Tstrata_types_Result_6525f067;
t_254 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_254, f_1: cp_255 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_257(mut a0: Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_262(mut a0: Arc<String>) -> Arc<String> {
return a0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_267(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_268(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_268(mut cp_270: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_269: Tstrata_types_Result_6525f067;
t_269 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_269, f_1: cp_270 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_272(mut a0: Tstrata_types_TokenDecl) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_279(mut a0: Tstrata_types_HoldRuleId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_285(mut a0: Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_290(mut a0: Tstrata_types_SeparationId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_295(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_296(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_296(mut cp_298: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_297: Tstrata_types_Result_6525f067;
t_297 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_297, f_1: cp_298 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_300(mut a0: Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_322(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_323(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_323(mut cp_324: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_360: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_324.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_334: Tstd_Map_3e2222ea;
let mut t_335: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_336: Arc<String>;
let mut t_337: Tstd_Option_3ee93bd4;
let mut r_359: Tstd_Tuple2_df67bd7f;
v_334 = __f0.clone();
t_335 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_336 = k_strata_substrate_product_ProductBundle_f_3efa7488_kbbd6a039();
t_337 = k_std_map_get_a108ffd7_u(t_335, v_334, t_336);
{ let __nm_s = t_337;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_338: Tstrata_types_Result_6525f067;
t_338 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_359 = Tstd_Tuple2_df67bd7f { f_0: t_338, f_1: cp_324 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_339: Tstrata_types_Json;
let mut r_358: Tstd_Tuple2_df67bd7f;
v_339 = __f0;
{ let __nm_s = v_339;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_345: Arc<String>;
let mut t_346: Tstrata_types_Result_51e0da99;
let mut r_353: Tstd_Tuple2_df67bd7f;
v_345 = __f0;
t_346 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(v_345);
{ let __nm_s = t_346;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_348: Tstrata_types_Result_6525f067;
t_348 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_353 = Tstd_Tuple2_df67bd7f { f_0: t_348, f_1: cp_324 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_349: Arc<String>;
let mut t_350: Arc<String>;
let mut t_351: Arc<String>;
let mut t_352: Tstrata_types_Result_6525f067;
v_349 = __f0;
t_350 = k_strata_substrate_product_ProductBundle_f_3efa7488_kbc47145c();
t_351 = __nm_cat(t_350, &*{v_349});
t_352 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_351)) };
r_353 = Tstd_Tuple2_df67bd7f { f_0: t_352, f_1: cp_324 };
}
_ => {
__nm_trap();
}
}
}
r_358 = r_353;
}
_ => {
let mut t_340: Tstrata_types_Result_6525f067;
t_340 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_358 = Tstd_Tuple2_df67bd7f { f_0: t_340, f_1: cp_324 };
}
}
}
r_359 = r_358;
}
_ => {
__nm_trap();
}
}
}
r_360 = r_359;
}
_ => {
let mut t_325: Tstrata_types_Result_6525f067;
t_325 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_360 = Tstd_Tuple2_df67bd7f { f_0: t_325, f_1: cp_324 };
}
}
}
return r_360;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_370(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_371(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_371(mut cp_373: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_372: Tstrata_types_Result_6525f067;
t_372 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_372, f_1: cp_373 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o0(mut v_5: Tstrata_types_Json, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut r_468: Tstrata_types_Result_060ccec5;
let mut r_471: Tstrata_types_Result_060ccec5;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_20: Tstd_Map_3e2222ea;
v_20 = __f0;
r_468 = k_strata_substrate_product_ProductBundle_f_3efa7488_o1(v_20, x_3);
}
_ => {
let mut t_6: Arc<String>;
let mut t_7: Tstrata_substrate_product_BundleError;
t_6 = k_strata_substrate_product_ProductBundle_f_3efa7488_k94e2a69a();
t_7 = (&*(x_3))(t_6);
r_468 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_7)) };
}
}
}
r_471 = r_468;
return r_471;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o1(mut v_20: Tstd_Map_3e2222ea, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut x_58: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>;
let mut t_59: Arc<Vec<Arc<String>>>;
let mut t_60: Tstd_Option_ac72a09a;
let mut t_61: Tstd_Option_ac72a09a;
let mut t_63: u64;
let mut t_64: u64;
let mut r_467: Tstrata_types_Result_060ccec5;
let mut r_468: Tstrata_types_Result_060ccec5;
x_58 = { let __c0 = v_20.clone(); let __c1 = x_3.clone(); (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_9304903a { k_strata_substrate_product_ProductBundle_f_3efa7488_l_21(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>) };
t_59 = k_std_map_keys_8a6066dc(v_20.clone());
t_60 = k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e();
t_61 = t_60;
t_63 = 0u64;
t_64 = (t_59.len() as u64);
'l_L_65: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_62: Arc<String>;
let mut r_75: Tstd_Option_ac72a09a;
if ((((t_63) >= (t_64)) as u8)) != 0 {
break 'l_L_65;
} else {
}
t_62 = t_59[__nm_ix(t_63)].clone();
{ let __nm_s = t_61.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_75 = k_strata_substrate_product_ProductBundle_f_3efa7488_o2(t_62, t_61);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_75 = t_61;
}
_ => {
__nm_trap();
}
}
}
t_61 = r_75;
t_63 = (t_63).wrapping_add(1u64);
}
{ let __nm_s = t_61;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_467 = k_strata_substrate_product_ProductBundle_f_3efa7488_o3(x_58, v_20, x_3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_445: Arc<String>;
v_445 = __f0;
r_467 = k_strata_substrate_product_ProductBundle_f_3efa7488_o23(v_445, x_3);
}
_ => {
__nm_trap();
}
}
}
r_468 = r_467;
return r_468;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o10(mut v_146: Tstrata_types_Json, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut r_435: Tstrata_types_Result_060ccec5;
let mut r_436: Tstrata_types_Result_060ccec5;
{ let __nm_s = v_146;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_161: Tstd_Map_3e2222ea;
v_161 = __f0;
r_435 = k_strata_substrate_product_ProductBundle_f_3efa7488_o11(v_161, v_78, v_81, v_116, v_137, x_3);
}
_ => {
let mut t_147: Arc<String>;
let mut t_148: Tstrata_substrate_product_BundleError;
t_147 = k_strata_substrate_product_ProductBundle_f_3efa7488_k2237aa3b();
t_148 = (&*(x_3))(t_147);
r_435 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_148)) };
}
}
}
r_436 = r_435;
return r_436;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o11(mut v_161: Tstd_Map_3e2222ea, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_162: Arc<Vec<Arc<String>>>;
let mut t_163: Tstd_Option_ac72a09a;
let mut t_164: Tstd_Option_ac72a09a;
let mut t_166: u64;
let mut t_167: u64;
let mut r_434: Tstrata_types_Result_060ccec5;
let mut r_435: Tstrata_types_Result_060ccec5;
t_162 = k_std_map_keys_8a6066dc(v_161.clone());
t_163 = k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e();
t_164 = t_163;
t_166 = 0u64;
t_167 = (t_162.len() as u64);
'l_L_168: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_165: Arc<String>;
let mut r_178: Tstd_Option_ac72a09a;
if ((((t_166) >= (t_167)) as u8)) != 0 {
break 'l_L_168;
} else {
}
t_165 = t_162[__nm_ix(t_166)].clone();
{ let __nm_s = t_164.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_178 = k_strata_substrate_product_ProductBundle_f_3efa7488_o12(t_165, t_164);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_178 = t_164;
}
_ => {
__nm_trap();
}
}
}
t_164 = r_178;
t_166 = (t_166).wrapping_add(1u64);
}
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_434 = k_strata_substrate_product_ProductBundle_f_3efa7488_o13(v_161, v_78, v_81, v_116, v_137, x_3);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_427: Arc<String>;
let mut t_428: Arc<String>;
let mut t_429: Arc<String>;
let mut t_430: Arc<String>;
let mut t_431: Arc<String>;
let mut t_432: Arc<String>;
let mut t_433: Tstrata_substrate_product_BundleError;
v_427 = __f0;
t_428 = k_strata_substrate_product_ProductBundle_f_3efa7488_k25b2faf9();
t_429 = k_strata_kernel_debug_str_366768f8(v_427);
t_430 = __nm_cat(t_428, &*{t_429});
t_431 = k_strata_substrate_product_ProductBundle_f_3efa7488_kc9cb3e0c();
t_432 = __nm_cat(t_430, &*{t_431});
t_433 = (&*(x_3))(t_432);
r_434 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_433)) };
}
_ => {
__nm_trap();
}
}
}
r_435 = r_434;
return r_435;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o12(mut t_165: Arc<String>, mut t_164: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_169: Arc<Vec<Arc<String>>>;
let mut t_170: u8;
let mut t_172: u64;
let mut t_173: u64;
let mut r_176: Tstd_Option_ac72a09a;
let mut r_178: Tstd_Option_ac72a09a;
t_169 = k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89(0u8);
t_170 = 0u8;
t_172 = 0u64;
t_173 = (t_169.len() as u64);
'l_L_174: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_171: Arc<String>;
let mut t_175: u8;
if ((((t_172) >= (t_173)) as u8)) != 0 {
break 'l_L_174;
} else {
}
t_171 = t_169[__nm_ix(t_172)].clone();
t_175 = __nm_seq(&*{t_171}, &*{t_165.clone()});
t_170 = ((t_170) | (t_175));
t_172 = (t_172).wrapping_add(1u64);
}
if (t_170) != 0 {
r_176 = t_164;
} else {
r_176 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_165)) };
}
r_178 = r_176;
return r_178;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o13(mut v_161: Tstd_Map_3e2222ea, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_179: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b458f903>;
let mut t_180: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_181: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>;
let mut t_182: Arc<String>;
let mut t_183: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_184: Tstd_Tuple2_9db3c99f;
let mut r_426: Tstrata_types_Result_060ccec5;
let mut r_434: Tstrata_types_Result_060ccec5;
t_179 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b458f903 { k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b458f903>) };
t_180 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_181 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_e536e12a { k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>) };
t_182 = k_strata_substrate_product_ProductBundle_f_3efa7488_k55cfbd30();
t_183 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__6b3d4d6b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_184 = k_strata_substrate_product_parse_map_ae7dd33d_u(t_179, t_180, t_181, v_161, t_182, t_183);
{ let __nm_s = t_184.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6816c1b3::C0(__f0) => {
let mut v_185: Tstd_Map_8000f1a8;
v_185 = __f0.clone();
r_426 = k_strata_substrate_product_ProductBundle_f_3efa7488_o14(t_184, v_78, v_81, v_116, v_137, v_185, x_3);
}
__nm_Tstrata_types_Result_6816c1b3::C1(__f0) => {
let mut v_425: Tstrata_substrate_product_BundleError;
v_425 = __f0.clone();
r_426 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_425)) };
}
_ => {
__nm_trap();
}
}
}
r_434 = r_426;
return r_434;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o14(mut t_184: Tstd_Tuple2_9db3c99f, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_186: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>;
let mut t_187: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_188: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>;
let mut t_189: Arc<String>;
let mut t_194: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_195: Tstd_Tuple2_33874c05;
let mut r_424: Tstrata_types_Result_060ccec5;
let mut r_426: Tstrata_types_Result_060ccec5;
t_186 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_165047e6 { k_strata_kernel_json_de_types_RoleId_69fd356f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>) };
t_187 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_188 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_02d8adfa { k_strata_kernel_json_de_types_RoleDef_278fae36(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>) };
t_189 = k_strata_substrate_product_ProductBundle_f_3efa7488_k37e61fa7();
t_194 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_190(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_195 = k_strata_substrate_product_parse_map_00411a99_u(t_186, t_187, t_188, t_184.f_1, t_189, t_194);
{ let __nm_s = t_195.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_64a2a18d::C0(__f0) => {
let mut v_196: Tstd_Map_d57eb5a3;
v_196 = __f0.clone();
r_424 = k_strata_substrate_product_ProductBundle_f_3efa7488_o15(t_195, v_196, v_78, v_81, v_116, v_137, v_185, x_3);
}
__nm_Tstrata_types_Result_64a2a18d::C1(__f0) => {
let mut v_423: Tstrata_substrate_product_BundleError;
v_423 = __f0.clone();
r_424 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_423)) };
}
_ => {
__nm_trap();
}
}
}
r_426 = r_424;
return r_426;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o15(mut t_195: Tstd_Tuple2_33874c05, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_197: Tstd_Tuple2_93285e6e;
let mut r_422: Tstrata_types_Result_060ccec5;
let mut r_424: Tstrata_types_Result_060ccec5;
t_197 = k_strata_substrate_product_parse_role_perm_4996b9de(t_195.f_1);
{ let __nm_s = t_197.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_d629980e::C0(__f0) => {
let mut v_198: Tstd_Map_31574068;
v_198 = __f0.clone();
r_422 = k_strata_substrate_product_ProductBundle_f_3efa7488_o16(t_197, v_198, v_196, v_78, v_81, v_116, v_137, v_185, x_3);
}
__nm_Tstrata_types_Result_d629980e::C1(__f0) => {
let mut v_421: Tstrata_substrate_product_BundleError;
v_421 = __f0.clone();
r_422 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_421)) };
}
_ => {
__nm_trap();
}
}
}
r_424 = r_422;
return r_424;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o16(mut t_197: Tstd_Tuple2_93285e6e, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_199: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5d158359>;
let mut t_200: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_201: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>;
let mut t_202: Arc<String>;
let mut t_203: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_204: Tstd_Tuple2_6c0f117f;
let mut r_420: Tstrata_types_Result_060ccec5;
let mut r_422: Tstrata_types_Result_060ccec5;
t_199 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5d158359 { k_strata_kernel_json_de_types_PolicyId_b286ac58(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5d158359>) };
t_200 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_201 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cb6346e9 { k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>) };
t_202 = k_strata_substrate_product_ProductBundle_f_3efa7488_k15a4bf6b();
t_203 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__ad0ccc06(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_204 = k_strata_substrate_product_parse_map_7a6d4389_u(t_199, t_200, t_201, t_197.f_1, t_202, t_203);
{ let __nm_s = t_204.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8686fe9c::C0(__f0) => {
let mut v_205: Tstd_Map_c09b7cca;
v_205 = __f0.clone();
r_420 = k_strata_substrate_product_ProductBundle_f_3efa7488_o17(t_204, v_198, v_196, v_78, v_81, v_116, v_137, v_185, v_205, x_3);
}
__nm_Tstrata_types_Result_8686fe9c::C1(__f0) => {
let mut v_419: Tstrata_substrate_product_BundleError;
v_419 = __f0.clone();
r_420 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_419)) };
}
_ => {
__nm_trap();
}
}
}
r_422 = r_420;
return r_422;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o17(mut t_204: Tstd_Tuple2_6c0f117f, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut v_205: Tstd_Map_c09b7cca, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_206: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1a60211b>;
let mut t_207: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_208: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>;
let mut t_209: Arc<String>;
let mut t_210: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_211: Tstd_Tuple2_f348a204;
let mut r_418: Tstrata_types_Result_060ccec5;
let mut r_420: Tstrata_types_Result_060ccec5;
t_206 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_1a60211b { k_strata_kernel_json_de_types_QueryId_d198f5ba(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1a60211b>) };
t_207 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_208 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ff7d1914 { k_strata_kernel_json_de_types_QueryDef_263b3b8e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>) };
t_209 = k_strata_substrate_product_ProductBundle_f_3efa7488_k5b902da3();
t_210 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__a0398e8e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_211 = k_strata_substrate_product_parse_map_b93eaa0e_u(t_206, t_207, t_208, t_204.f_1, t_209, t_210);
{ let __nm_s = t_211.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fa2f71ab::C0(__f0) => {
let mut v_212: Tstd_Map_83000ed9;
v_212 = __f0.clone();
r_418 = k_strata_substrate_product_ProductBundle_f_3efa7488_o18(t_211, v_198, v_196, v_78, v_81, v_116, v_137, v_185, v_205, v_212, x_3);
}
__nm_Tstrata_types_Result_fa2f71ab::C1(__f0) => {
let mut v_417: Tstrata_substrate_product_BundleError;
v_417 = __f0.clone();
r_418 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_417)) };
}
_ => {
__nm_trap();
}
}
}
r_420 = r_418;
return r_420;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o18(mut t_211: Tstd_Tuple2_f348a204, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut v_205: Tstd_Map_c09b7cca, mut v_212: Tstd_Map_83000ed9, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_213: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8e211b41>;
let mut t_214: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_215: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>;
let mut t_216: Arc<String>;
let mut t_221: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_222: Tstd_Tuple2_0b505f21;
let mut r_416: Tstrata_types_Result_060ccec5;
let mut r_418: Tstrata_types_Result_060ccec5;
t_213 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_8e211b41 { k_strata_kernel_json_de_types_ViewId_13e3fb26(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8e211b41>) };
t_214 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_215 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cc5ebdc6 { k_strata_kernel_json_de_types_ViewDef_57ac0040(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>) };
t_216 = k_strata_substrate_product_ProductBundle_f_3efa7488_k47c275dd();
t_221 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_217(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_222 = k_strata_substrate_product_parse_map_1fe2ec6a_u(t_213, t_214, t_215, t_211.f_1, t_216, t_221);
{ let __nm_s = t_222.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1af50578::C0(__f0) => {
let mut v_223: Tstd_Map_2cf67cf9;
v_223 = __f0.clone();
r_416 = k_strata_substrate_product_ProductBundle_f_3efa7488_o19(t_222, v_198, v_196, v_78, v_81, v_116, v_137, v_185, v_205, v_212, v_223, x_3);
}
__nm_Tstrata_types_Result_1af50578::C1(__f0) => {
let mut v_415: Tstrata_substrate_product_BundleError;
v_415 = __f0.clone();
r_416 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_415)) };
}
_ => {
__nm_trap();
}
}
}
r_418 = r_416;
return r_418;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o19(mut t_222: Tstd_Tuple2_0b505f21, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut v_205: Tstd_Map_c09b7cca, mut v_212: Tstd_Map_83000ed9, mut v_223: Tstd_Map_2cf67cf9, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_224: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>;
let mut t_225: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_226: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>;
let mut t_227: Arc<String>;
let mut t_228: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_229: Tstd_Tuple2_8b11824a;
let mut r_414: Tstrata_types_Result_060ccec5;
let mut r_416: Tstrata_types_Result_060ccec5;
t_224 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d86628b4 { k_strata_kernel_json_de_types_WorkflowId_4cd8060c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>) };
t_225 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_226 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6d293c10 { k_strata_kernel_json_de_types_WorkflowDef_60dd6810(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>) };
t_227 = k_strata_substrate_product_ProductBundle_f_3efa7488_kec255746();
t_228 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__5201220b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_229 = k_strata_substrate_product_parse_map_12b0c934_u(t_224, t_225, t_226, t_222.f_1, t_227, t_228);
{ let __nm_s = t_229.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_689205c2::C0(__f0) => {
let mut v_230: Tstd_Map_c971934e;
v_230 = __f0.clone();
r_414 = k_strata_substrate_product_ProductBundle_f_3efa7488_o20(t_229, v_198, v_196, v_78, v_81, v_116, v_137, v_185, v_205, v_212, v_223, v_230, x_3);
}
__nm_Tstrata_types_Result_689205c2::C1(__f0) => {
let mut v_413: Tstrata_substrate_product_BundleError;
v_413 = __f0.clone();
r_414 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_413)) };
}
_ => {
__nm_trap();
}
}
}
r_416 = r_414;
return r_416;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o2(mut t_62: Arc<String>, mut t_61: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_66: Arc<Vec<Arc<String>>>;
let mut t_67: u8;
let mut t_69: u64;
let mut t_70: u64;
let mut r_73: Tstd_Option_ac72a09a;
let mut r_75: Tstd_Option_ac72a09a;
t_66 = k_strata_substrate_product_BUNDLE_MEMBERS_62efc325(0u8);
t_67 = 0u8;
t_69 = 0u64;
t_70 = (t_66.len() as u64);
'l_L_71: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_68: Arc<String>;
let mut t_72: u8;
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = t_66[__nm_ix(t_69)].clone();
t_72 = __nm_seq(&*{t_68}, &*{t_62.clone()});
t_67 = ((t_67) | (t_72));
t_69 = (t_69).wrapping_add(1u64);
}
if (t_67) != 0 {
r_73 = t_61;
} else {
r_73 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_62)) };
}
r_75 = r_73;
return r_75;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o20(mut t_229: Tstd_Tuple2_8b11824a, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut v_205: Tstd_Map_c09b7cca, mut v_212: Tstd_Map_83000ed9, mut v_223: Tstd_Map_2cf67cf9, mut v_230: Tstd_Map_c971934e, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_231: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut t_233: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>;
let mut t_234: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9>;
let mut t_235: Arc<String>;
let mut t_236: Arc<String>;
let mut t_241: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_243: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId>;
let mut t_244: Tstd_Tuple2_53688c0a;
let mut r_412: Tstrata_types_Result_060ccec5;
let mut r_414: Tstrata_types_Result_060ccec5;
t_231 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_233 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_232(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>) };
t_234 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_acf0c4f9 { k_strata_kernel_json_de_types_MailTemplate_015826c3(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9>) };
t_235 = k_strata_substrate_product_ProductBundle_f_3efa7488_k81bf2d7f();
t_236 = k_strata_substrate_product_ProductBundle_f_3efa7488_kdbf4f5d4();
t_241 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_237(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_243 = { (Arc::new(move |_a0: Tstrata_types_MailTemplateDecl| -> Tstrata_types_TemplateId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_242(_a0) }) as Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId>) };
t_244 = k_strata_substrate_product_parse_list_9134bfda_u(t_231, t_233, t_234, t_229.f_1, t_235, t_236, t_241, t_243);
{ let __nm_s = t_244.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ba13e324::C0(__f0) => {
let mut v_245: Tstd_Map_89c59361;
v_245 = __f0.clone();
r_412 = k_strata_substrate_product_ProductBundle_f_3efa7488_o21(t_244, v_198, v_196, v_78, v_81, v_116, v_137, v_185, v_205, v_212, v_223, v_230, v_245, x_3);
}
__nm_Tstrata_types_Result_ba13e324::C1(__f0) => {
let mut v_411: Tstrata_substrate_product_BundleError;
v_411 = __f0.clone();
r_412 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_411)) };
}
_ => {
__nm_trap();
}
}
}
r_414 = r_412;
return r_414;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o21(mut t_244: Tstd_Tuple2_53688c0a, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut v_205: Tstd_Map_c09b7cca, mut v_212: Tstd_Map_83000ed9, mut v_223: Tstd_Map_2cf67cf9, mut v_230: Tstd_Map_c971934e, mut v_245: Tstd_Map_89c59361, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_246: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut t_248: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>;
let mut t_249: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b161a16>;
let mut t_250: Arc<String>;
let mut t_251: Arc<String>;
let mut t_256: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_258: Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId>;
let mut t_259: Tstd_Tuple2_daa077fa;
let mut r_410: Tstrata_types_Result_060ccec5;
let mut r_412: Tstrata_types_Result_060ccec5;
t_246 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_248 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_247(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>) };
t_249 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6b161a16 { k_strata_kernel_json_de_types_NoticeTempla_429b04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b161a16>) };
t_250 = k_strata_substrate_product_ProductBundle_f_3efa7488_k0da8758d();
t_251 = k_strata_substrate_product_ProductBundle_f_3efa7488_kdbf4f5d4();
t_256 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_252(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_258 = { (Arc::new(move |_a0: Tstrata_types_NoticeTemplateDecl| -> Tstrata_types_TemplateId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_257(_a0) }) as Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId>) };
t_259 = k_strata_substrate_product_parse_list_03a31595_u(t_246, t_248, t_249, t_244.f_1, t_250, t_251, t_256, t_258);
{ let __nm_s = t_259.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f397ee50::C0(__f0) => {
let mut v_260: Tstd_Map_6067714f;
v_260 = __f0.clone();
r_410 = k_strata_substrate_product_ProductBundle_f_3efa7488_o22(t_259, v_198, v_196, v_78, v_81, v_116, v_137, v_185, v_205, v_212, v_223, v_230, v_245, v_260, x_3);
}
__nm_Tstrata_types_Result_f397ee50::C1(__f0) => {
let mut v_409: Tstrata_substrate_product_BundleError;
v_409 = __f0.clone();
r_410 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_409)) };
}
_ => {
__nm_trap();
}
}
}
r_412 = r_410;
return r_412;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o22(mut t_259: Tstd_Tuple2_daa077fa, mut v_198: Tstd_Map_31574068, mut v_196: Tstd_Map_d57eb5a3, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc, mut v_185: Tstd_Map_8000f1a8, mut v_205: Tstd_Map_c09b7cca, mut v_212: Tstd_Map_83000ed9, mut v_223: Tstd_Map_2cf67cf9, mut v_230: Tstd_Map_c971934e, mut v_245: Tstd_Map_89c59361, mut v_260: Tstd_Map_6067714f, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_261: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_263: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_264: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_94a80fa1>;
let mut t_265: Arc<String>;
let mut t_266: Arc<String>;
let mut t_271: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_273: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Arc<String>>;
let mut t_274: Tstd_Tuple2_6e974609;
let mut r_408: Tstrata_types_Result_060ccec5;
let mut r_410: Tstrata_types_Result_060ccec5;
t_261 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_263 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_262(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_264 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_94a80fa1 { k_strata_kernel_json_de_types_TokenDecl_e67da848(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_94a80fa1>) };
t_265 = k_strata_substrate_product_ProductBundle_f_3efa7488_kb32e1157();
t_266 = k_strata_substrate_product_ProductBundle_f_3efa7488_kd3b5447d();
t_271 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_267(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_273 = { (Arc::new(move |_a0: Tstrata_types_TokenDecl| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_272(_a0) }) as Arc<dyn Fn(Tstrata_types_TokenDecl) -> Arc<String>>) };
t_274 = k_strata_substrate_product_parse_list_78c795db_u(t_261, t_263, t_264, t_259.f_1, t_265, t_266, t_271, t_273);
{ let __nm_s = t_274.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_527b125c::C0(__f0) => {
let mut v_275: Tstd_Map_19a9c94d;
let mut t_276: Tstd_Tuple2_b3fa7ce5;
let mut r_406: Tstrata_types_Result_060ccec5;
v_275 = __f0;
t_276 = k_strata_substrate_product_read_definition_2514aace(t_274.f_1);
{ let __nm_s = t_276.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5ab8bf58::C0(__f0) => {
let mut v_277: Tstd_Tuple3_e1a1c51f;
let mut t_278: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>;
let mut t_280: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<String>>;
let mut t_281: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4b667a77>;
let mut t_282: Arc<String>;
let mut t_283: Arc<String>;
let mut t_284: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_286: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId>;
let mut t_287: Tstd_Tuple2_3e28698a;
let mut r_404: Tstrata_types_Result_060ccec5;
v_277 = __f0;
t_278 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
t_280 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_279(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<String>>) };
t_281 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4b667a77 { k_strata_kernel_json_de_types_HoldRule_24b0f16b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4b667a77>) };
t_282 = k_strata_substrate_product_ProductBundle_f_3efa7488_kaea45b3a();
t_283 = k_strata_substrate_product_ProductBundle_f_3efa7488_k777883d3();
t_284 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__8f6a53bf(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_286 = { (Arc::new(move |_a0: Tstrata_types_HoldRule| -> Tstrata_types_HoldRuleId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_285(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId>) };
t_287 = k_strata_substrate_product_parse_list_8f85c32c_u(t_278, t_280, t_281, t_276.f_1, t_282, t_283, t_284, t_286);
{ let __nm_s = t_287.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3fcc7b6::C0(__f0) => {
let mut v_288: Tstd_Map_b34b1416;
let mut t_289: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>;
let mut t_291: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<String>>;
let mut t_292: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e>;
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_299: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_301: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId>;
let mut t_302: Tstd_Tuple2_b488f046;
let mut r_402: Tstrata_types_Result_060ccec5;
v_288 = __f0;
t_289 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_291 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_290(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<String>>) };
t_292 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b1c04f2e { k_strata_kernel_json_de_types_SeparationDe_7eddec05(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e>) };
t_293 = k_strata_substrate_product_ProductBundle_f_3efa7488_k4b394987();
t_294 = k_strata_substrate_product_ProductBundle_f_3efa7488_k777883d3();
t_299 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_295(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_301 = { (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> Tstrata_types_SeparationId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_300(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId>) };
t_302 = k_strata_substrate_product_parse_list_5a015007_u(t_289, t_291, t_292, t_287.f_1, t_293, t_294, t_299, t_301);
{ let __nm_s = t_302.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68f31d50::C0(__f0) => {
let mut v_303: Tstd_Map_f76c967d;
let mut t_304: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_305: Tstd_Option_9106fc70;
let mut t_306: Tstd_Option_9106fc70;
let mut t_308: u64;
let mut t_309: u64;
let mut r_400: Tstrata_types_Result_060ccec5;
v_303 = __f0;
t_304 = k_std_map_keys_18de5494(v_198.clone());
t_305 = k_strata_substrate_product_ProductBundle_f_3efa7488_ka273609f();
t_306 = t_305;
t_308 = 0u64;
t_309 = (t_304.len() as u64);
'l_L_310: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_307: Tstrata_types_RoleId;
let mut r_315: Tstd_Option_9106fc70;
if ((((t_308) >= (t_309)) as u8)) != 0 {
break 'l_L_310;
} else {
}
t_307 = t_304[__nm_ix(t_308)].clone();
{ let __nm_s = t_306.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
let mut t_311: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_312: u8;
let mut r_313: Tstd_Option_9106fc70;
t_311 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_312 = k_std_map_has_17017063_u(t_311, v_196.clone(), t_307.clone());
if (t_312) != 0 {
r_313 = t_306;
} else {
r_313 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C1(t_307)) };
}
r_315 = r_313;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
r_315 = t_306;
}
_ => {
__nm_trap();
}
}
}
t_306 = r_315;
t_308 = (t_308).wrapping_add(1u64);
}
{ let __nm_s = t_306;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
let mut t_316: Tstd_Tuple2_0c066ac6;
let mut r_393: Tstrata_types_Result_060ccec5;
t_316 = k_strata_substrate_product_read_declaratio_8a186d91(t_302.f_1);
{ let __nm_s = t_316.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a5070a23::C0(__f0) => {
let mut v_317: Tstd_Tuple5_1bae76c9;
let mut t_318: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5974e53d>;
let mut t_319: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>;
let mut t_320: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>;
let mut t_321: Arc<String>;
let mut t_361: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_362: Tstd_Tuple2_befa5c50;
let mut r_391: Tstrata_types_Result_060ccec5;
v_317 = __f0;
t_318 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5974e53d { k_strata_kernel_json_de_types_SegmentKey_bdeaaf31(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5974e53d>) };
t_319 = { (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering> { k_strata_types_SegmentKey_cmp_4d12b0cf(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>) };
t_320 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_7ab096cd { k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>) };
t_321 = k_strata_substrate_product_ProductBundle_f_3efa7488_kcc9f9689();
t_361 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_322(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_362 = k_strata_substrate_product_parse_map_68ffad28_u(t_318, t_319, t_320, t_316.f_1, t_321, t_361);
{ let __nm_s = t_362.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_70bc78bf::C0(__f0) => {
let mut v_363: Tstd_Map_3b27ed69;
let mut t_364: Tstd_Tuple2_89598b3a;
let mut r_389: Tstrata_types_Result_060ccec5;
v_363 = __f0;
t_364 = k_strata_substrate_product_read_event_kind_3a0b46d4(t_362.f_1);
{ let __nm_s = t_364.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d57cd77e::C0(__f0) => {
let mut v_365: Tstd_Set_284063f7;
let mut t_366: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_367: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_368: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>;
let mut t_369: Arc<String>;
let mut t_374: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_375: Tstd_Tuple2_26b73618;
let mut r_387: Tstrata_types_Result_060ccec5;
v_365 = __f0;
t_366 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_367 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_368 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_27f18560 { k_strata_kernel_json_de_types_UiElement_fd3dc8e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>) };
t_369 = k_strata_substrate_product_ProductBundle_f_3efa7488_k2beefa70();
t_374 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_370(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_375 = k_strata_substrate_product_parse_map_23b0cd18_u(t_366, t_367, t_368, t_364.f_1, t_369, t_374);
{ let __nm_s = t_375.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e95f812c::C0(__f0) => {
let mut v_376: Tstd_Map_074347ad;
let mut t_377: Big;
let mut t_378: Big;
let mut t_379: u8;
let mut r_384: Arc<Vec<Tstrata_substrate_product_Unbuilt>>;
let mut t_385: Tstrata_substrate_product_ProductBundle;
v_376 = __f0;
t_377 = k_std_set_size_09cafd70(v_365.clone());
t_378 = Big::S(0i64);
t_379 = __nm_beq(t_377, t_378);
if (t_379) != 0 {
r_384 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3();
} else {
let mut t_380: Arc<Vec<Tstrata_substrate_product_Unbuilt>>;
let mut t_381: Arc<String>;
let mut t_382: Big;
let mut t_383: Tstrata_substrate_product_Unbuilt;
t_380 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3();
t_381 = k_strata_substrate_product_ProductBundle_f_3efa7488_k4898906a();
t_382 = k_std_set_size_09cafd70(v_365.clone());
t_383 = Tstrata_substrate_product_Unbuilt { f_0: t_381, f_1: t_382 };
r_384 = { let mut __t = t_380; let __v = t_383; __nm_push("strata.substrate.product.ProductBundle.from_json", &mut __t, __v); __t };
}
t_385 = Tstrata_substrate_product_ProductBundle { f_0: v_78, f_1: v_81, f_2: v_116, f_3: v_137, f_4: v_185, f_5: v_196, f_6: v_198, f_7: v_205, f_8: v_212, f_9: v_223, f_10: v_230, f_11: v_245, f_12: v_260, f_13: v_275, f_14: v_277.f_0, f_15: v_277.f_1, f_16: v_277.f_2, f_17: v_288, f_18: v_303, f_19: v_317.f_0, f_20: v_317.f_1, f_21: v_317.f_2, f_22: v_317.f_3, f_23: v_317.f_4, f_24: v_363, f_25: v_365, f_26: v_376, f_27: r_384 };
r_387 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C0(t_385)) };
}
__nm_Tstrata_types_Result_e95f812c::C1(__f0) => {
let mut v_386: Tstrata_substrate_product_BundleError;
v_386 = __f0;
r_387 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_386)) };
}
_ => {
__nm_trap();
}
}
}
r_389 = r_387;
}
__nm_Tstrata_types_Result_d57cd77e::C1(__f0) => {
let mut v_388: Tstrata_substrate_product_BundleError;
v_388 = __f0;
r_389 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_388)) };
}
_ => {
__nm_trap();
}
}
}
r_391 = r_389;
}
__nm_Tstrata_types_Result_70bc78bf::C1(__f0) => {
let mut v_390: Tstrata_substrate_product_BundleError;
v_390 = __f0;
r_391 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_390)) };
}
_ => {
__nm_trap();
}
}
}
r_393 = r_391;
}
__nm_Tstrata_types_Result_a5070a23::C1(__f0) => {
let mut v_392: Tstrata_substrate_product_BundleError;
v_392 = __f0;
r_393 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_392)) };
}
_ => {
__nm_trap();
}
}
}
r_400 = r_393;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
let mut v_394: Tstrata_types_RoleId;
let mut t_395: Arc<String>;
let mut t_396: Arc<String>;
let mut t_397: Arc<String>;
let mut t_398: Arc<String>;
let mut t_399: Tstrata_substrate_product_BundleError;
v_394 = __f0;
t_395 = k_strata_substrate_product_ProductBundle_f_3efa7488_k4898f64f();
t_396 = __nm_cat(t_395, &*{v_394.f_0});
t_397 = k_strata_substrate_product_ProductBundle_f_3efa7488_k00579722();
t_398 = __nm_cat(t_396, &*{t_397});
t_399 = (&*(x_3))(t_398);
r_400 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_399)) };
}
_ => {
__nm_trap();
}
}
}
r_402 = r_400;
}
__nm_Tstrata_types_Result_68f31d50::C1(__f0) => {
let mut v_401: Tstrata_substrate_product_BundleError;
v_401 = __f0;
r_402 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_401)) };
}
_ => {
__nm_trap();
}
}
}
r_404 = r_402;
}
__nm_Tstrata_types_Result_a3fcc7b6::C1(__f0) => {
let mut v_403: Tstrata_substrate_product_BundleError;
v_403 = __f0;
r_404 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_403)) };
}
_ => {
__nm_trap();
}
}
}
r_406 = r_404;
}
__nm_Tstrata_types_Result_5ab8bf58::C1(__f0) => {
let mut v_405: Tstrata_substrate_product_BundleError;
v_405 = __f0;
r_406 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_405)) };
}
_ => {
__nm_trap();
}
}
}
r_408 = r_406;
}
__nm_Tstrata_types_Result_527b125c::C1(__f0) => {
let mut v_407: Tstrata_substrate_product_BundleError;
v_407 = __f0;
r_408 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_407)) };
}
_ => {
__nm_trap();
}
}
}
r_410 = r_408;
return r_410;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o23(mut v_445: Arc<String>, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_446: Arc<String>;
let mut t_447: Arc<String>;
let mut t_448: Arc<String>;
let mut t_449: Arc<String>;
let mut t_450: Arc<String>;
let mut t_451: Arc<Vec<Arc<String>>>;
let mut t_452: Tstd_Option_ac72a09a;
let mut t_453: Tstd_Option_ac72a09a;
let mut t_455: u64;
let mut t_456: u64;
let mut r_464: Arc<String>;
let mut t_465: Arc<String>;
let mut t_466: Tstrata_substrate_product_BundleError;
let mut r_467: Tstrata_types_Result_060ccec5;
t_446 = k_strata_substrate_product_ProductBundle_f_3efa7488_k3140c589();
t_447 = k_strata_kernel_debug_str_366768f8(v_445);
t_448 = __nm_cat(t_446, &*{t_447});
t_449 = k_strata_substrate_product_ProductBundle_f_3efa7488_k4795b04f();
t_450 = __nm_cat(t_448, &*{t_449});
t_451 = k_strata_substrate_product_BUNDLE_MEMBERS_62efc325(0u8);
t_452 = k_strata_substrate_product_ProductBundle_f_3efa7488_k264c384e();
t_453 = t_452;
t_455 = 0u64;
t_456 = (t_451.len() as u64);
'l_L_457: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_454: Arc<String>;
let mut r_462: Tstd_Option_ac72a09a;
if ((((t_455) >= (t_456)) as u8)) != 0 {
break 'l_L_457;
} else {
}
t_454 = t_451[__nm_ix(t_455)].clone();
{ let __nm_s = t_453;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_462 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_454)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_458: Arc<String>;
let mut t_459: Arc<String>;
let mut t_460: Arc<String>;
let mut t_461: Arc<String>;
v_458 = __f0;
t_459 = k_strata_substrate_product_ProductBundle_f_3efa7488_kba3d018f();
t_460 = __nm_cat(v_458, &*{t_459});
t_461 = __nm_cat(t_460, &*{t_454});
r_462 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_461)) };
}
_ => {
__nm_trap();
}
}
}
t_453 = r_462;
t_455 = (t_455).wrapping_add(1u64);
}
{ let __nm_s = t_453;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_464 = k_strata_substrate_product_ProductBundle_f_3efa7488_kdf7b030a();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_463: Arc<String>;
v_463 = __f0;
r_464 = v_463;
}
_ => {
__nm_trap();
}
}
}
t_465 = __nm_cat(t_450, &*{r_464});
t_466 = (&*(x_3))(t_465);
r_467 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_466)) };
return r_467;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o3(mut x_58: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>, mut v_20: Tstd_Map_3e2222ea, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_76: Arc<String>;
let mut t_77: Tstrata_types_Result_9304903a;
let mut r_444: Tstrata_types_Result_060ccec5;
let mut r_467: Tstrata_types_Result_060ccec5;
t_76 = k_strata_substrate_product_ProductBundle_f_3efa7488_kd3b5447d();
t_77 = (&*(x_58.clone()))(t_76);
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9304903a::C0(__f0) => {
let mut v_78: Arc<String>;
v_78 = __f0;
r_444 = k_strata_substrate_product_ProductBundle_f_3efa7488_o4(x_58, v_20, x_3, v_78);
}
__nm_Tstrata_types_Result_9304903a::C1(__f0) => {
let mut v_443: Tstrata_substrate_product_BundleError;
v_443 = __f0;
r_444 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_443)) };
}
_ => {
__nm_trap();
}
}
}
r_467 = r_444;
return r_467;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o4(mut x_58: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>, mut v_20: Tstd_Map_3e2222ea, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_78: Arc<String>) -> Tstrata_types_Result_060ccec5 {
let mut t_79: Arc<String>;
let mut t_80: Tstrata_types_Result_9304903a;
let mut r_442: Tstrata_types_Result_060ccec5;
let mut r_444: Tstrata_types_Result_060ccec5;
t_79 = k_strata_substrate_product_ProductBundle_f_3efa7488_kc23eaeb0();
t_80 = (&*(x_58))(t_79);
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9304903a::C0(__f0) => {
let mut v_81: Arc<String>;
v_81 = __f0;
r_442 = k_strata_substrate_product_ProductBundle_f_3efa7488_o5(v_20, x_3, v_78, v_81);
}
__nm_Tstrata_types_Result_9304903a::C1(__f0) => {
let mut v_441: Tstrata_substrate_product_BundleError;
v_441 = __f0;
r_442 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_441)) };
}
_ => {
__nm_trap();
}
}
}
r_444 = r_442;
return r_444;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o5(mut v_20: Tstd_Map_3e2222ea, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_78: Arc<String>, mut v_81: Arc<String>) -> Tstrata_types_Result_060ccec5 {
let mut t_82: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_83: Arc<String>;
let mut t_84: Tstd_Option_3ee93bd4;
let mut r_115: Tstrata_types_Result_eac5af0b;
let mut r_440: Tstrata_types_Result_060ccec5;
let mut r_442: Tstrata_types_Result_060ccec5;
t_82 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_83 = k_strata_substrate_product_ProductBundle_f_3efa7488_ka6755125();
t_84 = k_std_map_get_a108ffd7_u(t_82, v_20.clone(), t_83);
{ let __nm_s = t_84;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_115 = k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_85: Tstrata_types_Json;
v_85 = __f0;
r_115 = k_strata_substrate_product_ProductBundle_f_3efa7488_o6(v_85, x_3.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_115;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eac5af0b::C0(__f0) => {
let mut v_116: Tstd_Option_ac72a09a;
v_116 = __f0;
r_440 = k_strata_substrate_product_ProductBundle_f_3efa7488_o7(v_20, x_3, v_78, v_81, v_116);
}
__nm_Tstrata_types_Result_eac5af0b::C1(__f0) => {
let mut v_439: Tstrata_substrate_product_BundleError;
v_439 = __f0;
r_440 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_439)) };
}
_ => {
__nm_trap();
}
}
}
r_442 = r_440;
return r_442;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o6(mut v_85: Tstrata_types_Json, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_eac5af0b {
let mut r_114: Tstrata_types_Result_eac5af0b;
let mut r_115: Tstrata_types_Result_eac5af0b;
{ let __nm_s = v_85.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_114 = k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9();
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_96: Arc<String>;
let mut t_97: u8;
let mut r_103: Tstrata_types_Result_eac5af0b;
v_96 = __f0.clone();
t_97 = k_strata_substrate_product_is_product_id_c9d60a64(v_96.clone());
if (t_97) != 0 {
let mut t_98: Tstd_Option_ac72a09a;
t_98 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_96)) };
r_103 = Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C0(t_98)) };
} else {
let mut t_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Tstrata_substrate_product_BundleError;
t_99 = k_strata_substrate_product_ProductBundle_f_3efa7488_k24add0d2();
t_100 = k_strata_kernel_json_text_9f83c7e0(v_85);
t_101 = __nm_cat(t_99, &*{t_100});
t_102 = (&*(x_3))(t_101);
r_103 = Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C1(t_102)) };
}
r_114 = r_103;
}
_ => {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = k_strata_substrate_product_ProductBundle_f_3efa7488_k24add0d2();
t_88 = k_strata_kernel_json_text_9f83c7e0(v_85);
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_3))(t_89);
r_114 = Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C1(t_90)) };
}
}
}
r_115 = r_114;
return r_115;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o7(mut v_20: Tstd_Map_3e2222ea, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a) -> Tstrata_types_Result_060ccec5 {
let mut t_117: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_118: Arc<String>;
let mut t_119: Tstd_Option_3ee93bd4;
let mut r_136: Tstrata_types_Result_48c63e4b;
let mut r_438: Tstrata_types_Result_060ccec5;
let mut r_440: Tstrata_types_Result_060ccec5;
t_117 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_118 = k_strata_substrate_product_ProductBundle_f_3efa7488_ke330ca7a();
t_119 = k_std_map_get_a108ffd7_u(t_117, v_20.clone(), t_118);
{ let __nm_s = t_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_136 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_120: Tstrata_types_Json;
v_120 = __f0;
r_136 = k_strata_substrate_product_ProductBundle_f_3efa7488_o8(v_120, x_3.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_136;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_48c63e4b::C0(__f0) => {
let mut v_137: Tstd_Option_85a400cc;
v_137 = __f0;
r_438 = k_strata_substrate_product_ProductBundle_f_3efa7488_o9(v_20, x_3, v_78, v_81, v_116, v_137);
}
__nm_Tstrata_types_Result_48c63e4b::C1(__f0) => {
let mut v_437: Tstrata_substrate_product_BundleError;
v_437 = __f0;
r_438 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_437)) };
}
_ => {
__nm_trap();
}
}
}
r_440 = r_438;
return r_440;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o8(mut v_120: Tstrata_types_Json, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_48c63e4b {
let mut t_121: Tstrata_types_Result_8357a778;
let mut r_128: Tstrata_types_Result_48c63e4b;
let mut x_129: Tstrata_types_Result_48c63e4b;
let mut r_135: Tstrata_types_Result_48c63e4b;
let mut r_136: Tstrata_types_Result_48c63e4b;
t_121 = k_strata_substrate_json_de_product_Platfor_b8bb0954(v_120.clone());
{ let __nm_s = t_121;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8357a778::C0(__f0) => {
let mut v_122: Tstrata_substrate_product_PlatformRange;
let mut t_123: Tstd_Option_85a400cc;
v_122 = __f0;
t_123 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C1(v_122)) };
r_128 = Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C0(t_123)) };
}
__nm_Tstrata_types_Result_8357a778::C1(__f0) => {
let mut v_124: Arc<String>;
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Tstrata_substrate_product_BundleError;
v_124 = __f0;
t_125 = k_strata_substrate_product_ProductBundle_f_3efa7488_k7bcd7c69();
t_126 = __nm_cat(t_125, &*{v_124});
t_127 = (&*(x_3))(t_126);
r_128 = Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C1(t_127)) };
}
_ => {
__nm_trap();
}
}
}
x_129 = r_128;
{ let __nm_s = v_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_135 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c();
}
_ => {
r_135 = x_129;
}
}
}
r_136 = r_135;
return r_136;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o9(mut v_20: Tstd_Map_3e2222ea, mut x_3: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_78: Arc<String>, mut v_81: Arc<String>, mut v_116: Tstd_Option_ac72a09a, mut v_137: Tstd_Option_85a400cc) -> Tstrata_types_Result_060ccec5 {
let mut t_138: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_139: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_140: Arc<String>;
let mut t_141: Tstd_Map_3e2222ea;
let mut t_142: Arc<String>;
let mut t_143: Tstd_Option_3ee93bd4;
let mut r_436: Tstrata_types_Result_060ccec5;
let mut r_438: Tstrata_types_Result_060ccec5;
t_138 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_139 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_140 = k_strata_substrate_product_ProductBundle_f_3efa7488_ke330ca7a();
t_141 = k_std_map_remove_4051ab66_u(t_139, v_20, t_140);
t_142 = k_strata_substrate_product_ProductBundle_f_3efa7488_k2498a18f();
t_143 = k_std_map_get_a108ffd7_u(t_138, t_141, t_142);
{ let __nm_s = t_143;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_144: Arc<String>;
let mut t_145: Tstrata_substrate_product_BundleError;
t_144 = k_strata_substrate_product_ProductBundle_f_3efa7488_k2237aa3b();
t_145 = (&*(x_3))(t_144);
r_436 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_145)) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_146: Tstrata_types_Json;
v_146 = __f0;
r_436 = k_strata_substrate_product_ProductBundle_f_3efa7488_o10(v_146, v_78, v_81, v_116, v_137, x_3);
}
_ => {
__nm_trap();
}
}
}
r_438 = r_436;
return r_438;
}

pub fn k_strata_substrate_product_SegmentChanges__1df6d540_u(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Arc<Vec<Tstrata_types_SegmentId>> {
let mut t_2: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstrata_types_SegmentId>;
let mut t_3: Arc<Vec<Tstrata_types_SegmentId>>;
let mut t_4: u64;
let mut t_5: u64;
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
let mut t_0: Big;
let mut t_1: Big;
let mut t_2: u8;
let mut r_5: u8;
t_0 = __nm_bofu(((({a0.f_0}.len() as u64)) as u128));
t_1 = Big::S(0i64);
t_2 = __nm_beq(t_0, t_1);
if (t_2) != 0 {
let mut t_3: Big;
let mut t_4: Big;
t_3 = __nm_bofu(((({a0.f_1}.len() as u64)) as u128));
t_4 = Big::S(0i64);
r_5 = __nm_beq(t_3, t_4);
} else {
r_5 = 0u8;
}
return r_5;
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u(mut a0: Tstrata_substrate_product_SegmentChanges, mut a1: Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90 {
let mut t_0: Tstrata_types_Result_71c52d90;
let mut t_1: Tstrata_types_Result_71c52d90;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_0.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.product.SegmentChanges.definitions");
let mut t_2: Tstd_Tuple2_f973412c;
let mut r_25: Tstrata_types_Result_71c52d90;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_0[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_71c52d90::C0(__f0) => {
let mut v_6: Arc<Vec<Tstrata_kernel_segments_Definition>>;
let mut t_7: Tstd_Option_eb5e3c8e;
let mut r_9: u8;
let mut x_10: u8;
let mut t_11: Tstd_Option_e67dac91;
let mut t_12: Tstrata_types_Result_c4b92de2;
let mut r_23: Tstrata_types_Result_71c52d90;
v_6 = __f0.clone();
t_7 = t_2.f_1.f_5.clone();
{ let __nm_s = t_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_eb5e3c8e::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_eb5e3c8e::C1(__f0) => {
let mut v_8: u8;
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
let mut v_13: Tstrata_kernel_segments_Definition;
let mut t_14: Arc<Vec<Tstrata_kernel_segments_Definition>>;
v_13 = __f0;
t_14 = { let mut __t = v_6; let __v = v_13; __nm_push("strata.substrate.product.SegmentChanges.definitions", &mut __t, __v); __t };
r_23 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_14)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
let mut v_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_substrate_product_BundleError;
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
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Definition>>;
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

pub fn k_strata_substrate_product_expressions_of__196b24e6_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__196b24e6_u_k967f7552();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop0", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__196b24e6_u_k967f7552__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__196b24e6_u_k967f7552() -> Arc<String> { __nm_konst(793992660583153486u64, "k_strata_substrate_product_expressions_of__196b24e6_u_k967f7552", k_strata_substrate_product_expressions_of__196b24e6_u_k967f7552__nm_init) }

pub fn k_strata_substrate_product_expressions_of__3472f997_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop5");
let mut t_0: Big;
let mut t_1: u8;
let mut r_58: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut r_50: Tstd_Tuple2_fb7c312f;
let mut x_51: Tstd_Tuple2_fb7c312f;
let mut r_54: u8;
let mut r_57: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop5", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_14: Tstd_Map_3e2222ea;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<String>;
let mut t_17: Tstd_Option_3ee93bd4;
let mut r_49: Tstd_Tuple2_fb7c312f;
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_substrate_product_expressions_of__3472f997_u_kc9a426fd();
t_17 = k_std_map_get_a108ffd7_u(t_15, v_14.clone(), t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_18: Tstrata_types_Result_6525f067;
t_18 = k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851();
r_49 = Tstd_Tuple2_fb7c312f { f_0: t_18, f_1: x_2 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_19: Tstrata_types_Json;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut r_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Arc<String>;
let mut t_45: Tstd_Map_3e2222ea;
let mut t_46: Tstrata_types_Json;
let mut t_47: Big;
let mut t_48: Arc<Vec<Tstrata_types_Json>>;
v_19 = __f0;
t_20 = k_strata_substrate_product_expressions_of__3472f997_u_kcd2bdfc2();
t_21 = __nm_cat(a0.clone(), &*{t_20});
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_26: Tstd_Map_3e2222ea;
let mut t_27: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_28: Arc<String>;
let mut t_29: Tstd_Option_3ee93bd4;
let mut r_37: Arc<String>;
v_26 = __f0;
t_27 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_28 = k_strata_substrate_product_expressions_of__3472f997_u_k94c5838c();
t_29 = k_std_map_get_a108ffd7_u(t_27, v_26, t_28);
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_37 = __nm_bdec(a1.clone());
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_30: Tstrata_types_Json;
let mut r_36: Arc<String>;
v_30 = __f0;
{ let __nm_s = v_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_33: Arc<String>;
v_33 = __f0;
r_36 = v_33;
}
_ => {
r_36 = __nm_bdec(a1.clone());
}
}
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
r_38 = __nm_bdec(a1.clone());
}
}
}
t_39 = __nm_cat(t_21, &*{r_38});
t_40 = k_strata_substrate_product_expressions_of__3472f997_u_kcfd78a86();
t_41 = __nm_cat(t_39, &*{t_40});
t_42 = k_strata_substrate_product_text_to_ast_6607c626_u(v_19, t_41);
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_strata_substrate_product_expressions_of__3472f997_u_kc9a426fd();
t_45 = k_std_map_insert_a965dc39_u(t_43, v_14, t_44, t_42.f_1);
t_46 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_45)) };
t_47 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_47, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop5", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_48 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_46; __nm_set("strata.substrate.product.expressions_of_operation/loop5", &mut __t, __i, __v); __t };
r_49 = Tstd_Tuple2_fb7c312f { f_0: t_42.f_0, f_1: t_48 };
}
_ => {
__nm_trap();
}
}
}
r_50 = r_49;
}
_ => {
let mut t_5: Tstrata_types_Result_6525f067;
t_5 = k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851();
r_50 = Tstd_Tuple2_fb7c312f { f_0: t_5, f_1: x_2 };
}
}
}
x_51 = r_50;
{ let __nm_s = x_51.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_54 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_54 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_54) != 0 {
let mut t_55: Big;
let mut t_56: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_55 = Big::S(1i64);
t_56 = __nm_badd(a1, t_55);
tcp_a0 = a0;
tcp_a1 = t_56;
tcp_a2 = x_51;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_57 = x_51;
}
r_58 = r_57;
} else {
r_58 = a2;
}
return r_58;
}
}

fn k_strata_substrate_product_expressions_of__3472f997_u_k94c5838c__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u_k94c5838c() -> Arc<String> { __nm_konst(3637528892351417661u64, "k_strata_substrate_product_expressions_of__3472f997_u_k94c5838c", k_strata_substrate_product_expressions_of__3472f997_u_k94c5838c__nm_init) }

fn k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851() -> Tstrata_types_Result_6525f067 { __nm_konst(4030983831252991132u64, "k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851", k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851__nm_init) }

fn k_strata_substrate_product_expressions_of__3472f997_u_kc9a426fd__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u_kc9a426fd() -> Arc<String> { __nm_konst(2918579036374084559u64, "k_strata_substrate_product_expressions_of__3472f997_u_kc9a426fd", k_strata_substrate_product_expressions_of__3472f997_u_kc9a426fd__nm_init) }

fn k_strata_substrate_product_expressions_of__3472f997_u_kcd2bdfc2__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u_kcd2bdfc2() -> Arc<String> { __nm_konst(8941611558286540932u64, "k_strata_substrate_product_expressions_of__3472f997_u_kcd2bdfc2", k_strata_substrate_product_expressions_of__3472f997_u_kcd2bdfc2__nm_init) }

fn k_strata_substrate_product_expressions_of__3472f997_u_kcfd78a86__nm_init() -> Arc<String> {
return Arc::new(String::from(".expr"));
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u_kcfd78a86() -> Arc<String> { __nm_konst(12648354405049747039u64, "k_strata_substrate_product_expressions_of__3472f997_u_kcfd78a86", k_strata_substrate_product_expressions_of__3472f997_u_kcfd78a86__nm_init) }

pub fn k_strata_substrate_product_expressions_of__5201220b(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__5201220b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__5201220b_k068f2047__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_k068f2047() -> Arc<String> { __nm_konst(11498311205989310998u64, "k_strata_substrate_product_expressions_of__5201220b_k068f2047", k_strata_substrate_product_expressions_of__5201220b_k068f2047__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_k743c9f0d__nm_init() -> Arc<String> {
return Arc::new(String::from("?"));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_k743c9f0d() -> Arc<String> { __nm_konst(10048382945083027110u64, "k_strata_substrate_product_expressions_of__5201220b_k743c9f0d", k_strata_substrate_product_expressions_of__5201220b_k743c9f0d__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_k8b4af45f__nm_init() -> Arc<String> {
return Arc::new(String::from("guard"));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_k8b4af45f() -> Arc<String> { __nm_konst(12072707266979305854u64, "k_strata_substrate_product_expressions_of__5201220b_k8b4af45f", k_strata_substrate_product_expressions_of__5201220b_k8b4af45f__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_k8c4e8ba7__nm_init() -> Arc<String> {
return Arc::new(String::from(".set."));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_k8c4e8ba7() -> Arc<String> { __nm_konst(421932572976164139u64, "k_strata_substrate_product_expressions_of__5201220b_k8c4e8ba7", k_strata_substrate_product_expressions_of__5201220b_k8c4e8ba7__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kb67667a1__nm_init() -> Arc<String> {
return Arc::new(String::from("set"));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kb67667a1() -> Arc<String> { __nm_konst(15081862991639286958u64, "k_strata_substrate_product_expressions_of__5201220b_kb67667a1", k_strata_substrate_product_expressions_of__5201220b_kb67667a1__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kbb047e32__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kbb047e32() -> Tstd_Tuple2_47456d24 { __nm_konst(4566448450151556437u64, "k_strata_substrate_product_expressions_of__5201220b_kbb047e32", k_strata_substrate_product_expressions_of__5201220b_kbb047e32__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4__nm_init() -> Tstd_Tuple2_fb7c312f {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
return Tstd_Tuple2_fb7c312f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4() -> Tstd_Tuple2_fb7c312f { __nm_konst(4311613240890585117u64, "k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4", k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kcff3ab55__nm_init() -> Arc<String> {
return Arc::new(String::from("name"));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kcff3ab55() -> Arc<String> { __nm_konst(3500767489229751364u64, "k_strata_substrate_product_expressions_of__5201220b_kcff3ab55", k_strata_substrate_product_expressions_of__5201220b_kcff3ab55__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kd73d941f__nm_init() -> Arc<String> {
return Arc::new(String::from(".guard"));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kd73d941f() -> Arc<String> { __nm_konst(16512633014038855129u64, "k_strata_substrate_product_expressions_of__5201220b_kd73d941f", k_strata_substrate_product_expressions_of__5201220b_kd73d941f__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kea9d5a24__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kea9d5a24() -> Tstrata_types_Result_6525f067 { __nm_konst(9325700485625339991u64, "k_strata_substrate_product_expressions_of__5201220b_kea9d5a24", k_strata_substrate_product_expressions_of__5201220b_kea9d5a24__nm_init) }

fn k_strata_substrate_product_expressions_of__5201220b_kf2cfb2c2__nm_init() -> Arc<String> {
return Arc::new(String::from("transitions"));
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kf2cfb2c2() -> Arc<String> { __nm_konst(13954203942714445063u64, "k_strata_substrate_product_expressions_of__5201220b_kf2cfb2c2", k_strata_substrate_product_expressions_of__5201220b_kf2cfb2c2__nm_init) }

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_156: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_156 = k_strata_substrate_product_expressions_of__5201220b_l_0_o0(v_11, a0);
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_156 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_156;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o0(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_154: Tstd_Tuple2_32dfedd4;
let mut t_155: Tstrata_types_Json;
let mut r_156: Tstd_Tuple2_df67bd7f;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__5201220b_kf2cfb2c2();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
t_15 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_154 = Tstd_Tuple2_32dfedd4 { f_0: t_15, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
v_16 = __f0;
r_154 = k_strata_substrate_product_expressions_of__5201220b_l_0_o1(v_16, a0, v_11);
}
_ => {
__nm_trap();
}
}
}
t_155 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_154.f_1)) };
r_156 = Tstd_Tuple2_df67bd7f { f_0: r_154.f_0, f_1: t_155 };
return r_156;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o1(mut v_16: Tstrata_types_Json, mut a0: Arc<String>, mut v_11: Tstd_Map_3e2222ea) -> Tstd_Tuple2_32dfedd4 {
let mut r_150: Tstd_Tuple2_df67bd7f;
let mut t_151: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_152: Arc<String>;
let mut t_153: Tstd_Map_3e2222ea;
let mut r_154: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_16.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_24: Arc<Vec<Tstrata_types_Json>>;
v_24 = __f0.clone();
r_150 = k_strata_substrate_product_expressions_of__5201220b_l_0_o2(v_24, a0);
}
_ => {
let mut t_17: Tstrata_types_Result_6525f067;
t_17 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_150 = Tstd_Tuple2_df67bd7f { f_0: t_17, f_1: v_16 };
}
}
}
t_151 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_152 = k_strata_substrate_product_expressions_of__5201220b_kf2cfb2c2();
t_153 = k_std_map_insert_a965dc39_u(t_151, v_11, t_152, r_150.f_1);
r_154 = Tstd_Tuple2_32dfedd4 { f_0: r_150.f_0, f_1: t_153 };
return r_154;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o2(mut v_24: Arc<Vec<Tstrata_types_Json>>, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_25: Big;
let mut t_26: Big;
let mut t_27: Arc<Vec<Big>>;
let mut t_28: Tstd_Tuple2_fb7c312f;
let mut t_29: Tstd_Tuple2_fb7c312f;
let mut t_31: u64;
let mut t_32: u64;
let mut t_147: Tstrata_types_Json;
let mut r_150: Tstd_Tuple2_df67bd7f;
t_25 = Big::S(0i64);
t_26 = __nm_bofu((((v_24.len() as u64)) as u128));
t_27 = k_std_array_range_b5e8a0dd_u(t_25, t_26);
t_28 = k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4();
t_29 = t_28;
t_31 = 0u64;
t_32 = (t_27.len() as u64);
'l_L_33: loop {
__nm_tick("strata.substrate.product.expressions_of_workflow");
let mut t_30: Big;
let mut r_146: Tstd_Tuple2_fb7c312f;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = t_27[__nm_ix(t_31)].clone();
{ let __nm_s = t_29.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_146 = k_strata_substrate_product_expressions_of__5201220b_l_0_o3(v_24.clone(), t_30, a0.clone(), t_29);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_141: Arc<String>;
let mut t_142: Tstrata_types_Result_6525f067;
let mut t_143: Big;
let mut t_144: Tstrata_types_Json;
let mut t_145: Arc<Vec<Tstrata_types_Json>>;
v_141 = __f0.clone();
t_142 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_141)) };
t_143 = __nm_bofu((((v_24.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_143, t_30.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_workflow", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_144 = v_24[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
t_145 = { let mut __t = t_29.f_1; let __v = t_144; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_146 = Tstd_Tuple2_fb7c312f { f_0: t_142, f_1: t_145 };
}
_ => {
__nm_trap();
}
}
}
t_29 = r_146;
t_31 = (t_31).wrapping_add(1u64);
}
t_147 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_29.f_1)) };
r_150 = Tstd_Tuple2_df67bd7f { f_0: t_29.f_0, f_1: t_147 };
return r_150;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o3(mut v_24: Arc<Vec<Tstrata_types_Json>>, mut t_30: Big, mut a0: Arc<String>, mut t_29: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
let mut t_35: Big;
let mut t_36: Tstrata_types_Json;
let mut r_139: Tstd_Tuple2_df67bd7f;
let mut t_140: Arc<Vec<Tstrata_types_Json>>;
let mut r_146: Tstd_Tuple2_fb7c312f;
t_35 = __nm_bofu((((v_24.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_35, t_30.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_workflow", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_36 = v_24[__nm_ix(((__nm_btos(t_30.clone())) as u64))].clone();
{ let __nm_s = t_36;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_56: Tstd_Map_3e2222ea;
let mut t_57: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_58: Arc<String>;
let mut t_59: Tstd_Option_3ee93bd4;
let mut r_67: Arc<String>;
let mut x_68: Arc<String>;
let mut t_69: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_70: Arc<String>;
let mut t_71: Tstd_Option_3ee93bd4;
let mut r_83: Tstd_Tuple2_32dfedd4;
let mut r_137: Tstd_Tuple2_32dfedd4;
let mut t_138: Tstrata_types_Json;
v_56 = __f0;
t_57 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_58 = k_strata_substrate_product_expressions_of__5201220b_kcff3ab55();
t_59 = k_std_map_get_a108ffd7_u(t_57, v_56.clone(), t_58);
{ let __nm_s = t_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_67 = k_strata_substrate_product_expressions_of__5201220b_k743c9f0d();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_60: Tstrata_types_Json;
let mut r_66: Arc<String>;
v_60 = __f0;
{ let __nm_s = v_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_66 = v_63;
}
_ => {
r_66 = k_strata_substrate_product_expressions_of__5201220b_k743c9f0d();
}
}
}
r_67 = r_66;
}
_ => {
__nm_trap();
}
}
}
x_68 = r_67;
t_69 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_70 = k_strata_substrate_product_expressions_of__5201220b_k8b4af45f();
t_71 = k_std_map_get_a108ffd7_u(t_69, v_56.clone(), t_70);
{ let __nm_s = t_71;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_72: Tstrata_types_Result_6525f067;
t_72 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_83 = Tstd_Tuple2_32dfedd4 { f_0: t_72, f_1: v_56 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_73: Tstrata_types_Json;
let mut t_74: Arc<String>;
let mut t_75: Arc<String>;
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstd_Tuple2_df67bd7f;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Arc<String>;
let mut t_82: Tstd_Map_3e2222ea;
v_73 = __f0;
t_74 = k_strata_substrate_product_expressions_of__5201220b_k068f2047();
t_75 = __nm_cat(a0.clone(), &*{t_74});
t_76 = __nm_cat(t_75, &*{x_68.clone()});
t_77 = k_strata_substrate_product_expressions_of__5201220b_kd73d941f();
t_78 = __nm_cat(t_76, &*{t_77});
t_79 = k_strata_substrate_product_text_to_ast_6607c626_u(v_73, t_78);
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_strata_substrate_product_expressions_of__5201220b_k8b4af45f();
t_82 = k_std_map_insert_a965dc39_u(t_80, v_56, t_81, t_79.f_1);
r_83 = Tstd_Tuple2_32dfedd4 { f_0: t_79.f_0, f_1: t_82 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_83.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_85: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_86: Arc<String>;
let mut t_87: Tstd_Option_3ee93bd4;
let mut r_129: Tstd_Tuple2_32dfedd4;
let mut r_134: Tstd_Tuple2_32dfedd4;
t_85 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_86 = k_strata_substrate_product_expressions_of__5201220b_kb67667a1();
t_87 = k_std_map_get_a108ffd7_u(t_85, r_83.f_1.clone(), t_86);
{ let __nm_s = t_87;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_88: Tstrata_types_Result_6525f067;
t_88 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_129 = Tstd_Tuple2_32dfedd4 { f_0: t_88, f_1: r_83.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_89: Tstrata_types_Json;
let mut r_125: Tstd_Tuple2_df67bd7f;
let mut t_126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_127: Arc<String>;
let mut t_128: Tstd_Map_3e2222ea;
v_89 = __f0;
{ let __nm_s = v_89.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_99: Tstd_Map_3e2222ea;
let mut t_100: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_101: Tstd_Tuple2_47456d24;
let mut t_102: Tstd_Tuple2_47456d24;
let mut t_104: u64;
let mut t_105: u64;
let mut t_121: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_122: Tstd_Map_3e2222ea;
let mut t_123: Tstd_Tuple2_32dfedd4;
let mut t_124: Tstrata_types_Json;
v_99 = __f0.clone();
t_100 = k_std_map_entries_cdcfb600(v_99);
t_101 = k_strata_substrate_product_expressions_of__5201220b_kbb047e32();
t_102 = t_101;
t_104 = 0u64;
t_105 = (t_100.len() as u64);
'l_L_106: loop {
__nm_tick("strata.substrate.product.expressions_of_workflow");
let mut t_103: Tstd_Tuple2_10f8778a;
let mut r_120: Tstd_Tuple2_47456d24;
if ((((t_104) >= (t_105)) as u8)) != 0 {
break 'l_L_106;
} else {
}
t_103 = t_100[__nm_ix(t_104)].clone();
{ let __nm_s = t_102.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_108: Arc<String>;
let mut t_109: Arc<String>;
let mut t_110: Arc<String>;
let mut t_111: Arc<String>;
let mut t_112: Arc<String>;
let mut t_113: Arc<String>;
let mut t_114: Tstd_Tuple2_df67bd7f;
let mut t_115: Tstd_Tuple2_10f8778a;
let mut t_116: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_108 = k_strata_substrate_product_expressions_of__5201220b_k068f2047();
t_109 = __nm_cat(a0.clone(), &*{t_108});
t_110 = __nm_cat(t_109, &*{x_68.clone()});
t_111 = k_strata_substrate_product_expressions_of__5201220b_k8c4e8ba7();
t_112 = __nm_cat(t_110, &*{t_111});
t_113 = __nm_cat(t_112, &*{t_103.f_0.clone()});
t_114 = k_strata_substrate_product_text_to_ast_6607c626_u(t_103.f_1, t_113);
t_115 = Tstd_Tuple2_10f8778a { f_0: t_103.f_0, f_1: t_114.f_1 };
t_116 = { let mut __t = t_102.f_1; let __v = t_115; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_120 = Tstd_Tuple2_47456d24 { f_0: t_114.f_0, f_1: t_116 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_117: Arc<String>;
let mut t_118: Tstrata_types_Result_6525f067;
let mut t_119: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_117 = __f0;
t_118 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_117)) };
t_119 = { let mut __t = t_102.f_1; let __v = t_103; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_120 = Tstd_Tuple2_47456d24 { f_0: t_118, f_1: t_119 };
}
_ => {
__nm_trap();
}
}
}
t_102 = r_120;
t_104 = (t_104).wrapping_add(1u64);
}
t_121 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_122 = k_std_map_of_entries_4c8f995d_u(t_121, t_102.f_1);
t_123 = Tstd_Tuple2_32dfedd4 { f_0: t_102.f_0, f_1: t_122 };
t_124 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_123.f_1)) };
r_125 = Tstd_Tuple2_df67bd7f { f_0: t_123.f_0, f_1: t_124 };
}
_ => {
let mut t_90: Tstrata_types_Result_6525f067;
t_90 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_125 = Tstd_Tuple2_df67bd7f { f_0: t_90, f_1: v_89 };
}
}
}
t_126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_127 = k_strata_substrate_product_expressions_of__5201220b_kb67667a1();
t_128 = k_std_map_insert_a965dc39_u(t_126, r_83.f_1, t_127, r_125.f_1);
r_129 = Tstd_Tuple2_32dfedd4 { f_0: r_125.f_0, f_1: t_128 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_129.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_131: Tstrata_types_Result_6525f067;
t_131 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_134 = Tstd_Tuple2_32dfedd4 { f_0: t_131, f_1: r_129.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_132: Arc<String>;
let mut t_133: Tstrata_types_Result_6525f067;
v_132 = __f0;
t_133 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_132)) };
r_134 = Tstd_Tuple2_32dfedd4 { f_0: t_133, f_1: r_129.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_137 = r_134;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_135: Arc<String>;
let mut t_136: Tstrata_types_Result_6525f067;
v_135 = __f0;
t_136 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_135)) };
r_137 = Tstd_Tuple2_32dfedd4 { f_0: t_136, f_1: r_83.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_138 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_137.f_1)) };
r_139 = Tstd_Tuple2_df67bd7f { f_0: r_137.f_0, f_1: t_138 };
}
_ => {
let mut t_37: Tstrata_types_Result_6525f067;
let mut t_38: Big;
let mut t_39: Tstrata_types_Json;
t_37 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
t_38 = __nm_bofu((((v_24.len() as u64)) as u128));
if (((__nm_blt(t_30.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_30.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_workflow", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_39 = {v_24}[__nm_ix(((__nm_btos(t_30)) as u64))].clone();
r_139 = Tstd_Tuple2_df67bd7f { f_0: t_37, f_1: t_39 };
}
}
}
t_140 = { let mut __t = t_29.f_1; let __v = r_139.f_1; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_146 = Tstd_Tuple2_fb7c312f { f_0: r_139.f_0, f_1: t_140 };
return r_146;
}

pub fn k_strata_substrate_product_expressions_of__58ce6f37_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop3");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop3", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__58ce6f37_u_ka7115180();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop3", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop3", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__58ce6f37_u_ka7115180__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__58ce6f37_u_ka7115180() -> Arc<String> { __nm_konst(13317189440619432869u64, "k_strata_substrate_product_expressions_of__58ce6f37_u_ka7115180", k_strata_substrate_product_expressions_of__58ce6f37_u_ka7115180__nm_init) }

pub fn k_strata_substrate_product_expressions_of__61a3ed00_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop2");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__61a3ed00_u_kf2f3cfd9();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop2", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop2", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__61a3ed00_u_kf2f3cfd9__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__61a3ed00_u_kf2f3cfd9() -> Arc<String> { __nm_konst(17981729753527527822u64, "k_strata_substrate_product_expressions_of__61a3ed00_u_kf2f3cfd9", k_strata_substrate_product_expressions_of__61a3ed00_u_kf2f3cfd9__nm_init) }

pub fn k_strata_substrate_product_expressions_of__66733446_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop7");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop7", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__66733446_u_k8826607a();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop7", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop7", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__66733446_u_k8826607a__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__66733446_u_k8826607a() -> Arc<String> { __nm_konst(5778030617182813080u64, "k_strata_substrate_product_expressions_of__66733446_u_k8826607a", k_strata_substrate_product_expressions_of__66733446_u_k8826607a__nm_init) }

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__6b3d4d6b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k03d161a6__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k03d161a6() -> Arc<String> { __nm_konst(14625671051073530579u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k03d161a6", k_strata_substrate_product_expressions_of__6b3d4d6b_k03d161a6__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k2660d9cf__nm_init() -> Arc<String> {
return Arc::new(String::from(".default"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k2660d9cf() -> Arc<String> { __nm_konst(10355293872302026563u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k2660d9cf", k_strata_substrate_product_expressions_of__6b3d4d6b_k2660d9cf__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k31ad8cd0__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k31ad8cd0() -> Arc<String> { __nm_konst(11181465852288836423u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k31ad8cd0", k_strata_substrate_product_expressions_of__6b3d4d6b_k31ad8cd0__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k3303c75e__nm_init() -> Arc<String> {
return Arc::new(String::from("read"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k3303c75e() -> Arc<String> { __nm_konst(6209310782954753612u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k3303c75e", k_strata_substrate_product_expressions_of__6b3d4d6b_k3303c75e__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k402bf3fe__nm_init() -> Arc<String> {
return Arc::new(String::from(".read"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k402bf3fe() -> Arc<String> { __nm_konst(3836934872728737928u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k402bf3fe", k_strata_substrate_product_expressions_of__6b3d4d6b_k402bf3fe__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k4720e2d2__nm_init() -> Arc<String> {
return Arc::new(String::from("constraints"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k4720e2d2() -> Arc<String> { __nm_konst(15334560847692100681u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k4720e2d2", k_strata_substrate_product_expressions_of__6b3d4d6b_k4720e2d2__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55() -> Arc<String> { __nm_konst(6994153407220470963u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55", k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004() -> Tstrata_types_Result_6525f067 { __nm_konst(148822930252604855u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004", k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k9c041002__nm_init() -> Arc<String> {
return Arc::new(String::from("default"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k9c041002() -> Arc<String> { __nm_konst(6717150091804059212u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_k9c041002", k_strata_substrate_product_expressions_of__6b3d4d6b_k9c041002__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_kc4438e66__nm_init() -> Arc<String> {
return Arc::new(String::from(".expr"));
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_kc4438e66() -> Arc<String> { __nm_konst(7221015314249194049u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_kc4438e66", k_strata_substrate_product_expressions_of__6b3d4d6b_kc4438e66__nm_init) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15() -> Tstd_Tuple2_47456d24 { __nm_konst(12751896924656391940u64, "k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15", k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15__nm_init) }

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_176: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_176 = k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o0(v_11, a0);
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_176 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_176;
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o0(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_100: Tstd_Tuple2_32dfedd4;
let mut r_174: Tstd_Tuple2_32dfedd4;
let mut t_175: Tstrata_types_Json;
let mut r_176: Tstd_Tuple2_df67bd7f;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__6b3d4d6b_k03d161a6();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
t_15 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_100 = Tstd_Tuple2_32dfedd4 { f_0: t_15, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
v_16 = __f0;
r_100 = k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o1(v_16, a0.clone(), v_11);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_100.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_174 = k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o2(r_100, a0);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_172: Arc<String>;
let mut t_173: Tstrata_types_Result_6525f067;
v_172 = __f0.clone();
t_173 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_172)) };
r_174 = Tstd_Tuple2_32dfedd4 { f_0: t_173, f_1: r_100.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_175 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_174.f_1)) };
r_176 = Tstd_Tuple2_df67bd7f { f_0: r_174.f_0, f_1: t_175 };
return r_176;
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o1(mut v_16: Tstrata_types_Json, mut a0: Arc<String>, mut v_11: Tstd_Map_3e2222ea) -> Tstd_Tuple2_32dfedd4 {
let mut r_96: Tstd_Tuple2_df67bd7f;
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Arc<String>;
let mut t_99: Tstd_Map_3e2222ea;
let mut r_100: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_16.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_26: Tstd_Map_3e2222ea;
let mut t_27: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_28: Tstd_Tuple2_47456d24;
let mut t_29: Tstd_Tuple2_47456d24;
let mut t_31: u64;
let mut t_32: u64;
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_93: Tstd_Map_3e2222ea;
let mut t_94: Tstd_Tuple2_32dfedd4;
let mut t_95: Tstrata_types_Json;
v_26 = __f0.clone();
t_27 = k_std_map_entries_cdcfb600(v_26);
t_28 = k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15();
t_29 = t_28;
t_31 = 0u64;
t_32 = (t_27.len() as u64);
'l_L_33: loop {
__nm_tick("strata.substrate.product.expressions_of_object");
let mut t_30: Tstd_Tuple2_10f8778a;
let mut r_91: Tstd_Tuple2_47456d24;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = t_27[__nm_ix(t_31)].clone();
{ let __nm_s = t_29.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_85: Tstd_Tuple2_df67bd7f;
let mut t_86: Tstd_Tuple2_10f8778a;
let mut t_87: Arc<Vec<Tstd_Tuple2_10f8778a>>;
{ let __nm_s = t_30.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Arc<String>;
let mut t_47: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Tuple2_32dfedd4;
let mut r_83: Tstd_Tuple2_32dfedd4;
let mut t_84: Tstrata_types_Json;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_strata_substrate_product_expressions_of__6b3d4d6b_k9c041002();
t_47 = k_std_map_get_a108ffd7_u(t_45, v_44.clone(), t_46);
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_48: Tstrata_types_Result_6525f067;
t_48 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_59 = Tstd_Tuple2_32dfedd4 { f_0: t_48, f_1: v_44 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Arc<String>;
let mut t_54: Arc<String>;
let mut t_55: Tstd_Tuple2_df67bd7f;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Arc<String>;
let mut t_58: Tstd_Map_3e2222ea;
v_49 = __f0;
t_50 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55();
t_51 = __nm_cat(a0.clone(), &*{t_50});
t_52 = __nm_cat(t_51, &*{t_30.f_0.clone()});
t_53 = k_strata_substrate_product_expressions_of__6b3d4d6b_k2660d9cf();
t_54 = __nm_cat(t_52, &*{t_53});
t_55 = k_strata_substrate_product_text_to_ast_6607c626_u(v_49, t_54);
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_strata_substrate_product_expressions_of__6b3d4d6b_k9c041002();
t_58 = k_std_map_insert_a965dc39_u(t_56, v_44, t_57, t_55.f_1);
r_59 = Tstd_Tuple2_32dfedd4 { f_0: t_55.f_0, f_1: t_58 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_59.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Arc<String>;
let mut t_63: Tstd_Option_3ee93bd4;
let mut r_75: Tstd_Tuple2_32dfedd4;
let mut r_80: Tstd_Tuple2_32dfedd4;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_strata_substrate_product_expressions_of__6b3d4d6b_k3303c75e();
t_63 = k_std_map_get_a108ffd7_u(t_61, r_59.f_1.clone(), t_62);
{ let __nm_s = t_63;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_64: Tstrata_types_Result_6525f067;
t_64 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_75 = Tstd_Tuple2_32dfedd4 { f_0: t_64, f_1: r_59.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_65: Tstrata_types_Json;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Tstd_Tuple2_df67bd7f;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Map_3e2222ea;
v_65 = __f0;
t_66 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55();
t_67 = __nm_cat(a0.clone(), &*{t_66});
t_68 = __nm_cat(t_67, &*{t_30.f_0.clone()});
t_69 = k_strata_substrate_product_expressions_of__6b3d4d6b_k402bf3fe();
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_text_to_ast_6607c626_u(v_65, t_70);
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_strata_substrate_product_expressions_of__6b3d4d6b_k3303c75e();
t_74 = k_std_map_insert_a965dc39_u(t_72, r_59.f_1, t_73, t_71.f_1);
r_75 = Tstd_Tuple2_32dfedd4 { f_0: t_71.f_0, f_1: t_74 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_75.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_77: Tstrata_types_Result_6525f067;
t_77 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_80 = Tstd_Tuple2_32dfedd4 { f_0: t_77, f_1: r_75.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Tstrata_types_Result_6525f067;
v_78 = __f0;
t_79 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_78)) };
r_80 = Tstd_Tuple2_32dfedd4 { f_0: t_79, f_1: r_75.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_83 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Tstrata_types_Result_6525f067;
v_81 = __f0;
t_82 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_81)) };
r_83 = Tstd_Tuple2_32dfedd4 { f_0: t_82, f_1: r_59.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_84 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_83.f_1)) };
r_85 = Tstd_Tuple2_df67bd7f { f_0: r_83.f_0, f_1: t_84 };
}
_ => {
let mut t_35: Tstrata_types_Result_6525f067;
t_35 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_85 = Tstd_Tuple2_df67bd7f { f_0: t_35, f_1: t_30.f_1 };
}
}
}
t_86 = Tstd_Tuple2_10f8778a { f_0: t_30.f_0, f_1: r_85.f_1 };
t_87 = { let mut __t = t_29.f_1; let __v = t_86; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_91 = Tstd_Tuple2_47456d24 { f_0: r_85.f_0, f_1: t_87 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_88: Arc<String>;
let mut t_89: Tstrata_types_Result_6525f067;
let mut t_90: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_88 = __f0;
t_89 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_88)) };
t_90 = { let mut __t = t_29.f_1; let __v = t_30; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_91 = Tstd_Tuple2_47456d24 { f_0: t_89, f_1: t_90 };
}
_ => {
__nm_trap();
}
}
}
t_29 = r_91;
t_31 = (t_31).wrapping_add(1u64);
}
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_93 = k_std_map_of_entries_4c8f995d_u(t_92, t_29.f_1);
t_94 = Tstd_Tuple2_32dfedd4 { f_0: t_29.f_0, f_1: t_93 };
t_95 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_94.f_1)) };
r_96 = Tstd_Tuple2_df67bd7f { f_0: t_94.f_0, f_1: t_95 };
}
_ => {
let mut t_17: Tstrata_types_Result_6525f067;
t_17 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_96 = Tstd_Tuple2_df67bd7f { f_0: t_17, f_1: v_16 };
}
}
}
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = k_strata_substrate_product_expressions_of__6b3d4d6b_k03d161a6();
t_99 = k_std_map_insert_a965dc39_u(t_97, v_11, t_98, r_96.f_1);
r_100 = Tstd_Tuple2_32dfedd4 { f_0: r_96.f_0, f_1: t_99 };
return r_100;
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o2(mut r_100: Tstd_Tuple2_32dfedd4, mut a0: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_102: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_103: Arc<String>;
let mut t_104: Tstd_Option_3ee93bd4;
let mut r_166: Tstd_Tuple2_32dfedd4;
let mut r_171: Tstd_Tuple2_32dfedd4;
let mut r_174: Tstd_Tuple2_32dfedd4;
t_102 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_103 = k_strata_substrate_product_expressions_of__6b3d4d6b_k4720e2d2();
t_104 = k_std_map_get_a108ffd7_u(t_102, r_100.f_1.clone(), t_103);
{ let __nm_s = t_104;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_105: Tstrata_types_Result_6525f067;
t_105 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_166 = Tstd_Tuple2_32dfedd4 { f_0: t_105, f_1: r_100.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_106: Tstrata_types_Json;
let mut r_162: Tstd_Tuple2_df67bd7f;
let mut t_163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_164: Arc<String>;
let mut t_165: Tstd_Map_3e2222ea;
v_106 = __f0;
{ let __nm_s = v_106.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_116: Tstd_Map_3e2222ea;
let mut t_117: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_118: Tstd_Tuple2_47456d24;
let mut t_119: Tstd_Tuple2_47456d24;
let mut t_121: u64;
let mut t_122: u64;
let mut t_158: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_159: Tstd_Map_3e2222ea;
let mut t_160: Tstd_Tuple2_32dfedd4;
let mut t_161: Tstrata_types_Json;
v_116 = __f0.clone();
t_117 = k_std_map_entries_cdcfb600(v_116);
t_118 = k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15();
t_119 = t_118;
t_121 = 0u64;
t_122 = (t_117.len() as u64);
'l_L_123: loop {
__nm_tick("strata.substrate.product.expressions_of_object");
let mut t_120: Tstd_Tuple2_10f8778a;
let mut r_157: Tstd_Tuple2_47456d24;
if ((((t_121) >= (t_122)) as u8)) != 0 {
break 'l_L_123;
} else {
}
t_120 = t_117[__nm_ix(t_121)].clone();
{ let __nm_s = t_119.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_151: Tstd_Tuple2_df67bd7f;
let mut t_152: Tstd_Tuple2_10f8778a;
let mut t_153: Arc<Vec<Tstd_Tuple2_10f8778a>>;
{ let __nm_s = t_120.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_134: Tstd_Map_3e2222ea;
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: Arc<String>;
let mut t_137: Tstd_Option_3ee93bd4;
let mut r_149: Tstd_Tuple2_32dfedd4;
let mut t_150: Tstrata_types_Json;
v_134 = __f0.clone();
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_strata_substrate_product_expressions_of__6b3d4d6b_k31ad8cd0();
t_137 = k_std_map_get_a108ffd7_u(t_135, v_134.clone(), t_136);
{ let __nm_s = t_137;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_138: Tstrata_types_Result_6525f067;
t_138 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_149 = Tstd_Tuple2_32dfedd4 { f_0: t_138, f_1: v_134 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_139: Tstrata_types_Json;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Arc<String>;
let mut t_145: Tstd_Tuple2_df67bd7f;
let mut t_146: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_147: Arc<String>;
let mut t_148: Tstd_Map_3e2222ea;
v_139 = __f0;
t_140 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5acd9a55();
t_141 = __nm_cat(a0.clone(), &*{t_140});
t_142 = __nm_cat(t_141, &*{t_120.f_0.clone()});
t_143 = k_strata_substrate_product_expressions_of__6b3d4d6b_kc4438e66();
t_144 = __nm_cat(t_142, &*{t_143});
t_145 = k_strata_substrate_product_text_to_ast_6607c626_u(v_139, t_144);
t_146 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_147 = k_strata_substrate_product_expressions_of__6b3d4d6b_k31ad8cd0();
t_148 = k_std_map_insert_a965dc39_u(t_146, v_134, t_147, t_145.f_1);
r_149 = Tstd_Tuple2_32dfedd4 { f_0: t_145.f_0, f_1: t_148 };
}
_ => {
__nm_trap();
}
}
}
t_150 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_149.f_1)) };
r_151 = Tstd_Tuple2_df67bd7f { f_0: r_149.f_0, f_1: t_150 };
}
_ => {
let mut t_125: Tstrata_types_Result_6525f067;
t_125 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_151 = Tstd_Tuple2_df67bd7f { f_0: t_125, f_1: t_120.f_1 };
}
}
}
t_152 = Tstd_Tuple2_10f8778a { f_0: t_120.f_0, f_1: r_151.f_1 };
t_153 = { let mut __t = t_119.f_1; let __v = t_152; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_157 = Tstd_Tuple2_47456d24 { f_0: r_151.f_0, f_1: t_153 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_154: Arc<String>;
let mut t_155: Tstrata_types_Result_6525f067;
let mut t_156: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_154 = __f0;
t_155 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_154)) };
t_156 = { let mut __t = t_119.f_1; let __v = t_120; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_157 = Tstd_Tuple2_47456d24 { f_0: t_155, f_1: t_156 };
}
_ => {
__nm_trap();
}
}
}
t_119 = r_157;
t_121 = (t_121).wrapping_add(1u64);
}
t_158 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_159 = k_std_map_of_entries_4c8f995d_u(t_158, t_119.f_1);
t_160 = Tstd_Tuple2_32dfedd4 { f_0: t_119.f_0, f_1: t_159 };
t_161 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_160.f_1)) };
r_162 = Tstd_Tuple2_df67bd7f { f_0: t_160.f_0, f_1: t_161 };
}
_ => {
let mut t_107: Tstrata_types_Result_6525f067;
t_107 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_162 = Tstd_Tuple2_df67bd7f { f_0: t_107, f_1: v_106 };
}
}
}
t_163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_164 = k_strata_substrate_product_expressions_of__6b3d4d6b_k4720e2d2();
t_165 = k_std_map_insert_a965dc39_u(t_163, r_100.f_1, t_164, r_162.f_1);
r_166 = Tstd_Tuple2_32dfedd4 { f_0: r_162.f_0, f_1: t_165 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_166.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_168: Tstrata_types_Result_6525f067;
t_168 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_171 = Tstd_Tuple2_32dfedd4 { f_0: t_168, f_1: r_166.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_169: Arc<String>;
let mut t_170: Tstrata_types_Result_6525f067;
v_169 = __f0;
t_170 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_169)) };
r_171 = Tstd_Tuple2_32dfedd4 { f_0: t_170, f_1: r_166.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_174 = r_171;
return r_174;
}

pub fn k_strata_substrate_product_expressions_of__8ceff3a7_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop6");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop6", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__8ceff3a7_u_k74d3b0ee();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop6", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop6", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__8ceff3a7_u_k74d3b0ee__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__8ceff3a7_u_k74d3b0ee() -> Arc<String> { __nm_konst(15259529028396368078u64, "k_strata_substrate_product_expressions_of__8ceff3a7_u_k74d3b0ee", k_strata_substrate_product_expressions_of__8ceff3a7_u_k74d3b0ee__nm_init) }

pub fn k_strata_substrate_product_expressions_of__8f6a53bf(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__8f6a53bf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea() -> Tstrata_types_Result_6525f067 { __nm_konst(7993753366357007565u64, "k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea", k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea__nm_init) }

fn k_strata_substrate_product_expressions_of__8f6a53bf_kc66c6244__nm_init() -> Arc<String> {
return Arc::new(String::from("when"));
}

pub fn k_strata_substrate_product_expressions_of__8f6a53bf_kc66c6244() -> Arc<String> { __nm_konst(5874696636516262131u64, "k_strata_substrate_product_expressions_of__8f6a53bf_kc66c6244", k_strata_substrate_product_expressions_of__8f6a53bf_kc66c6244__nm_init) }

fn k_strata_substrate_product_expressions_of__8f6a53bf_kc9a62cd5__nm_init() -> Arc<String> {
return Arc::new(String::from(".when"));
}

pub fn k_strata_substrate_product_expressions_of__8f6a53bf_kc9a62cd5() -> Arc<String> { __nm_konst(9097201343491617390u64, "k_strata_substrate_product_expressions_of__8f6a53bf_kc9a62cd5", k_strata_substrate_product_expressions_of__8f6a53bf_kc9a62cd5__nm_init) }

pub fn k_strata_substrate_product_expressions_of__8f6a53bf_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_26: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_25: Tstd_Tuple2_df67bd7f;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__8f6a53bf_kc66c6244();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
let mut t_16: Tstrata_types_Json;
t_15 = k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea();
t_16 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_25 = Tstd_Tuple2_df67bd7f { f_0: t_15, f_1: t_16 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_17: Tstrata_types_Json;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstd_Tuple2_df67bd7f;
let mut t_21: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_22: Arc<String>;
let mut t_23: Tstd_Map_3e2222ea;
let mut t_24: Tstrata_types_Json;
v_17 = __f0;
t_18 = k_strata_substrate_product_expressions_of__8f6a53bf_kc9a62cd5();
t_19 = __nm_cat(a0, &*{t_18});
t_20 = k_strata_substrate_product_text_to_ast_6607c626_u(v_17, t_19);
t_21 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_22 = k_strata_substrate_product_expressions_of__8f6a53bf_kc66c6244();
t_23 = k_std_map_insert_a965dc39_u(t_21, v_11, t_22, t_20.f_1);
t_24 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_23)) };
r_25 = Tstd_Tuple2_df67bd7f { f_0: t_20.f_0, f_1: t_24 };
}
_ => {
__nm_trap();
}
}
}
r_26 = r_25;
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea();
r_26 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_26;
}

pub fn k_strata_substrate_product_expressions_of__9e906497(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__9e906497_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__9e906497_k016b0910__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__9e906497_k016b0910() -> Tstd_Tuple2_47456d24 { __nm_konst(7635213684003840565u64, "k_strata_substrate_product_expressions_of__9e906497_k016b0910", k_strata_substrate_product_expressions_of__9e906497_k016b0910__nm_init) }

fn k_strata_substrate_product_expressions_of__9e906497_k2eff4bd0__nm_init() -> Arc<String> {
return Arc::new(String::from("run_key"));
}

pub fn k_strata_substrate_product_expressions_of__9e906497_k2eff4bd0() -> Arc<String> { __nm_konst(18348122762918328829u64, "k_strata_substrate_product_expressions_of__9e906497_k2eff4bd0", k_strata_substrate_product_expressions_of__9e906497_k2eff4bd0__nm_init) }

fn k_strata_substrate_product_expressions_of__9e906497_k3e1d6aa2__nm_init() -> Arc<String> {
return Arc::new(String::from(".run_key"));
}

pub fn k_strata_substrate_product_expressions_of__9e906497_k3e1d6aa2() -> Arc<String> { __nm_konst(1624032545966156591u64, "k_strata_substrate_product_expressions_of__9e906497_k3e1d6aa2", k_strata_substrate_product_expressions_of__9e906497_k3e1d6aa2__nm_init) }

fn k_strata_substrate_product_expressions_of__9e906497_k3e77594e__nm_init() -> Arc<String> {
return Arc::new(String::from("steps"));
}

pub fn k_strata_substrate_product_expressions_of__9e906497_k3e77594e() -> Arc<String> { __nm_konst(10109721626062873796u64, "k_strata_substrate_product_expressions_of__9e906497_k3e77594e", k_strata_substrate_product_expressions_of__9e906497_k3e77594e__nm_init) }

fn k_strata_substrate_product_expressions_of__9e906497_k8f185702__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__9e906497_k8f185702() -> Tstrata_types_Result_6525f067 { __nm_konst(150309353224318435u64, "k_strata_substrate_product_expressions_of__9e906497_k8f185702", k_strata_substrate_product_expressions_of__9e906497_k8f185702__nm_init) }

fn k_strata_substrate_product_expressions_of__9e906497_ka05f2d63__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__9e906497_ka05f2d63() -> Arc<String> { __nm_konst(4255679466340124399u64, "k_strata_substrate_product_expressions_of__9e906497_ka05f2d63", k_strata_substrate_product_expressions_of__9e906497_ka05f2d63__nm_init) }

fn k_strata_substrate_product_expressions_of__9e906497_kd38b854e__nm_init() -> Arc<String> {
return Arc::new(String::from("action"));
}

pub fn k_strata_substrate_product_expressions_of__9e906497_kd38b854e() -> Arc<String> { __nm_konst(15908872578768797411u64, "k_strata_substrate_product_expressions_of__9e906497_kd38b854e", k_strata_substrate_product_expressions_of__9e906497_kd38b854e__nm_init) }

pub fn k_strata_substrate_product_expressions_of__9e906497_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_97: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_23: Tstd_Tuple2_32dfedd4;
let mut r_95: Tstd_Tuple2_32dfedd4;
let mut t_96: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__9e906497_k2eff4bd0();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
t_15 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_23 = Tstd_Tuple2_32dfedd4 { f_0: t_15, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Tstd_Tuple2_df67bd7f;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<String>;
let mut t_22: Tstd_Map_3e2222ea;
v_16 = __f0;
t_17 = k_strata_substrate_product_expressions_of__9e906497_k3e1d6aa2();
t_18 = __nm_cat(a0.clone(), &*{t_17});
t_19 = k_strata_substrate_product_text_to_ast_6607c626_u(v_16, t_18);
t_20 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_21 = k_strata_substrate_product_expressions_of__9e906497_k2eff4bd0();
t_22 = k_std_map_insert_a965dc39_u(t_20, v_11, t_21, t_19.f_1);
r_23 = Tstd_Tuple2_32dfedd4 { f_0: t_19.f_0, f_1: t_22 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_23.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Arc<String>;
let mut t_27: Tstd_Option_3ee93bd4;
let mut r_87: Tstd_Tuple2_32dfedd4;
let mut r_92: Tstd_Tuple2_32dfedd4;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_strata_substrate_product_expressions_of__9e906497_k3e77594e();
t_27 = k_std_map_get_a108ffd7_u(t_25, r_23.f_1.clone(), t_26);
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_28: Tstrata_types_Result_6525f067;
t_28 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_87 = Tstd_Tuple2_32dfedd4 { f_0: t_28, f_1: r_23.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_29: Tstrata_types_Json;
let mut r_83: Tstd_Tuple2_df67bd7f;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Arc<String>;
let mut t_86: Tstd_Map_3e2222ea;
v_29 = __f0;
{ let __nm_s = v_29.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut t_40: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_41: Tstd_Tuple2_47456d24;
let mut t_42: Tstd_Tuple2_47456d24;
let mut t_44: u64;
let mut t_45: u64;
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Tstd_Map_3e2222ea;
let mut t_81: Tstd_Tuple2_32dfedd4;
let mut t_82: Tstrata_types_Json;
v_39 = __f0.clone();
t_40 = k_std_map_entries_cdcfb600(v_39);
t_41 = k_strata_substrate_product_expressions_of__9e906497_k016b0910();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.substrate.product.expressions_of_automation");
let mut t_43: Tstd_Tuple2_10f8778a;
let mut r_78: Tstd_Tuple2_47456d24;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_72: Tstd_Tuple2_df67bd7f;
let mut t_73: Tstd_Tuple2_10f8778a;
let mut t_74: Arc<Vec<Tstd_Tuple2_10f8778a>>;
{ let __nm_s = t_43.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_57: Tstd_Map_3e2222ea;
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Arc<String>;
let mut t_60: Tstd_Option_3ee93bd4;
let mut r_70: Tstd_Tuple2_32dfedd4;
let mut t_71: Tstrata_types_Json;
v_57 = __f0.clone();
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_strata_substrate_product_expressions_of__9e906497_kd38b854e();
t_60 = k_std_map_get_a108ffd7_u(t_58, v_57.clone(), t_59);
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_61: Tstrata_types_Result_6525f067;
t_61 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_70 = Tstd_Tuple2_32dfedd4 { f_0: t_61, f_1: v_57 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_62: Tstrata_types_Json;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstd_Tuple2_df67bd7f;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_68: Arc<String>;
let mut t_69: Tstd_Map_3e2222ea;
v_62 = __f0;
t_63 = k_strata_substrate_product_expressions_of__9e906497_ka05f2d63();
t_64 = __nm_cat(a0.clone(), &*{t_63});
t_65 = __nm_cat(t_64, &*{t_43.f_0.clone()});
t_66 = k_strata_substrate_product_expressions_of__f2894fa0_u(v_62, t_65, 0u8);
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = k_strata_substrate_product_expressions_of__9e906497_kd38b854e();
t_69 = k_std_map_insert_a965dc39_u(t_67, v_57, t_68, t_66.f_1);
r_70 = Tstd_Tuple2_32dfedd4 { f_0: t_66.f_0, f_1: t_69 };
}
_ => {
__nm_trap();
}
}
}
t_71 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_70.f_1)) };
r_72 = Tstd_Tuple2_df67bd7f { f_0: r_70.f_0, f_1: t_71 };
}
_ => {
let mut t_48: Tstrata_types_Result_6525f067;
t_48 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_72 = Tstd_Tuple2_df67bd7f { f_0: t_48, f_1: t_43.f_1 };
}
}
}
t_73 = Tstd_Tuple2_10f8778a { f_0: t_43.f_0, f_1: r_72.f_1 };
t_74 = { let mut __t = t_42.f_1; let __v = t_73; __nm_push("strata.substrate.product.expressions_of_automation", &mut __t, __v); __t };
r_78 = Tstd_Tuple2_47456d24 { f_0: r_72.f_0, f_1: t_74 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_75: Arc<String>;
let mut t_76: Tstrata_types_Result_6525f067;
let mut t_77: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_75 = __f0;
t_76 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_75)) };
t_77 = { let mut __t = t_42.f_1; let __v = t_43; __nm_push("strata.substrate.product.expressions_of_automation", &mut __t, __v); __t };
r_78 = Tstd_Tuple2_47456d24 { f_0: t_76, f_1: t_77 };
}
_ => {
__nm_trap();
}
}
}
t_42 = r_78;
t_44 = (t_44).wrapping_add(1u64);
}
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_std_map_of_entries_4c8f995d_u(t_79, t_42.f_1);
t_81 = Tstd_Tuple2_32dfedd4 { f_0: t_42.f_0, f_1: t_80 };
t_82 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_81.f_1)) };
r_83 = Tstd_Tuple2_df67bd7f { f_0: t_81.f_0, f_1: t_82 };
}
_ => {
let mut t_30: Tstrata_types_Result_6525f067;
t_30 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_83 = Tstd_Tuple2_df67bd7f { f_0: t_30, f_1: v_29 };
}
}
}
t_84 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_85 = k_strata_substrate_product_expressions_of__9e906497_k3e77594e();
t_86 = k_std_map_insert_a965dc39_u(t_84, r_23.f_1, t_85, r_83.f_1);
r_87 = Tstd_Tuple2_32dfedd4 { f_0: r_83.f_0, f_1: t_86 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_87.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_89: Tstrata_types_Result_6525f067;
t_89 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_92 = Tstd_Tuple2_32dfedd4 { f_0: t_89, f_1: r_87.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_90: Arc<String>;
let mut t_91: Tstrata_types_Result_6525f067;
v_90 = __f0;
t_91 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_90)) };
r_92 = Tstd_Tuple2_32dfedd4 { f_0: t_91, f_1: r_87.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_95 = r_92;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Tstrata_types_Result_6525f067;
v_93 = __f0;
t_94 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_93)) };
r_95 = Tstd_Tuple2_32dfedd4 { f_0: t_94, f_1: r_23.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_96 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_95.f_1)) };
r_97 = Tstd_Tuple2_df67bd7f { f_0: r_95.f_0, f_1: t_96 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_97 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_97;
}

pub fn k_strata_substrate_product_expressions_of__a0398e8e(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__a0398e8e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__a0398e8e_k1979b391__nm_init() -> Arc<String> {
return Arc::new(String::from("filter"));
}

pub fn k_strata_substrate_product_expressions_of__a0398e8e_k1979b391() -> Arc<String> { __nm_konst(1139449023109117031u64, "k_strata_substrate_product_expressions_of__a0398e8e_k1979b391", k_strata_substrate_product_expressions_of__a0398e8e_k1979b391__nm_init) }

fn k_strata_substrate_product_expressions_of__a0398e8e_k1c921535__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__a0398e8e_k1c921535() -> Arc<String> { __nm_konst(14307112845100525193u64, "k_strata_substrate_product_expressions_of__a0398e8e_k1c921535", k_strata_substrate_product_expressions_of__a0398e8e_k1c921535__nm_init) }

fn k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f() -> Tstrata_types_Result_6525f067 { __nm_konst(12613311648075914529u64, "k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f", k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f__nm_init) }

pub fn k_strata_substrate_product_expressions_of__a0398e8e_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_27: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_25: Tstd_Tuple2_32dfedd4;
let mut t_26: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__a0398e8e_k1979b391();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
t_15 = k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f();
r_25 = Tstd_Tuple2_32dfedd4 { f_0: t_15, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstd_Tuple2_df67bd7f;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<String>;
let mut t_24: Tstd_Map_3e2222ea;
v_16 = __f0;
t_17 = k_strata_substrate_product_expressions_of__a0398e8e_k1c921535();
t_18 = __nm_cat(a0, &*{t_17});
t_19 = k_strata_substrate_product_expressions_of__a0398e8e_k1979b391();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_substrate_product_text_to_ast_6607c626_u(v_16, t_20);
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_substrate_product_expressions_of__a0398e8e_k1979b391();
t_24 = k_std_map_insert_a965dc39_u(t_22, v_11, t_23, t_21.f_1);
r_25 = Tstd_Tuple2_32dfedd4 { f_0: t_21.f_0, f_1: t_24 };
}
_ => {
__nm_trap();
}
}
}
t_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_25.f_1)) };
r_27 = Tstd_Tuple2_df67bd7f { f_0: r_25.f_0, f_1: t_26 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f();
r_27 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_27;
}

pub fn k_strata_substrate_product_expressions_of__a0c016cb_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop4");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop4", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__a0c016cb_u_kd5fe6310();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop4", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop4", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__a0c016cb_u_kd5fe6310__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__a0c016cb_u_kd5fe6310() -> Arc<String> { __nm_konst(17443187572208181514u64, "k_strata_substrate_product_expressions_of__a0c016cb_u_kd5fe6310", k_strata_substrate_product_expressions_of__a0c016cb_u_kd5fe6310__nm_init) }

pub fn k_strata_substrate_product_expressions_of__a46447ed(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__a46447ed_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3__nm_init() -> Arc<String> {
return Arc::new(String::from("steps"));
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3() -> Arc<String> { __nm_konst(15376015601288181762u64, "k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3", k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3__nm_init) }

fn k_strata_substrate_product_expressions_of__a46447ed_k9a028668__nm_init() -> Arc<String> {
return Arc::new(String::from("conditions"));
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_k9a028668() -> Arc<String> { __nm_konst(9181937976880814631u64, "k_strata_substrate_product_expressions_of__a46447ed_k9a028668", k_strata_substrate_product_expressions_of__a46447ed_k9a028668__nm_init) }

fn k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f() -> Tstrata_types_Result_6525f067 { __nm_konst(1257168810192359134u64, "k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f", k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f__nm_init) }

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_292: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_292 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o0(v_11, a0);
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
r_292 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_292;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o0(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_291: Tstd_Tuple2_df67bd7f;
let mut r_292: Tstd_Tuple2_df67bd7f;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__a46447ed_k9a028668();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_291 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o1(v_11, a0);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_47: Tstrata_types_Json;
v_47 = __f0;
r_291 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o2(v_47, v_11, a0);
}
_ => {
__nm_trap();
}
}
}
r_292 = r_291;
return r_292;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o1(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Arc<String>;
let mut t_17: Tstd_Option_3ee93bd4;
let mut r_46: Tstd_Tuple2_df67bd7f;
let mut r_291: Tstd_Tuple2_df67bd7f;
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_17 = k_std_map_get_a108ffd7_u(t_15, v_11.clone(), t_16);
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_18: Tstrata_types_Result_6525f067;
let mut t_19: Tstrata_types_Json;
t_18 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_19 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_46 = Tstd_Tuple2_df67bd7f { f_0: t_18, f_1: t_19 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_20: Tstrata_types_Json;
let mut r_45: Tstd_Tuple2_df67bd7f;
v_20 = __f0;
{ let __nm_s = v_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_32: Arc<Vec<Tstrata_types_Json>>;
let mut t_33: Big;
let mut t_34: Tstrata_types_Result_6525f067;
let mut t_35: Tstd_Tuple2_fb7c312f;
let mut t_36: Tstd_Tuple2_fb7c312f;
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_Json;
let mut t_40: Tstd_Map_3e2222ea;
let mut t_41: Tstrata_types_Json;
v_32 = __f0;
t_33 = Big::S(0i64);
t_34 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_35 = Tstd_Tuple2_fb7c312f { f_0: t_34, f_1: v_32 };
t_36 = k_strata_substrate_product_expressions_of__196b24e6_u(a0, t_33, t_35);
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_39 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_36.f_1)) };
t_40 = k_std_map_insert_a965dc39_u(t_37, v_11, t_38, t_39);
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_40)) };
r_45 = Tstd_Tuple2_df67bd7f { f_0: t_36.f_0, f_1: t_41 };
}
_ => {
let mut t_21: Tstrata_types_Result_6525f067;
let mut t_22: Tstrata_types_Json;
t_21 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_45 = Tstd_Tuple2_df67bd7f { f_0: t_21, f_1: t_22 };
}
}
}
r_46 = r_45;
}
_ => {
__nm_trap();
}
}
}
r_291 = r_46;
return r_291;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o2(mut v_47: Tstrata_types_Json, mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_290: Tstd_Tuple2_df67bd7f;
let mut r_291: Tstd_Tuple2_df67bd7f;
{ let __nm_s = v_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_290 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o3(v_11, a0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
r_290 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o4(v_11, a0);
}
__nm_Tstrata_types_Json::C2(__f0) => {
r_290 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o5(v_11, a0);
}
__nm_Tstrata_types_Json::C3(__f0) => {
r_290 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o6(v_11, a0);
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_179: Arc<Vec<Tstrata_types_Json>>;
v_179 = __f0;
r_290 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o7(v_179, a0, v_11);
}
__nm_Tstrata_types_Json::C5(__f0) => {
r_290 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o8(v_11, a0);
}
_ => {
__nm_trap();
}
}
}
r_291 = r_290;
return r_291;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o3(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Arc<String>;
let mut t_50: Tstd_Option_3ee93bd4;
let mut r_79: Tstd_Tuple2_df67bd7f;
let mut r_290: Tstd_Tuple2_df67bd7f;
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_50 = k_std_map_get_a108ffd7_u(t_48, v_11.clone(), t_49);
{ let __nm_s = t_50;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_51: Tstrata_types_Result_6525f067;
let mut t_52: Tstrata_types_Json;
t_51 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_52 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_79 = Tstd_Tuple2_df67bd7f { f_0: t_51, f_1: t_52 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_53: Tstrata_types_Json;
let mut r_78: Tstd_Tuple2_df67bd7f;
v_53 = __f0;
{ let __nm_s = v_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_65: Arc<Vec<Tstrata_types_Json>>;
let mut t_66: Big;
let mut t_67: Tstrata_types_Result_6525f067;
let mut t_68: Tstd_Tuple2_fb7c312f;
let mut t_69: Tstd_Tuple2_fb7c312f;
let mut t_70: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_types_Json;
let mut t_73: Tstd_Map_3e2222ea;
let mut t_74: Tstrata_types_Json;
v_65 = __f0;
t_66 = Big::S(0i64);
t_67 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_68 = Tstd_Tuple2_fb7c312f { f_0: t_67, f_1: v_65 };
t_69 = k_strata_substrate_product_expressions_of__a7e12bb5_u(a0, t_66, t_68);
t_70 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_71 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_72 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_69.f_1)) };
t_73 = k_std_map_insert_a965dc39_u(t_70, v_11, t_71, t_72);
t_74 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_73)) };
r_78 = Tstd_Tuple2_df67bd7f { f_0: t_69.f_0, f_1: t_74 };
}
_ => {
let mut t_54: Tstrata_types_Result_6525f067;
let mut t_55: Tstrata_types_Json;
t_54 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_55 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_78 = Tstd_Tuple2_df67bd7f { f_0: t_54, f_1: t_55 };
}
}
}
r_79 = r_78;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_79;
return r_290;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o4(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_81: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_82: Arc<String>;
let mut t_83: Tstd_Option_3ee93bd4;
let mut r_112: Tstd_Tuple2_df67bd7f;
let mut r_290: Tstd_Tuple2_df67bd7f;
t_81 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_82 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_83 = k_std_map_get_a108ffd7_u(t_81, v_11.clone(), t_82);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_84: Tstrata_types_Result_6525f067;
let mut t_85: Tstrata_types_Json;
t_84 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_85 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_112 = Tstd_Tuple2_df67bd7f { f_0: t_84, f_1: t_85 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_86: Tstrata_types_Json;
let mut r_111: Tstd_Tuple2_df67bd7f;
v_86 = __f0;
{ let __nm_s = v_86;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_98: Arc<Vec<Tstrata_types_Json>>;
let mut t_99: Big;
let mut t_100: Tstrata_types_Result_6525f067;
let mut t_101: Tstd_Tuple2_fb7c312f;
let mut t_102: Tstd_Tuple2_fb7c312f;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<String>;
let mut t_105: Tstrata_types_Json;
let mut t_106: Tstd_Map_3e2222ea;
let mut t_107: Tstrata_types_Json;
v_98 = __f0;
t_99 = Big::S(0i64);
t_100 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_101 = Tstd_Tuple2_fb7c312f { f_0: t_100, f_1: v_98 };
t_102 = k_strata_substrate_product_expressions_of__61a3ed00_u(a0, t_99, t_101);
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_105 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_102.f_1)) };
t_106 = k_std_map_insert_a965dc39_u(t_103, v_11, t_104, t_105);
t_107 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_106)) };
r_111 = Tstd_Tuple2_df67bd7f { f_0: t_102.f_0, f_1: t_107 };
}
_ => {
let mut t_87: Tstrata_types_Result_6525f067;
let mut t_88: Tstrata_types_Json;
t_87 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_88 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_111 = Tstd_Tuple2_df67bd7f { f_0: t_87, f_1: t_88 };
}
}
}
r_112 = r_111;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_112;
return r_290;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o5(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_115: Arc<String>;
let mut t_116: Tstd_Option_3ee93bd4;
let mut r_145: Tstd_Tuple2_df67bd7f;
let mut r_290: Tstd_Tuple2_df67bd7f;
t_114 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_115 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_116 = k_std_map_get_a108ffd7_u(t_114, v_11.clone(), t_115);
{ let __nm_s = t_116;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_117: Tstrata_types_Result_6525f067;
let mut t_118: Tstrata_types_Json;
t_117 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_118 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_145 = Tstd_Tuple2_df67bd7f { f_0: t_117, f_1: t_118 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_119: Tstrata_types_Json;
let mut r_144: Tstd_Tuple2_df67bd7f;
v_119 = __f0;
{ let __nm_s = v_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_131: Arc<Vec<Tstrata_types_Json>>;
let mut t_132: Big;
let mut t_133: Tstrata_types_Result_6525f067;
let mut t_134: Tstd_Tuple2_fb7c312f;
let mut t_135: Tstd_Tuple2_fb7c312f;
let mut t_136: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_137: Arc<String>;
let mut t_138: Tstrata_types_Json;
let mut t_139: Tstd_Map_3e2222ea;
let mut t_140: Tstrata_types_Json;
v_131 = __f0;
t_132 = Big::S(0i64);
t_133 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_134 = Tstd_Tuple2_fb7c312f { f_0: t_133, f_1: v_131 };
t_135 = k_strata_substrate_product_expressions_of__58ce6f37_u(a0, t_132, t_134);
t_136 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_137 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_138 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_135.f_1)) };
t_139 = k_std_map_insert_a965dc39_u(t_136, v_11, t_137, t_138);
t_140 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_139)) };
r_144 = Tstd_Tuple2_df67bd7f { f_0: t_135.f_0, f_1: t_140 };
}
_ => {
let mut t_120: Tstrata_types_Result_6525f067;
let mut t_121: Tstrata_types_Json;
t_120 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_121 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_144 = Tstd_Tuple2_df67bd7f { f_0: t_120, f_1: t_121 };
}
}
}
r_145 = r_144;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_145;
return r_290;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o6(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_148: Arc<String>;
let mut t_149: Tstd_Option_3ee93bd4;
let mut r_178: Tstd_Tuple2_df67bd7f;
let mut r_290: Tstd_Tuple2_df67bd7f;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_149 = k_std_map_get_a108ffd7_u(t_147, v_11.clone(), t_148);
{ let __nm_s = t_149;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_150: Tstrata_types_Result_6525f067;
let mut t_151: Tstrata_types_Json;
t_150 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_151 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_178 = Tstd_Tuple2_df67bd7f { f_0: t_150, f_1: t_151 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_152: Tstrata_types_Json;
let mut r_177: Tstd_Tuple2_df67bd7f;
v_152 = __f0;
{ let __nm_s = v_152;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_164: Arc<Vec<Tstrata_types_Json>>;
let mut t_165: Big;
let mut t_166: Tstrata_types_Result_6525f067;
let mut t_167: Tstd_Tuple2_fb7c312f;
let mut t_168: Tstd_Tuple2_fb7c312f;
let mut t_169: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_170: Arc<String>;
let mut t_171: Tstrata_types_Json;
let mut t_172: Tstd_Map_3e2222ea;
let mut t_173: Tstrata_types_Json;
v_164 = __f0;
t_165 = Big::S(0i64);
t_166 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_167 = Tstd_Tuple2_fb7c312f { f_0: t_166, f_1: v_164 };
t_168 = k_strata_substrate_product_expressions_of__a0c016cb_u(a0, t_165, t_167);
t_169 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_170 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_171 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_168.f_1)) };
t_172 = k_std_map_insert_a965dc39_u(t_169, v_11, t_170, t_171);
t_173 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_172)) };
r_177 = Tstd_Tuple2_df67bd7f { f_0: t_168.f_0, f_1: t_173 };
}
_ => {
let mut t_153: Tstrata_types_Result_6525f067;
let mut t_154: Tstrata_types_Json;
t_153 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_154 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_177 = Tstd_Tuple2_df67bd7f { f_0: t_153, f_1: t_154 };
}
}
}
r_178 = r_177;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_178;
return r_290;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o7(mut v_179: Arc<Vec<Tstrata_types_Json>>, mut a0: Arc<String>, mut v_11: Tstd_Map_3e2222ea) -> Tstd_Tuple2_df67bd7f {
let mut t_180: Big;
let mut t_181: Tstrata_types_Result_6525f067;
let mut t_182: Tstd_Tuple2_fb7c312f;
let mut t_183: Tstd_Tuple2_fb7c312f;
let mut r_256: Tstd_Tuple2_df67bd7f;
let mut r_290: Tstd_Tuple2_df67bd7f;
t_180 = Big::S(0i64);
t_181 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_182 = Tstd_Tuple2_fb7c312f { f_0: t_181, f_1: v_179 };
t_183 = k_strata_substrate_product_expressions_of__3472f997_u(a0.clone(), t_180, t_182);
{ let __nm_s = t_183.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_185: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_186: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_187: Arc<String>;
let mut t_188: Tstrata_types_Json;
let mut t_189: Tstd_Map_3e2222ea;
let mut t_190: Arc<String>;
let mut t_191: Tstd_Option_3ee93bd4;
let mut r_248: Tstd_Tuple2_df67bd7f;
t_185 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_186 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_187 = k_strata_substrate_product_expressions_of__a46447ed_k9a028668();
t_188 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_183.f_1.clone())) };
t_189 = k_std_map_insert_a965dc39_u(t_186, v_11.clone(), t_187, t_188);
t_190 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_191 = k_std_map_get_a108ffd7_u(t_185, t_189, t_190);
{ let __nm_s = t_191;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_192: Tstrata_types_Result_6525f067;
let mut t_193: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_194: Arc<String>;
let mut t_195: Tstrata_types_Json;
let mut t_196: Tstd_Map_3e2222ea;
let mut t_197: Tstrata_types_Json;
t_192 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_193 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_194 = k_strata_substrate_product_expressions_of__a46447ed_k9a028668();
t_195 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_183.f_1)) };
t_196 = k_std_map_insert_a965dc39_u(t_193, v_11, t_194, t_195);
t_197 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_196)) };
r_248 = Tstd_Tuple2_df67bd7f { f_0: t_192, f_1: t_197 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_198: Tstrata_types_Json;
let mut r_247: Tstd_Tuple2_df67bd7f;
v_198 = __f0;
{ let __nm_s = v_198;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_226: Arc<Vec<Tstrata_types_Json>>;
let mut t_227: Big;
let mut t_228: Tstrata_types_Result_6525f067;
let mut t_229: Tstd_Tuple2_fb7c312f;
let mut t_230: Tstd_Tuple2_fb7c312f;
let mut t_231: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_232: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_233: Arc<String>;
let mut t_234: Tstrata_types_Json;
let mut t_235: Tstd_Map_3e2222ea;
let mut t_236: Arc<String>;
let mut t_237: Tstrata_types_Json;
let mut t_238: Tstd_Map_3e2222ea;
let mut t_239: Tstrata_types_Json;
v_226 = __f0;
t_227 = Big::S(0i64);
t_228 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_229 = Tstd_Tuple2_fb7c312f { f_0: t_228, f_1: v_226 };
t_230 = k_strata_substrate_product_expressions_of__8ceff3a7_u(a0, t_227, t_229);
t_231 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_232 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_233 = k_strata_substrate_product_expressions_of__a46447ed_k9a028668();
t_234 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_183.f_1)) };
t_235 = k_std_map_insert_a965dc39_u(t_232, v_11, t_233, t_234);
t_236 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_237 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_230.f_1)) };
t_238 = k_std_map_insert_a965dc39_u(t_231, t_235, t_236, t_237);
t_239 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_238)) };
r_247 = Tstd_Tuple2_df67bd7f { f_0: t_230.f_0, f_1: t_239 };
}
_ => {
let mut t_199: Tstrata_types_Result_6525f067;
let mut t_200: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_201: Arc<String>;
let mut t_202: Tstrata_types_Json;
let mut t_203: Tstd_Map_3e2222ea;
let mut t_204: Tstrata_types_Json;
t_199 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_200 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_201 = k_strata_substrate_product_expressions_of__a46447ed_k9a028668();
t_202 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_183.f_1)) };
t_203 = k_std_map_insert_a965dc39_u(t_200, v_11, t_201, t_202);
t_204 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_203)) };
r_247 = Tstd_Tuple2_df67bd7f { f_0: t_199, f_1: t_204 };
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
r_256 = r_248;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_249: Arc<String>;
let mut t_250: Tstrata_types_Result_6525f067;
let mut t_251: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_252: Arc<String>;
let mut t_253: Tstrata_types_Json;
let mut t_254: Tstd_Map_3e2222ea;
let mut t_255: Tstrata_types_Json;
v_249 = __f0;
t_250 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_249)) };
t_251 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_252 = k_strata_substrate_product_expressions_of__a46447ed_k9a028668();
t_253 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_183.f_1)) };
t_254 = k_std_map_insert_a965dc39_u(t_251, v_11, t_252, t_253);
t_255 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_254)) };
r_256 = Tstd_Tuple2_df67bd7f { f_0: t_250, f_1: t_255 };
}
_ => {
__nm_trap();
}
}
}
r_290 = r_256;
return r_290;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o8(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_258: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_259: Arc<String>;
let mut t_260: Tstd_Option_3ee93bd4;
let mut r_289: Tstd_Tuple2_df67bd7f;
let mut r_290: Tstd_Tuple2_df67bd7f;
t_258 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_259 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_260 = k_std_map_get_a108ffd7_u(t_258, v_11.clone(), t_259);
{ let __nm_s = t_260;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_261: Tstrata_types_Result_6525f067;
let mut t_262: Tstrata_types_Json;
t_261 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_262 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_289 = Tstd_Tuple2_df67bd7f { f_0: t_261, f_1: t_262 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_263: Tstrata_types_Json;
let mut r_288: Tstd_Tuple2_df67bd7f;
v_263 = __f0;
{ let __nm_s = v_263;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_275: Arc<Vec<Tstrata_types_Json>>;
let mut t_276: Big;
let mut t_277: Tstrata_types_Result_6525f067;
let mut t_278: Tstd_Tuple2_fb7c312f;
let mut t_279: Tstd_Tuple2_fb7c312f;
let mut t_280: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_281: Arc<String>;
let mut t_282: Tstrata_types_Json;
let mut t_283: Tstd_Map_3e2222ea;
let mut t_284: Tstrata_types_Json;
v_275 = __f0;
t_276 = Big::S(0i64);
t_277 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_278 = Tstd_Tuple2_fb7c312f { f_0: t_277, f_1: v_275 };
t_279 = k_strata_substrate_product_expressions_of__66733446_u(a0, t_276, t_278);
t_280 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_281 = k_strata_substrate_product_expressions_of__a46447ed_k8cd7bfc3();
t_282 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_279.f_1)) };
t_283 = k_std_map_insert_a965dc39_u(t_280, v_11, t_281, t_282);
t_284 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_283)) };
r_288 = Tstd_Tuple2_df67bd7f { f_0: t_279.f_0, f_1: t_284 };
}
_ => {
let mut t_264: Tstrata_types_Result_6525f067;
let mut t_265: Tstrata_types_Json;
t_264 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_265 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_288 = Tstd_Tuple2_df67bd7f { f_0: t_264, f_1: t_265 };
}
}
}
r_289 = r_288;
}
_ => {
__nm_trap();
}
}
}
r_290 = r_289;
return r_290;
}

pub fn k_strata_substrate_product_expressions_of__a7e12bb5_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop1");
let mut t_0: Big;
let mut t_1: u8;
let mut r_19: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstd_Tuple2_df67bd7f;
let mut t_10: Big;
let mut t_11: Arc<Vec<Tstrata_types_Json>>;
let mut x_12: Tstd_Tuple2_fb7c312f;
let mut r_15: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop1", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = k_strata_substrate_product_expressions_of__a7e12bb5_u_k48969e2d();
t_6 = __nm_cat(a0.clone(), &*{t_5});
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_8, 1u8);
t_10 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_10, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop1", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_11 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_9.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop1", &mut __t, __i, __v); __t };
x_12 = Tstd_Tuple2_fb7c312f { f_0: t_9.f_0, f_1: t_11 };
{ let __nm_s = x_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_15 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_15 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_15) != 0 {
let mut t_16: Big;
let mut t_17: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_16 = Big::S(1i64);
t_17 = __nm_badd(a1, t_16);
tcp_a0 = a0;
tcp_a1 = t_17;
tcp_a2 = x_12;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_18 = x_12;
}
r_19 = r_18;
} else {
r_19 = a2;
}
return r_19;
}
}

fn k_strata_substrate_product_expressions_of__a7e12bb5_u_k48969e2d__nm_init() -> Arc<String> {
return Arc::new(String::from(".step "));
}

pub fn k_strata_substrate_product_expressions_of__a7e12bb5_u_k48969e2d() -> Arc<String> { __nm_konst(11716609455238438517u64, "k_strata_substrate_product_expressions_of__a7e12bb5_u_k48969e2d", k_strata_substrate_product_expressions_of__a7e12bb5_u_k48969e2d__nm_init) }

pub fn k_strata_substrate_product_expressions_of__ad0ccc06(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__ad0ccc06_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__ad0ccc06_k5e052d06__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__ad0ccc06_k5e052d06() -> Arc<String> { __nm_konst(8408096630651935937u64, "k_strata_substrate_product_expressions_of__ad0ccc06_k5e052d06", k_strata_substrate_product_expressions_of__ad0ccc06_k5e052d06__nm_init) }

fn k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366() -> Arc<String> { __nm_konst(10749379894174283151u64, "k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366", k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366__nm_init) }

fn k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049() -> Tstrata_types_Result_6525f067 { __nm_konst(15277141165640730918u64, "k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049", k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049__nm_init) }

pub fn k_strata_substrate_product_expressions_of__ad0ccc06_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_27: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_25: Tstd_Tuple2_32dfedd4;
let mut t_26: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
t_15 = k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049();
r_25 = Tstd_Tuple2_32dfedd4 { f_0: t_15, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstd_Tuple2_df67bd7f;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<String>;
let mut t_24: Tstd_Map_3e2222ea;
v_16 = __f0;
t_17 = k_strata_substrate_product_expressions_of__ad0ccc06_k5e052d06();
t_18 = __nm_cat(a0, &*{t_17});
t_19 = k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_substrate_product_text_to_ast_6607c626_u(v_16, t_20);
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_substrate_product_expressions_of__ad0ccc06_k7bedf366();
t_24 = k_std_map_insert_a965dc39_u(t_22, v_11, t_23, t_21.f_1);
r_25 = Tstd_Tuple2_32dfedd4 { f_0: t_21.f_0, f_1: t_24 };
}
_ => {
__nm_trap();
}
}
}
t_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_25.f_1)) };
r_27 = Tstd_Tuple2_df67bd7f { f_0: r_25.f_0, f_1: t_26 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049();
r_27 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_27;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>, mut a2: u8) -> Tstd_Tuple2_df67bd7f {
let mut r_1398: Tstd_Tuple2_df67bd7f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
v_9 = __f0.clone();
r_1398 = k_strata_substrate_product_expressions_of__f2894fa0_u_o0(v_9, a2, a1);
}
_ => {
let mut t_0: Tstrata_types_Result_6525f067;
t_0 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1398 = Tstd_Tuple2_df67bd7f { f_0: t_0, f_1: a0 };
}
}
}
return r_1398;
}

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1() -> Arc<String> { __nm_konst(12874576591599261639u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1", k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586__nm_init() -> Arc<String> {
return Arc::new(String::from("reference"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586() -> Arc<String> { __nm_konst(15270335685226503211u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586", k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30__nm_init() -> Arc<String> {
return Arc::new(String::from("unmatched"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30() -> Arc<String> { __nm_konst(13616858010855809651u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30", k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558__nm_init() -> Arc<String> {
return Arc::new(String::from("at"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558() -> Arc<String> { __nm_konst(5300631539718345334u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558", k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k31973c69__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedger"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k31973c69() -> Arc<String> { __nm_konst(11839268585426423223u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k31973c69", k_strata_substrate_product_expressions_of__f2894fa0_u_k31973c69__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k3764b246__nm_init() -> Arc<String> {
return Arc::new(String::from("UpdateRecord"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k3764b246() -> Arc<String> { __nm_konst(2801490230036461291u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k3764b246", k_strata_substrate_product_expressions_of__f2894fa0_u_k3764b246__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k39162f4b__nm_init() -> Arc<String> {
return Arc::new(String::from("ReverseLedgerTransaction"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k39162f4b() -> Arc<String> { __nm_konst(9071241589676637109u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k39162f4b", k_strata_substrate_product_expressions_of__f2894fa0_u_k39162f4b__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3__nm_init() -> Arc<String> {
return Arc::new(String::from("Branch"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3() -> Arc<String> { __nm_konst(16247500543145762112u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3", k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e__nm_init() -> Arc<String> {
return Arc::new(String::from("to"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e() -> Arc<String> { __nm_konst(10043841741195737577u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e", k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k41c2184c__nm_init() -> Arc<String> {
return Arc::new(String::from("Condition"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k41c2184c() -> Arc<String> { __nm_konst(5415463569323021167u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k41c2184c", k_strata_substrate_product_expressions_of__f2894fa0_u_k41c2184c__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639() -> Arc<String> { __nm_konst(9444187685501686011u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639", k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0() -> Tstrata_types_Result_6525f067 { __nm_konst(17135332504347916132u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0", k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926__nm_init() -> Tstd_Tuple2_fb7c312f {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
return Tstd_Tuple2_fb7c312f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926() -> Tstd_Tuple2_fb7c312f { __nm_konst(10812261037590953310u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926", k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44__nm_init() -> Arc<String> {
return Arc::new(String::from("value"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44() -> Arc<String> { __nm_konst(16209557016833861861u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44", k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5b06a4aa__nm_init() -> Arc<String> {
return Arc::new(String::from(".owner"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5b06a4aa() -> Arc<String> { __nm_konst(445181542993656642u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k5b06a4aa", k_strata_substrate_product_expressions_of__f2894fa0_u_k5b06a4aa__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5d5731be__nm_init() -> Arc<String> {
return Arc::new(String::from(".test"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5d5731be() -> Arc<String> { __nm_konst(7623865260184809387u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k5d5731be", k_strata_substrate_product_expressions_of__f2894fa0_u_k5d5731be__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5e3b165c__nm_init() -> Arc<String> {
return Arc::new(String::from("FindRecord"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k5e3b165c() -> Arc<String> { __nm_konst(15252816969141894326u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k5e3b165c", k_strata_substrate_product_expressions_of__f2894fa0_u_k5e3b165c__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k636c5c24__nm_init() -> Arc<String> {
return Arc::new(String::from("predicate"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k636c5c24() -> Arc<String> { __nm_konst(13986246283039160364u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k636c5c24", k_strata_substrate_product_expressions_of__f2894fa0_u_k636c5c24__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544__nm_init() -> Arc<String> {
return Arc::new(String::from("record"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544() -> Arc<String> { __nm_konst(915415289493788019u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544", k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k67e5b08a__nm_init() -> Arc<String> {
return Arc::new(String::from("test"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k67e5b08a() -> Arc<String> { __nm_konst(10208014054907656340u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k67e5b08a", k_strata_substrate_product_expressions_of__f2894fa0_u_k67e5b08a__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d() -> Arc<String> { __nm_konst(13955289616495089925u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d", k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k7374c644__nm_init() -> Arc<String> {
return Arc::new(String::from(" "));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k7374c644() -> Arc<String> { __nm_konst(14065908061735017136u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k7374c644", k_strata_substrate_product_expressions_of__f2894fa0_u_k7374c644__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050__nm_init() -> Arc<String> {
return Arc::new(String::from("matched"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050() -> Arc<String> { __nm_konst(586056349647325746u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050", k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k7782f14f__nm_init() -> Arc<String> {
return Arc::new(String::from("SendMail"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k7782f14f() -> Arc<String> { __nm_konst(18337587921260449491u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k7782f14f", k_strata_substrate_product_expressions_of__f2894fa0_u_k7782f14f__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k81f776f3__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedger"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k81f776f3() -> Arc<String> { __nm_konst(11908281614928519925u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k81f776f3", k_strata_substrate_product_expressions_of__f2894fa0_u_k81f776f3__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k83f66610__nm_init() -> Arc<String> {
return Arc::new(String::from("WaitUntil"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k83f66610() -> Arc<String> { __nm_konst(9466166519087299162u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k83f66610", k_strata_substrate_product_expressions_of__f2894fa0_u_k83f66610__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k8e802345__nm_init() -> Arc<String> {
return Arc::new(String::from("DeleteRecord"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k8e802345() -> Arc<String> { __nm_konst(4489032740200064529u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k8e802345", k_strata_substrate_product_expressions_of__f2894fa0_u_k8e802345__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k968e58d9__nm_init() -> Arc<String> {
return Arc::new(String::from("legs"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k968e58d9() -> Arc<String> { __nm_konst(3741232995012682682u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k968e58d9", k_strata_substrate_product_expressions_of__f2894fa0_u_k968e58d9__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48__nm_init() -> Arc<String> {
return Arc::new(String::from("Principal"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48() -> Arc<String> { __nm_konst(18005240574708239166u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48", k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_ka0f2ab31__nm_init() -> Arc<String> {
return Arc::new(String::from("WriteSetting"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_ka0f2ab31() -> Arc<String> { __nm_konst(1031293071398229801u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_ka0f2ab31", k_strata_substrate_product_expressions_of__f2894fa0_u_ka0f2ab31__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kab8a5c43__nm_init() -> Arc<String> {
return Arc::new(String::from("PostLedgerTransaction"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kab8a5c43() -> Arc<String> { __nm_konst(5634222815017210302u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kab8a5c43", k_strata_substrate_product_expressions_of__f2894fa0_u_kab8a5c43__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7__nm_init() -> Arc<String> {
return Arc::new(String::from("address"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7() -> Arc<String> { __nm_konst(1067355283176423786u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7", k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb() -> Tstd_Tuple2_47456d24 { __nm_konst(14681721038882662794u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb", k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b__nm_init() -> Arc<String> {
return Arc::new(String::from(".leg "));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b() -> Arc<String> { __nm_konst(6226144630937170345u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b", k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b__nm_init() -> Arc<String> {
return Arc::new(String::from("amount"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b() -> Arc<String> { __nm_konst(17977182426408209986u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b", k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a__nm_init() -> Arc<String> {
return Arc::new(String::from("principal"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a() -> Arc<String> { __nm_konst(15237843002359837371u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a", k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46__nm_init() -> Arc<String> {
return Arc::new(String::from("scope"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46() -> Arc<String> { __nm_konst(10226510872152345178u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46", k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kdbc8f8f1__nm_init() -> Arc<String> {
return Arc::new(String::from("CallWebhook"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kdbc8f8f1() -> Arc<String> { __nm_konst(2607315455339028673u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kdbc8f8f1", k_strata_substrate_product_expressions_of__f2894fa0_u_kdbc8f8f1__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_ke7e7aed8__nm_init() -> Arc<String> {
return Arc::new(String::from("expr"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_ke7e7aed8() -> Arc<String> { __nm_konst(11800793277038455790u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_ke7e7aed8", k_strata_substrate_product_expressions_of__f2894fa0_u_ke7e7aed8__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kf5459674__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateRecord"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kf5459674() -> Arc<String> { __nm_konst(669156088637695187u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kf5459674", k_strata_substrate_product_expressions_of__f2894fa0_u_kf5459674__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717__nm_init() -> Arc<String> {
return Arc::new(String::from("body"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717() -> Arc<String> { __nm_konst(16783134990480236877u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717", k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c__nm_init() -> Arc<String> {
return Arc::new(String::from("owner"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c() -> Arc<String> { __nm_konst(4536667004211642537u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c", k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c__nm_init) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kfedc7e35__nm_init() -> Arc<String> {
return Arc::new(String::from("CreateNotice"));
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kfedc7e35() -> Arc<String> { __nm_konst(17425241677563329291u64, "k_strata_substrate_product_expressions_of__f2894fa0_u_kfedc7e35", k_strata_substrate_product_expressions_of__f2894fa0_u_kfedc7e35__nm_init) }

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o0(mut v_9: Tstd_Map_3e2222ea, mut a2: u8, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstd_Tuple2_47456d24;
let mut t_12: Tstd_Tuple2_47456d24;
let mut t_14: u64;
let mut t_15: u64;
let mut t_1394: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1395: Tstd_Map_3e2222ea;
let mut t_1396: Tstd_Tuple2_32dfedd4;
let mut t_1397: Tstrata_types_Json;
let mut r_1398: Tstd_Tuple2_df67bd7f;
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_1393: Tstd_Tuple2_47456d24;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_1393 = k_strata_substrate_product_expressions_of__f2894fa0_u_o1(t_13, a2, a1.clone(), t_12);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1390: Arc<String>;
let mut t_1391: Tstrata_types_Result_6525f067;
let mut t_1392: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_1390 = __f0.clone();
t_1391 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1390)) };
t_1392 = { let mut __t = t_12.f_1; let __v = t_13; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1393 = Tstd_Tuple2_47456d24 { f_0: t_1391, f_1: t_1392 };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_1393;
t_14 = (t_14).wrapping_add(1u64);
}
t_1394 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1395 = k_std_map_of_entries_4c8f995d_u(t_1394, t_12.f_1);
t_1396 = Tstd_Tuple2_32dfedd4 { f_0: t_12.f_0, f_1: t_1395 };
t_1397 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_1396.f_1)) };
r_1398 = Tstd_Tuple2_df67bd7f { f_0: t_1396.f_0, f_1: t_1397 };
return r_1398;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o1(mut t_13: Tstd_Tuple2_10f8778a, mut a2: u8, mut a1: Arc<String>, mut t_12: Tstd_Tuple2_47456d24) -> Tstd_Tuple2_47456d24 {
let mut r_1387: Tstd_Tuple2_df67bd7f;
let mut t_1388: Tstd_Tuple2_10f8778a;
let mut t_1389: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut r_1393: Tstd_Tuple2_47456d24;
{ let __nm_s = t_13.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_27: Tstd_Map_3e2222ea;
v_27 = __f0.clone();
r_1387 = k_strata_substrate_product_expressions_of__f2894fa0_u_o2(a2, t_13.clone(), v_27, a1);
}
_ => {
let mut t_18: Tstrata_types_Result_6525f067;
t_18 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1387 = Tstd_Tuple2_df67bd7f { f_0: t_18, f_1: t_13.f_1 };
}
}
}
t_1388 = Tstd_Tuple2_10f8778a { f_0: t_13.f_0, f_1: r_1387.f_1 };
t_1389 = { let mut __t = t_12.f_1; let __v = t_1388; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1393 = Tstd_Tuple2_47456d24 { f_0: r_1387.f_0, f_1: t_1389 };
return r_1393;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o10(mut v_70: Arc<Vec<Tstrata_types_Json>>, mut t_76: Big, mut a1: Arc<String>, mut t_75: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
let mut t_81: Big;
let mut t_82: Tstrata_types_Json;
let mut r_203: Tstd_Tuple2_df67bd7f;
let mut t_204: Arc<Vec<Tstrata_types_Json>>;
let mut r_210: Tstd_Tuple2_fb7c312f;
t_81 = __nm_bofu((((v_70.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_81, t_76.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_82 = v_70[__nm_ix(((__nm_btos(t_76.clone())) as u64))].clone();
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_102: Tstd_Map_3e2222ea;
let mut t_103: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_104: Arc<String>;
let mut t_105: Tstd_Option_3ee93bd4;
let mut r_160: Tstd_Tuple2_32dfedd4;
let mut r_201: Tstd_Tuple2_32dfedd4;
let mut t_202: Tstrata_types_Json;
v_102 = __f0;
t_103 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_104 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_105 = k_std_map_get_a108ffd7_u(t_103, v_102.clone(), t_104);
{ let __nm_s = t_105;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_106: Tstrata_types_Result_6525f067;
t_106 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_160 = Tstd_Tuple2_32dfedd4 { f_0: t_106, f_1: v_102 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_107: Tstrata_types_Json;
let mut r_156: Tstd_Tuple2_df67bd7f;
let mut t_157: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_158: Arc<String>;
let mut t_159: Tstd_Map_3e2222ea;
v_107 = __f0;
{ let __nm_s = v_107.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_117: Tstd_Map_3e2222ea;
let mut t_118: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_119: Arc<String>;
let mut t_120: Tstd_Option_3ee93bd4;
let mut r_154: Tstd_Tuple2_32dfedd4;
let mut t_155: Tstrata_types_Json;
v_117 = __f0.clone();
t_118 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_119 = k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48();
t_120 = k_std_map_get_a108ffd7_u(t_118, v_117.clone(), t_119);
{ let __nm_s = t_120;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_121: Tstrata_types_Result_6525f067;
t_121 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_154 = Tstd_Tuple2_32dfedd4 { f_0: t_121, f_1: v_117 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_122: Tstrata_types_Json;
let mut r_150: Tstd_Tuple2_df67bd7f;
let mut t_151: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_152: Arc<String>;
let mut t_153: Tstd_Map_3e2222ea;
v_122 = __f0;
{ let __nm_s = v_122.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_132: Tstd_Map_3e2222ea;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Arc<String>;
let mut t_135: Tstd_Option_3ee93bd4;
let mut r_148: Tstd_Tuple2_32dfedd4;
let mut t_149: Tstrata_types_Json;
v_132 = __f0.clone();
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a();
t_135 = k_std_map_get_a108ffd7_u(t_133, v_132.clone(), t_134);
{ let __nm_s = t_135;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_136: Tstrata_types_Result_6525f067;
t_136 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_148 = Tstd_Tuple2_32dfedd4 { f_0: t_136, f_1: v_132 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_137: Tstrata_types_Json;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Arc<String>;
let mut t_142: Arc<String>;
let mut t_143: Arc<String>;
let mut t_144: Tstd_Tuple2_df67bd7f;
let mut t_145: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_146: Arc<String>;
let mut t_147: Tstd_Map_3e2222ea;
v_137 = __f0;
t_138 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b();
t_139 = __nm_cat(a1.clone(), &*{t_138});
t_140 = __nm_bdec(t_76.clone());
t_141 = __nm_cat(t_139, &*{t_140});
t_142 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5b06a4aa();
t_143 = __nm_cat(t_141, &*{t_142});
t_144 = k_strata_substrate_product_text_to_ast_6607c626_u(v_137, t_143);
t_145 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_146 = k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a();
t_147 = k_std_map_insert_a965dc39_u(t_145, v_132, t_146, t_144.f_1);
r_148 = Tstd_Tuple2_32dfedd4 { f_0: t_144.f_0, f_1: t_147 };
}
_ => {
__nm_trap();
}
}
}
t_149 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_148.f_1)) };
r_150 = Tstd_Tuple2_df67bd7f { f_0: r_148.f_0, f_1: t_149 };
}
_ => {
let mut t_123: Tstrata_types_Result_6525f067;
t_123 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_150 = Tstd_Tuple2_df67bd7f { f_0: t_123, f_1: v_122 };
}
}
}
t_151 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_152 = k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48();
t_153 = k_std_map_insert_a965dc39_u(t_151, v_117, t_152, r_150.f_1);
r_154 = Tstd_Tuple2_32dfedd4 { f_0: r_150.f_0, f_1: t_153 };
}
_ => {
__nm_trap();
}
}
}
t_155 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_154.f_1)) };
r_156 = Tstd_Tuple2_df67bd7f { f_0: r_154.f_0, f_1: t_155 };
}
_ => {
let mut t_108: Tstrata_types_Result_6525f067;
t_108 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_156 = Tstd_Tuple2_df67bd7f { f_0: t_108, f_1: v_107 };
}
}
}
t_157 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_158 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_159 = k_std_map_insert_a965dc39_u(t_157, v_102, t_158, r_156.f_1);
r_160 = Tstd_Tuple2_32dfedd4 { f_0: r_156.f_0, f_1: t_159 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_160.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_162: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_163: Arc<String>;
let mut t_164: Tstd_Option_3ee93bd4;
let mut r_175: Tstd_Tuple2_32dfedd4;
let mut r_198: Tstd_Tuple2_32dfedd4;
t_162 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_163 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_164 = k_std_map_get_a108ffd7_u(t_162, r_160.f_1.clone(), t_163);
{ let __nm_s = t_164;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_165: Tstrata_types_Result_6525f067;
t_165 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_175 = Tstd_Tuple2_32dfedd4 { f_0: t_165, f_1: r_160.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_166: Tstrata_types_Json;
let mut t_167: Arc<String>;
let mut t_168: Arc<String>;
let mut t_169: Arc<String>;
let mut t_170: Arc<String>;
let mut t_171: Tstd_Tuple2_df67bd7f;
let mut t_172: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_173: Arc<String>;
let mut t_174: Tstd_Map_3e2222ea;
v_166 = __f0;
t_167 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b();
t_168 = __nm_cat(a1.clone(), &*{t_167});
t_169 = __nm_bdec(t_76.clone());
t_170 = __nm_cat(t_168, &*{t_169});
t_171 = k_strata_substrate_product_text_to_ast_6607c626_u(v_166, t_170);
t_172 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_173 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_174 = k_std_map_insert_a965dc39_u(t_172, r_160.f_1, t_173, t_171.f_1);
r_175 = Tstd_Tuple2_32dfedd4 { f_0: t_171.f_0, f_1: t_174 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_175.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_177: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_178: Arc<String>;
let mut t_179: Tstd_Option_3ee93bd4;
let mut r_190: Tstd_Tuple2_32dfedd4;
let mut r_195: Tstd_Tuple2_32dfedd4;
t_177 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_178 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_179 = k_std_map_get_a108ffd7_u(t_177, r_175.f_1.clone(), t_178);
{ let __nm_s = t_179;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_180: Tstrata_types_Result_6525f067;
t_180 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_190 = Tstd_Tuple2_32dfedd4 { f_0: t_180, f_1: r_175.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_181: Tstrata_types_Json;
let mut t_182: Arc<String>;
let mut t_183: Arc<String>;
let mut t_184: Arc<String>;
let mut t_185: Arc<String>;
let mut t_186: Tstd_Tuple2_df67bd7f;
let mut t_187: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_188: Arc<String>;
let mut t_189: Tstd_Map_3e2222ea;
v_181 = __f0;
t_182 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbcec051b();
t_183 = __nm_cat(a1, &*{t_182});
t_184 = __nm_bdec(t_76);
t_185 = __nm_cat(t_183, &*{t_184});
t_186 = k_strata_substrate_product_text_to_ast_6607c626_u(v_181, t_185);
t_187 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_188 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_189 = k_std_map_insert_a965dc39_u(t_187, r_175.f_1, t_188, t_186.f_1);
r_190 = Tstd_Tuple2_32dfedd4 { f_0: t_186.f_0, f_1: t_189 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_190.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_192: Tstrata_types_Result_6525f067;
t_192 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_195 = Tstd_Tuple2_32dfedd4 { f_0: t_192, f_1: r_190.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_193: Arc<String>;
let mut t_194: Tstrata_types_Result_6525f067;
v_193 = __f0;
t_194 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_193)) };
r_195 = Tstd_Tuple2_32dfedd4 { f_0: t_194, f_1: r_190.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_198 = r_195;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_196: Arc<String>;
let mut t_197: Tstrata_types_Result_6525f067;
v_196 = __f0;
t_197 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_196)) };
r_198 = Tstd_Tuple2_32dfedd4 { f_0: t_197, f_1: r_175.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_201 = r_198;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_199: Arc<String>;
let mut t_200: Tstrata_types_Result_6525f067;
v_199 = __f0;
t_200 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_199)) };
r_201 = Tstd_Tuple2_32dfedd4 { f_0: t_200, f_1: r_160.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_202 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_201.f_1)) };
r_203 = Tstd_Tuple2_df67bd7f { f_0: r_201.f_0, f_1: t_202 };
}
_ => {
let mut t_83: Tstrata_types_Result_6525f067;
let mut t_84: Big;
let mut t_85: Tstrata_types_Json;
t_83 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
t_84 = __nm_bofu((((v_70.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_84, t_76.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_85 = {v_70}[__nm_ix(((__nm_btos(t_76)) as u64))].clone();
r_203 = Tstd_Tuple2_df67bd7f { f_0: t_83, f_1: t_85 };
}
}
}
t_204 = { let mut __t = t_75.f_1; let __v = r_203.f_1; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_210 = Tstd_Tuple2_fb7c312f { f_0: r_203.f_0, f_1: t_204 };
return r_210;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o11(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_227: Arc<String>;
let mut t_228: u8;
let mut r_917: Tstd_Tuple2_32dfedd4;
let mut r_918: Tstd_Tuple2_32dfedd4;
t_227 = k_strata_substrate_product_expressions_of__f2894fa0_u_k39162f4b();
t_228 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_227});
if (t_228) != 0 {
r_917 = k_strata_substrate_product_expressions_of__f2894fa0_u_o12(v_27, a1);
} else {
r_917 = k_strata_substrate_product_expressions_of__f2894fa0_u_o13(t_13, v_27, a1);
}
r_918 = r_917;
return r_918;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o12(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_229: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_230: Arc<String>;
let mut t_231: Tstd_Option_3ee93bd4;
let mut r_238: Tstd_Tuple2_32dfedd4;
let mut r_243: Tstd_Tuple2_32dfedd4;
let mut r_917: Tstd_Tuple2_32dfedd4;
t_229 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_230 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_231 = k_std_map_get_a108ffd7_u(t_229, v_27.clone(), t_230);
{ let __nm_s = t_231;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_232: Tstrata_types_Result_6525f067;
t_232 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_238 = Tstd_Tuple2_32dfedd4 { f_0: t_232, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_233: Tstrata_types_Json;
let mut t_234: Tstd_Tuple2_df67bd7f;
let mut t_235: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_236: Arc<String>;
let mut t_237: Tstd_Map_3e2222ea;
v_233 = __f0;
t_234 = k_strata_substrate_product_text_to_ast_6607c626_u(v_233, a1);
t_235 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_236 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_237 = k_std_map_insert_a965dc39_u(t_235, v_27, t_236, t_234.f_1);
r_238 = Tstd_Tuple2_32dfedd4 { f_0: t_234.f_0, f_1: t_237 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_238.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_240: Tstrata_types_Result_6525f067;
t_240 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_243 = Tstd_Tuple2_32dfedd4 { f_0: t_240, f_1: r_238.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_241: Arc<String>;
let mut t_242: Tstrata_types_Result_6525f067;
v_241 = __f0;
t_242 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_241)) };
r_243 = Tstd_Tuple2_32dfedd4 { f_0: t_242, f_1: r_238.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_917 = r_243;
return r_917;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o13(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_244: Arc<String>;
let mut t_245: u8;
let mut r_916: Tstd_Tuple2_32dfedd4;
let mut r_917: Tstd_Tuple2_32dfedd4;
t_244 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3();
t_245 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_244});
if (t_245) != 0 {
r_916 = k_strata_substrate_product_expressions_of__f2894fa0_u_o14(v_27, a1);
} else {
r_916 = k_strata_substrate_product_expressions_of__f2894fa0_u_o17(t_13, v_27, a1);
}
r_917 = r_916;
return r_917;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o14(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_246: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_247: Arc<String>;
let mut t_248: Tstd_Option_3ee93bd4;
let mut r_299: Tstd_Tuple2_32dfedd4;
let mut r_410: Tstd_Tuple2_32dfedd4;
let mut r_916: Tstd_Tuple2_32dfedd4;
t_246 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_247 = k_strata_substrate_product_expressions_of__f2894fa0_u_k67e5b08a();
t_248 = k_std_map_get_a108ffd7_u(t_246, v_27.clone(), t_247);
{ let __nm_s = t_248;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_249: Tstrata_types_Result_6525f067;
t_249 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_299 = Tstd_Tuple2_32dfedd4 { f_0: t_249, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_250: Tstrata_types_Json;
v_250 = __f0;
r_299 = k_strata_substrate_product_expressions_of__f2894fa0_u_o15(v_250, a1.clone(), v_27);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_299.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_410 = k_strata_substrate_product_expressions_of__f2894fa0_u_o16(r_299, a1);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_408: Arc<String>;
let mut t_409: Tstrata_types_Result_6525f067;
v_408 = __f0.clone();
t_409 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_408)) };
r_410 = Tstd_Tuple2_32dfedd4 { f_0: t_409, f_1: r_299.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_916 = r_410;
return r_916;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o15(mut v_250: Tstrata_types_Json, mut a1: Arc<String>, mut v_27: Tstd_Map_3e2222ea) -> Tstd_Tuple2_32dfedd4 {
let mut r_295: Tstd_Tuple2_df67bd7f;
let mut t_296: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_297: Arc<String>;
let mut t_298: Tstd_Map_3e2222ea;
let mut r_299: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_250.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_260: Tstd_Map_3e2222ea;
let mut t_261: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_262: Arc<String>;
let mut t_263: Tstd_Option_3ee93bd4;
let mut r_293: Tstd_Tuple2_32dfedd4;
let mut t_294: Tstrata_types_Json;
v_260 = __f0.clone();
t_261 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_262 = k_strata_substrate_product_expressions_of__f2894fa0_u_k41c2184c();
t_263 = k_std_map_get_a108ffd7_u(t_261, v_260.clone(), t_262);
{ let __nm_s = t_263;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_264: Tstrata_types_Result_6525f067;
t_264 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_293 = Tstd_Tuple2_32dfedd4 { f_0: t_264, f_1: v_260 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_265: Tstrata_types_Json;
let mut r_289: Tstd_Tuple2_df67bd7f;
let mut t_290: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_291: Arc<String>;
let mut t_292: Tstd_Map_3e2222ea;
v_265 = __f0;
{ let __nm_s = v_265.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_275: Tstd_Map_3e2222ea;
let mut t_276: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_277: Arc<String>;
let mut t_278: Tstd_Option_3ee93bd4;
let mut r_287: Tstd_Tuple2_32dfedd4;
let mut t_288: Tstrata_types_Json;
v_275 = __f0.clone();
t_276 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_277 = k_strata_substrate_product_expressions_of__f2894fa0_u_ke7e7aed8();
t_278 = k_std_map_get_a108ffd7_u(t_276, v_275.clone(), t_277);
{ let __nm_s = t_278;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_279: Tstrata_types_Result_6525f067;
t_279 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_287 = Tstd_Tuple2_32dfedd4 { f_0: t_279, f_1: v_275 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_280: Tstrata_types_Json;
let mut t_281: Arc<String>;
let mut t_282: Arc<String>;
let mut t_283: Tstd_Tuple2_df67bd7f;
let mut t_284: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_285: Arc<String>;
let mut t_286: Tstd_Map_3e2222ea;
v_280 = __f0;
t_281 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5d5731be();
t_282 = __nm_cat(a1, &*{t_281});
t_283 = k_strata_substrate_product_text_to_ast_6607c626_u(v_280, t_282);
t_284 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_285 = k_strata_substrate_product_expressions_of__f2894fa0_u_ke7e7aed8();
t_286 = k_std_map_insert_a965dc39_u(t_284, v_275, t_285, t_283.f_1);
r_287 = Tstd_Tuple2_32dfedd4 { f_0: t_283.f_0, f_1: t_286 };
}
_ => {
__nm_trap();
}
}
}
t_288 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_287.f_1)) };
r_289 = Tstd_Tuple2_df67bd7f { f_0: r_287.f_0, f_1: t_288 };
}
_ => {
let mut t_266: Tstrata_types_Result_6525f067;
t_266 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_289 = Tstd_Tuple2_df67bd7f { f_0: t_266, f_1: v_265 };
}
}
}
t_290 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_291 = k_strata_substrate_product_expressions_of__f2894fa0_u_k41c2184c();
t_292 = k_std_map_insert_a965dc39_u(t_290, v_260, t_291, r_289.f_1);
r_293 = Tstd_Tuple2_32dfedd4 { f_0: r_289.f_0, f_1: t_292 };
}
_ => {
__nm_trap();
}
}
}
t_294 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_293.f_1)) };
r_295 = Tstd_Tuple2_df67bd7f { f_0: r_293.f_0, f_1: t_294 };
}
_ => {
let mut t_251: Tstrata_types_Result_6525f067;
t_251 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_295 = Tstd_Tuple2_df67bd7f { f_0: t_251, f_1: v_250 };
}
}
}
t_296 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_297 = k_strata_substrate_product_expressions_of__f2894fa0_u_k67e5b08a();
t_298 = k_std_map_insert_a965dc39_u(t_296, v_27, t_297, r_295.f_1);
r_299 = Tstd_Tuple2_32dfedd4 { f_0: r_295.f_0, f_1: t_298 };
return r_299;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o16(mut r_299: Tstd_Tuple2_32dfedd4, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_301: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_302: Arc<String>;
let mut t_303: Tstd_Option_3ee93bd4;
let mut r_349: Tstd_Tuple2_32dfedd4;
let mut r_407: Tstd_Tuple2_32dfedd4;
let mut r_410: Tstd_Tuple2_32dfedd4;
t_301 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_302 = k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050();
t_303 = k_std_map_get_a108ffd7_u(t_301, r_299.f_1.clone(), t_302);
{ let __nm_s = t_303;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_304: Tstrata_types_Result_6525f067;
t_304 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_349 = Tstd_Tuple2_32dfedd4 { f_0: t_304, f_1: r_299.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_305: Tstrata_types_Json;
let mut r_345: Tstd_Tuple2_df67bd7f;
let mut t_346: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_347: Arc<String>;
let mut t_348: Tstd_Map_3e2222ea;
v_305 = __f0;
{ let __nm_s = v_305.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_313: Arc<Vec<Tstrata_types_Json>>;
let mut t_314: Big;
let mut t_315: Big;
let mut t_316: Arc<Vec<Big>>;
let mut t_317: Tstd_Tuple2_fb7c312f;
let mut t_318: Tstd_Tuple2_fb7c312f;
let mut t_320: u64;
let mut t_321: u64;
let mut t_342: Tstrata_types_Json;
v_313 = __f0.clone();
t_314 = Big::S(0i64);
t_315 = __nm_bofu((((v_313.len() as u64)) as u128));
t_316 = k_std_array_range_b5e8a0dd_u(t_314, t_315);
t_317 = k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926();
t_318 = t_317;
t_320 = 0u64;
t_321 = (t_316.len() as u64);
'l_L_322: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_319: Big;
let mut r_341: Tstd_Tuple2_fb7c312f;
if ((((t_320) >= (t_321)) as u8)) != 0 {
break 'l_L_322;
} else {
}
t_319 = t_316[__nm_ix(t_320)].clone();
{ let __nm_s = t_318.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_324: Big;
let mut t_325: Tstrata_types_Json;
let mut t_326: Arc<String>;
let mut t_327: Arc<String>;
let mut t_328: Arc<String>;
let mut t_329: Arc<String>;
let mut t_330: Arc<String>;
let mut t_331: Arc<String>;
let mut t_332: Arc<String>;
let mut t_333: Arc<String>;
let mut t_334: Tstd_Tuple2_df67bd7f;
let mut t_335: Arc<Vec<Tstrata_types_Json>>;
t_324 = __nm_bofu((((v_313.len() as u64)) as u128));
if (((__nm_blt(t_319.clone(), Big::S(0i64))) | (__nm_ble(t_324, t_319.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_325 = v_313[__nm_ix(((__nm_btos(t_319.clone())) as u64))].clone();
t_326 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_327 = __nm_cat(a1.clone(), &*{t_326});
t_328 = k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050();
t_329 = __nm_cat(t_327, &*{t_328});
t_330 = k_strata_substrate_product_expressions_of__f2894fa0_u_k7374c644();
t_331 = __nm_cat(t_329, &*{t_330});
t_332 = __nm_bdec(t_319);
t_333 = __nm_cat(t_331, &*{t_332});
t_334 = k_strata_substrate_product_expressions_of__f2894fa0_u(t_325, t_333, 1u8);
t_335 = { let mut __t = t_318.f_1; let __v = t_334.f_1; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_341 = Tstd_Tuple2_fb7c312f { f_0: t_334.f_0, f_1: t_335 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_336: Arc<String>;
let mut t_337: Tstrata_types_Result_6525f067;
let mut t_338: Big;
let mut t_339: Tstrata_types_Json;
let mut t_340: Arc<Vec<Tstrata_types_Json>>;
v_336 = __f0;
t_337 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_336)) };
t_338 = __nm_bofu((((v_313.len() as u64)) as u128));
if (((__nm_blt(t_319.clone(), Big::S(0i64))) | (__nm_ble(t_338, t_319.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_339 = v_313[__nm_ix(((__nm_btos(t_319)) as u64))].clone();
t_340 = { let mut __t = t_318.f_1; let __v = t_339; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_341 = Tstd_Tuple2_fb7c312f { f_0: t_337, f_1: t_340 };
}
_ => {
__nm_trap();
}
}
}
t_318 = r_341;
t_320 = (t_320).wrapping_add(1u64);
}
t_342 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_318.f_1)) };
r_345 = Tstd_Tuple2_df67bd7f { f_0: t_318.f_0, f_1: t_342 };
}
_ => {
let mut t_306: Tstrata_types_Result_6525f067;
t_306 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_345 = Tstd_Tuple2_df67bd7f { f_0: t_306, f_1: v_305 };
}
}
}
t_346 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_347 = k_strata_substrate_product_expressions_of__f2894fa0_u_k73a47050();
t_348 = k_std_map_insert_a965dc39_u(t_346, r_299.f_1, t_347, r_345.f_1);
r_349 = Tstd_Tuple2_32dfedd4 { f_0: r_345.f_0, f_1: t_348 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_349.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_351: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_352: Arc<String>;
let mut t_353: Tstd_Option_3ee93bd4;
let mut r_399: Tstd_Tuple2_32dfedd4;
let mut r_404: Tstd_Tuple2_32dfedd4;
t_351 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_352 = k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30();
t_353 = k_std_map_get_a108ffd7_u(t_351, r_349.f_1.clone(), t_352);
{ let __nm_s = t_353;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_354: Tstrata_types_Result_6525f067;
t_354 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_399 = Tstd_Tuple2_32dfedd4 { f_0: t_354, f_1: r_349.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_355: Tstrata_types_Json;
let mut r_395: Tstd_Tuple2_df67bd7f;
let mut t_396: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_397: Arc<String>;
let mut t_398: Tstd_Map_3e2222ea;
v_355 = __f0;
{ let __nm_s = v_355.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_363: Arc<Vec<Tstrata_types_Json>>;
let mut t_364: Big;
let mut t_365: Big;
let mut t_366: Arc<Vec<Big>>;
let mut t_367: Tstd_Tuple2_fb7c312f;
let mut t_368: Tstd_Tuple2_fb7c312f;
let mut t_370: u64;
let mut t_371: u64;
let mut t_392: Tstrata_types_Json;
v_363 = __f0.clone();
t_364 = Big::S(0i64);
t_365 = __nm_bofu((((v_363.len() as u64)) as u128));
t_366 = k_std_array_range_b5e8a0dd_u(t_364, t_365);
t_367 = k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926();
t_368 = t_367;
t_370 = 0u64;
t_371 = (t_366.len() as u64);
'l_L_372: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_369: Big;
let mut r_391: Tstd_Tuple2_fb7c312f;
if ((((t_370) >= (t_371)) as u8)) != 0 {
break 'l_L_372;
} else {
}
t_369 = t_366[__nm_ix(t_370)].clone();
{ let __nm_s = t_368.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_374: Big;
let mut t_375: Tstrata_types_Json;
let mut t_376: Arc<String>;
let mut t_377: Arc<String>;
let mut t_378: Arc<String>;
let mut t_379: Arc<String>;
let mut t_380: Arc<String>;
let mut t_381: Arc<String>;
let mut t_382: Arc<String>;
let mut t_383: Arc<String>;
let mut t_384: Tstd_Tuple2_df67bd7f;
let mut t_385: Arc<Vec<Tstrata_types_Json>>;
t_374 = __nm_bofu((((v_363.len() as u64)) as u128));
if (((__nm_blt(t_369.clone(), Big::S(0i64))) | (__nm_ble(t_374, t_369.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_375 = v_363[__nm_ix(((__nm_btos(t_369.clone())) as u64))].clone();
t_376 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_377 = __nm_cat(a1.clone(), &*{t_376});
t_378 = k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30();
t_379 = __nm_cat(t_377, &*{t_378});
t_380 = k_strata_substrate_product_expressions_of__f2894fa0_u_k7374c644();
t_381 = __nm_cat(t_379, &*{t_380});
t_382 = __nm_bdec(t_369);
t_383 = __nm_cat(t_381, &*{t_382});
t_384 = k_strata_substrate_product_expressions_of__f2894fa0_u(t_375, t_383, 1u8);
t_385 = { let mut __t = t_368.f_1; let __v = t_384.f_1; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_391 = Tstd_Tuple2_fb7c312f { f_0: t_384.f_0, f_1: t_385 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_386: Arc<String>;
let mut t_387: Tstrata_types_Result_6525f067;
let mut t_388: Big;
let mut t_389: Tstrata_types_Json;
let mut t_390: Arc<Vec<Tstrata_types_Json>>;
v_386 = __f0;
t_387 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_386)) };
t_388 = __nm_bofu((((v_363.len() as u64)) as u128));
if (((__nm_blt(t_369.clone(), Big::S(0i64))) | (__nm_ble(t_388, t_369.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_389 = v_363[__nm_ix(((__nm_btos(t_369)) as u64))].clone();
t_390 = { let mut __t = t_368.f_1; let __v = t_389; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_391 = Tstd_Tuple2_fb7c312f { f_0: t_387, f_1: t_390 };
}
_ => {
__nm_trap();
}
}
}
t_368 = r_391;
t_370 = (t_370).wrapping_add(1u64);
}
t_392 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_368.f_1)) };
r_395 = Tstd_Tuple2_df67bd7f { f_0: t_368.f_0, f_1: t_392 };
}
_ => {
let mut t_356: Tstrata_types_Result_6525f067;
t_356 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_395 = Tstd_Tuple2_df67bd7f { f_0: t_356, f_1: v_355 };
}
}
}
t_396 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_397 = k_strata_substrate_product_expressions_of__f2894fa0_u_k1b632d30();
t_398 = k_std_map_insert_a965dc39_u(t_396, r_349.f_1, t_397, r_395.f_1);
r_399 = Tstd_Tuple2_32dfedd4 { f_0: r_395.f_0, f_1: t_398 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_399.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_401: Tstrata_types_Result_6525f067;
t_401 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_404 = Tstd_Tuple2_32dfedd4 { f_0: t_401, f_1: r_399.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_402: Arc<String>;
let mut t_403: Tstrata_types_Result_6525f067;
v_402 = __f0;
t_403 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_402)) };
r_404 = Tstd_Tuple2_32dfedd4 { f_0: t_403, f_1: r_399.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_407 = r_404;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_405: Arc<String>;
let mut t_406: Tstrata_types_Result_6525f067;
v_405 = __f0;
t_406 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_405)) };
r_407 = Tstd_Tuple2_32dfedd4 { f_0: t_406, f_1: r_349.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_410 = r_407;
return r_410;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o17(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_411: Arc<String>;
let mut t_412: u8;
let mut r_915: Tstd_Tuple2_32dfedd4;
let mut r_916: Tstd_Tuple2_32dfedd4;
t_411 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5459674();
t_412 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_411});
if (t_412) != 0 {
r_915 = k_strata_substrate_product_expressions_of__f2894fa0_u_o18(v_27, a1);
} else {
r_915 = k_strata_substrate_product_expressions_of__f2894fa0_u_o19(t_13, v_27, a1);
}
r_916 = r_915;
return r_916;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o18(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_413: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_414: Arc<String>;
let mut t_415: Tstd_Option_3ee93bd4;
let mut r_458: Tstd_Tuple2_32dfedd4;
let mut r_463: Tstd_Tuple2_32dfedd4;
let mut r_915: Tstd_Tuple2_32dfedd4;
t_413 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_414 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_415 = k_std_map_get_a108ffd7_u(t_413, v_27.clone(), t_414);
{ let __nm_s = t_415;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_416: Tstrata_types_Result_6525f067;
t_416 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_458 = Tstd_Tuple2_32dfedd4 { f_0: t_416, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_417: Tstrata_types_Json;
let mut r_454: Tstd_Tuple2_df67bd7f;
let mut t_455: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_456: Arc<String>;
let mut t_457: Tstd_Map_3e2222ea;
v_417 = __f0;
{ let __nm_s = v_417.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_427: Tstd_Map_3e2222ea;
let mut t_428: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_429: Tstd_Tuple2_47456d24;
let mut t_430: Tstd_Tuple2_47456d24;
let mut t_432: u64;
let mut t_433: u64;
let mut t_450: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_451: Tstd_Map_3e2222ea;
let mut t_452: Tstd_Tuple2_32dfedd4;
let mut t_453: Tstrata_types_Json;
v_427 = __f0.clone();
t_428 = k_std_map_entries_cdcfb600(v_427);
t_429 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_430 = t_429;
t_432 = 0u64;
t_433 = (t_428.len() as u64);
'l_L_434: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_431: Tstd_Tuple2_10f8778a;
let mut r_449: Tstd_Tuple2_47456d24;
if ((((t_432) >= (t_433)) as u8)) != 0 {
break 'l_L_434;
} else {
}
t_431 = t_428[__nm_ix(t_432)].clone();
{ let __nm_s = t_430.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_436: Arc<String>;
let mut t_437: Arc<String>;
let mut t_438: Arc<String>;
let mut t_439: Arc<String>;
let mut t_440: Arc<String>;
let mut t_441: Arc<String>;
let mut t_442: Arc<String>;
let mut t_443: Tstd_Tuple2_df67bd7f;
let mut t_444: Tstd_Tuple2_10f8778a;
let mut t_445: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_436 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_437 = __nm_cat(a1.clone(), &*{t_436});
t_438 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_439 = __nm_cat(t_437, &*{t_438});
t_440 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_441 = __nm_cat(t_439, &*{t_440});
t_442 = __nm_cat(t_441, &*{t_431.f_0.clone()});
t_443 = k_strata_substrate_product_text_to_ast_6607c626_u(t_431.f_1, t_442);
t_444 = Tstd_Tuple2_10f8778a { f_0: t_431.f_0, f_1: t_443.f_1 };
t_445 = { let mut __t = t_430.f_1; let __v = t_444; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_449 = Tstd_Tuple2_47456d24 { f_0: t_443.f_0, f_1: t_445 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_446: Arc<String>;
let mut t_447: Tstrata_types_Result_6525f067;
let mut t_448: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_446 = __f0;
t_447 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_446)) };
t_448 = { let mut __t = t_430.f_1; let __v = t_431; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_449 = Tstd_Tuple2_47456d24 { f_0: t_447, f_1: t_448 };
}
_ => {
__nm_trap();
}
}
}
t_430 = r_449;
t_432 = (t_432).wrapping_add(1u64);
}
t_450 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_451 = k_std_map_of_entries_4c8f995d_u(t_450, t_430.f_1);
t_452 = Tstd_Tuple2_32dfedd4 { f_0: t_430.f_0, f_1: t_451 };
t_453 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_452.f_1)) };
r_454 = Tstd_Tuple2_df67bd7f { f_0: t_452.f_0, f_1: t_453 };
}
_ => {
let mut t_418: Tstrata_types_Result_6525f067;
t_418 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_454 = Tstd_Tuple2_df67bd7f { f_0: t_418, f_1: v_417 };
}
}
}
t_455 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_456 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_457 = k_std_map_insert_a965dc39_u(t_455, v_27, t_456, r_454.f_1);
r_458 = Tstd_Tuple2_32dfedd4 { f_0: r_454.f_0, f_1: t_457 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_458.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_460: Tstrata_types_Result_6525f067;
t_460 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_463 = Tstd_Tuple2_32dfedd4 { f_0: t_460, f_1: r_458.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_461: Arc<String>;
let mut t_462: Tstrata_types_Result_6525f067;
v_461 = __f0;
t_462 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_461)) };
r_463 = Tstd_Tuple2_32dfedd4 { f_0: t_462, f_1: r_458.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_915 = r_463;
return r_915;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o19(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_464: Arc<String>;
let mut t_465: u8;
let mut r_914: Tstd_Tuple2_32dfedd4;
let mut r_915: Tstd_Tuple2_32dfedd4;
t_464 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3764b246();
t_465 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_464});
if (t_465) != 0 {
r_914 = k_strata_substrate_product_expressions_of__f2894fa0_u_o20(v_27, a1);
} else {
r_914 = k_strata_substrate_product_expressions_of__f2894fa0_u_o21(t_13, v_27, a1);
}
r_915 = r_914;
return r_915;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o2(mut a2: u8, mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_1385: Tstd_Tuple2_32dfedd4;
let mut t_1386: Tstrata_types_Json;
let mut r_1387: Tstd_Tuple2_df67bd7f;
if (a2) != 0 {
r_1385 = k_strata_substrate_product_expressions_of__f2894fa0_u_o3(t_13, v_27, a1);
} else {
r_1385 = k_strata_substrate_product_expressions_of__f2894fa0_u_o36(t_13, v_27, a1);
}
t_1386 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_1385.f_1)) };
r_1387 = Tstd_Tuple2_df67bd7f { f_0: r_1385.f_0, f_1: t_1386 };
return r_1387;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o20(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_466: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_467: Arc<String>;
let mut t_468: Tstd_Option_3ee93bd4;
let mut r_479: Tstd_Tuple2_32dfedd4;
let mut r_534: Tstd_Tuple2_32dfedd4;
let mut r_914: Tstd_Tuple2_32dfedd4;
t_466 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_467 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_468 = k_std_map_get_a108ffd7_u(t_466, v_27.clone(), t_467);
{ let __nm_s = t_468;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_469: Tstrata_types_Result_6525f067;
t_469 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_479 = Tstd_Tuple2_32dfedd4 { f_0: t_469, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_470: Tstrata_types_Json;
let mut t_471: Arc<String>;
let mut t_472: Arc<String>;
let mut t_473: Arc<String>;
let mut t_474: Arc<String>;
let mut t_475: Tstd_Tuple2_df67bd7f;
let mut t_476: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_477: Arc<String>;
let mut t_478: Tstd_Map_3e2222ea;
v_470 = __f0;
t_471 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_472 = __nm_cat(a1.clone(), &*{t_471});
t_473 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_474 = __nm_cat(t_472, &*{t_473});
t_475 = k_strata_substrate_product_text_to_ast_6607c626_u(v_470, t_474);
t_476 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_477 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_478 = k_std_map_insert_a965dc39_u(t_476, v_27, t_477, t_475.f_1);
r_479 = Tstd_Tuple2_32dfedd4 { f_0: t_475.f_0, f_1: t_478 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_479.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_481: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_482: Arc<String>;
let mut t_483: Tstd_Option_3ee93bd4;
let mut r_526: Tstd_Tuple2_32dfedd4;
let mut r_531: Tstd_Tuple2_32dfedd4;
t_481 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_482 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_483 = k_std_map_get_a108ffd7_u(t_481, r_479.f_1.clone(), t_482);
{ let __nm_s = t_483;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_484: Tstrata_types_Result_6525f067;
t_484 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_526 = Tstd_Tuple2_32dfedd4 { f_0: t_484, f_1: r_479.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_485: Tstrata_types_Json;
let mut r_522: Tstd_Tuple2_df67bd7f;
let mut t_523: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_524: Arc<String>;
let mut t_525: Tstd_Map_3e2222ea;
v_485 = __f0;
{ let __nm_s = v_485.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_495: Tstd_Map_3e2222ea;
let mut t_496: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_497: Tstd_Tuple2_47456d24;
let mut t_498: Tstd_Tuple2_47456d24;
let mut t_500: u64;
let mut t_501: u64;
let mut t_518: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_519: Tstd_Map_3e2222ea;
let mut t_520: Tstd_Tuple2_32dfedd4;
let mut t_521: Tstrata_types_Json;
v_495 = __f0.clone();
t_496 = k_std_map_entries_cdcfb600(v_495);
t_497 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_498 = t_497;
t_500 = 0u64;
t_501 = (t_496.len() as u64);
'l_L_502: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_499: Tstd_Tuple2_10f8778a;
let mut r_517: Tstd_Tuple2_47456d24;
if ((((t_500) >= (t_501)) as u8)) != 0 {
break 'l_L_502;
} else {
}
t_499 = t_496[__nm_ix(t_500)].clone();
{ let __nm_s = t_498.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_504: Arc<String>;
let mut t_505: Arc<String>;
let mut t_506: Arc<String>;
let mut t_507: Arc<String>;
let mut t_508: Arc<String>;
let mut t_509: Arc<String>;
let mut t_510: Arc<String>;
let mut t_511: Tstd_Tuple2_df67bd7f;
let mut t_512: Tstd_Tuple2_10f8778a;
let mut t_513: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_504 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_505 = __nm_cat(a1.clone(), &*{t_504});
t_506 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_507 = __nm_cat(t_505, &*{t_506});
t_508 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_509 = __nm_cat(t_507, &*{t_508});
t_510 = __nm_cat(t_509, &*{t_499.f_0.clone()});
t_511 = k_strata_substrate_product_text_to_ast_6607c626_u(t_499.f_1, t_510);
t_512 = Tstd_Tuple2_10f8778a { f_0: t_499.f_0, f_1: t_511.f_1 };
t_513 = { let mut __t = t_498.f_1; let __v = t_512; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_517 = Tstd_Tuple2_47456d24 { f_0: t_511.f_0, f_1: t_513 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_514: Arc<String>;
let mut t_515: Tstrata_types_Result_6525f067;
let mut t_516: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_514 = __f0;
t_515 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_514)) };
t_516 = { let mut __t = t_498.f_1; let __v = t_499; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_517 = Tstd_Tuple2_47456d24 { f_0: t_515, f_1: t_516 };
}
_ => {
__nm_trap();
}
}
}
t_498 = r_517;
t_500 = (t_500).wrapping_add(1u64);
}
t_518 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_519 = k_std_map_of_entries_4c8f995d_u(t_518, t_498.f_1);
t_520 = Tstd_Tuple2_32dfedd4 { f_0: t_498.f_0, f_1: t_519 };
t_521 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_520.f_1)) };
r_522 = Tstd_Tuple2_df67bd7f { f_0: t_520.f_0, f_1: t_521 };
}
_ => {
let mut t_486: Tstrata_types_Result_6525f067;
t_486 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_522 = Tstd_Tuple2_df67bd7f { f_0: t_486, f_1: v_485 };
}
}
}
t_523 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_524 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_525 = k_std_map_insert_a965dc39_u(t_523, r_479.f_1, t_524, r_522.f_1);
r_526 = Tstd_Tuple2_32dfedd4 { f_0: r_522.f_0, f_1: t_525 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_526.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_528: Tstrata_types_Result_6525f067;
t_528 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_531 = Tstd_Tuple2_32dfedd4 { f_0: t_528, f_1: r_526.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_529: Arc<String>;
let mut t_530: Tstrata_types_Result_6525f067;
v_529 = __f0;
t_530 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_529)) };
r_531 = Tstd_Tuple2_32dfedd4 { f_0: t_530, f_1: r_526.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_534 = r_531;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_532: Arc<String>;
let mut t_533: Tstrata_types_Result_6525f067;
v_532 = __f0;
t_533 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_532)) };
r_534 = Tstd_Tuple2_32dfedd4 { f_0: t_533, f_1: r_479.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_914 = r_534;
return r_914;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o21(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_535: Arc<String>;
let mut t_536: u8;
let mut r_913: Tstd_Tuple2_32dfedd4;
let mut r_914: Tstd_Tuple2_32dfedd4;
t_535 = k_strata_substrate_product_expressions_of__f2894fa0_u_k8e802345();
t_536 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_535});
if (t_536) != 0 {
r_913 = k_strata_substrate_product_expressions_of__f2894fa0_u_o22(v_27, a1);
} else {
r_913 = k_strata_substrate_product_expressions_of__f2894fa0_u_o23(t_13, v_27, a1);
}
r_914 = r_913;
return r_914;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o22(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_537: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_538: Arc<String>;
let mut t_539: Tstd_Option_3ee93bd4;
let mut r_550: Tstd_Tuple2_32dfedd4;
let mut r_555: Tstd_Tuple2_32dfedd4;
let mut r_913: Tstd_Tuple2_32dfedd4;
t_537 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_538 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_539 = k_std_map_get_a108ffd7_u(t_537, v_27.clone(), t_538);
{ let __nm_s = t_539;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_540: Tstrata_types_Result_6525f067;
t_540 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_550 = Tstd_Tuple2_32dfedd4 { f_0: t_540, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_541: Tstrata_types_Json;
let mut t_542: Arc<String>;
let mut t_543: Arc<String>;
let mut t_544: Arc<String>;
let mut t_545: Arc<String>;
let mut t_546: Tstd_Tuple2_df67bd7f;
let mut t_547: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_548: Arc<String>;
let mut t_549: Tstd_Map_3e2222ea;
v_541 = __f0;
t_542 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_543 = __nm_cat(a1, &*{t_542});
t_544 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_545 = __nm_cat(t_543, &*{t_544});
t_546 = k_strata_substrate_product_text_to_ast_6607c626_u(v_541, t_545);
t_547 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_548 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_549 = k_std_map_insert_a965dc39_u(t_547, v_27, t_548, t_546.f_1);
r_550 = Tstd_Tuple2_32dfedd4 { f_0: t_546.f_0, f_1: t_549 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_550.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_552: Tstrata_types_Result_6525f067;
t_552 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_555 = Tstd_Tuple2_32dfedd4 { f_0: t_552, f_1: r_550.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_553: Arc<String>;
let mut t_554: Tstrata_types_Result_6525f067;
v_553 = __f0;
t_554 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_553)) };
r_555 = Tstd_Tuple2_32dfedd4 { f_0: t_554, f_1: r_550.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_913 = r_555;
return r_913;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o23(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_556: Arc<String>;
let mut t_557: u8;
let mut r_912: Tstd_Tuple2_32dfedd4;
let mut r_913: Tstd_Tuple2_32dfedd4;
t_556 = k_strata_substrate_product_expressions_of__f2894fa0_u_k81f776f3();
t_557 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_556});
if (t_557) != 0 {
r_912 = k_strata_substrate_product_expressions_of__f2894fa0_u_o24(v_27, a1);
} else {
r_912 = k_strata_substrate_product_expressions_of__f2894fa0_u_o25(t_13, v_27, a1);
}
r_913 = r_912;
return r_913;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o24(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_558: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_559: Arc<String>;
let mut t_560: Tstd_Option_3ee93bd4;
let mut r_611: Tstd_Tuple2_32dfedd4;
let mut r_670: Tstd_Tuple2_32dfedd4;
let mut r_912: Tstd_Tuple2_32dfedd4;
t_558 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_559 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_560 = k_std_map_get_a108ffd7_u(t_558, v_27.clone(), t_559);
{ let __nm_s = t_560;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_561: Tstrata_types_Result_6525f067;
t_561 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_611 = Tstd_Tuple2_32dfedd4 { f_0: t_561, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_562: Tstrata_types_Json;
let mut r_607: Tstd_Tuple2_df67bd7f;
let mut t_608: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_609: Arc<String>;
let mut t_610: Tstd_Map_3e2222ea;
v_562 = __f0;
{ let __nm_s = v_562.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_572: Tstd_Map_3e2222ea;
let mut t_573: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_574: Arc<String>;
let mut t_575: Tstd_Option_3ee93bd4;
let mut r_605: Tstd_Tuple2_32dfedd4;
let mut t_606: Tstrata_types_Json;
v_572 = __f0.clone();
t_573 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_574 = k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48();
t_575 = k_std_map_get_a108ffd7_u(t_573, v_572.clone(), t_574);
{ let __nm_s = t_575;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_576: Tstrata_types_Result_6525f067;
t_576 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_605 = Tstd_Tuple2_32dfedd4 { f_0: t_576, f_1: v_572 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_577: Tstrata_types_Json;
let mut r_601: Tstd_Tuple2_df67bd7f;
let mut t_602: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_603: Arc<String>;
let mut t_604: Tstd_Map_3e2222ea;
v_577 = __f0;
{ let __nm_s = v_577.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_587: Tstd_Map_3e2222ea;
let mut t_588: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_589: Arc<String>;
let mut t_590: Tstd_Option_3ee93bd4;
let mut r_599: Tstd_Tuple2_32dfedd4;
let mut t_600: Tstrata_types_Json;
v_587 = __f0.clone();
t_588 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_589 = k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a();
t_590 = k_std_map_get_a108ffd7_u(t_588, v_587.clone(), t_589);
{ let __nm_s = t_590;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_591: Tstrata_types_Result_6525f067;
t_591 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_599 = Tstd_Tuple2_32dfedd4 { f_0: t_591, f_1: v_587 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_592: Tstrata_types_Json;
let mut t_593: Arc<String>;
let mut t_594: Arc<String>;
let mut t_595: Tstd_Tuple2_df67bd7f;
let mut t_596: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_597: Arc<String>;
let mut t_598: Tstd_Map_3e2222ea;
v_592 = __f0;
t_593 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5b06a4aa();
t_594 = __nm_cat(a1.clone(), &*{t_593});
t_595 = k_strata_substrate_product_text_to_ast_6607c626_u(v_592, t_594);
t_596 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_597 = k_strata_substrate_product_expressions_of__f2894fa0_u_kc376391a();
t_598 = k_std_map_insert_a965dc39_u(t_596, v_587, t_597, t_595.f_1);
r_599 = Tstd_Tuple2_32dfedd4 { f_0: t_595.f_0, f_1: t_598 };
}
_ => {
__nm_trap();
}
}
}
t_600 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_599.f_1)) };
r_601 = Tstd_Tuple2_df67bd7f { f_0: r_599.f_0, f_1: t_600 };
}
_ => {
let mut t_578: Tstrata_types_Result_6525f067;
t_578 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_601 = Tstd_Tuple2_df67bd7f { f_0: t_578, f_1: v_577 };
}
}
}
t_602 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_603 = k_strata_substrate_product_expressions_of__f2894fa0_u_k9857ba48();
t_604 = k_std_map_insert_a965dc39_u(t_602, v_572, t_603, r_601.f_1);
r_605 = Tstd_Tuple2_32dfedd4 { f_0: r_601.f_0, f_1: t_604 };
}
_ => {
__nm_trap();
}
}
}
t_606 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_605.f_1)) };
r_607 = Tstd_Tuple2_df67bd7f { f_0: r_605.f_0, f_1: t_606 };
}
_ => {
let mut t_563: Tstrata_types_Result_6525f067;
t_563 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_607 = Tstd_Tuple2_df67bd7f { f_0: t_563, f_1: v_562 };
}
}
}
t_608 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_609 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_610 = k_std_map_insert_a965dc39_u(t_608, v_27, t_609, r_607.f_1);
r_611 = Tstd_Tuple2_32dfedd4 { f_0: r_607.f_0, f_1: t_610 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_611.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_613: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_614: Arc<String>;
let mut t_615: Tstd_Option_3ee93bd4;
let mut r_626: Tstd_Tuple2_32dfedd4;
let mut r_667: Tstd_Tuple2_32dfedd4;
t_613 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_614 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_615 = k_std_map_get_a108ffd7_u(t_613, r_611.f_1.clone(), t_614);
{ let __nm_s = t_615;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_616: Tstrata_types_Result_6525f067;
t_616 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_626 = Tstd_Tuple2_32dfedd4 { f_0: t_616, f_1: r_611.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_617: Tstrata_types_Json;
let mut t_618: Arc<String>;
let mut t_619: Arc<String>;
let mut t_620: Arc<String>;
let mut t_621: Arc<String>;
let mut t_622: Tstd_Tuple2_df67bd7f;
let mut t_623: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_624: Arc<String>;
let mut t_625: Tstd_Map_3e2222ea;
v_617 = __f0;
t_618 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_619 = __nm_cat(a1.clone(), &*{t_618});
t_620 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_621 = __nm_cat(t_619, &*{t_620});
t_622 = k_strata_substrate_product_text_to_ast_6607c626_u(v_617, t_621);
t_623 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_624 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_625 = k_std_map_insert_a965dc39_u(t_623, r_611.f_1, t_624, t_622.f_1);
r_626 = Tstd_Tuple2_32dfedd4 { f_0: t_622.f_0, f_1: t_625 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_626.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_628: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_629: Arc<String>;
let mut t_630: Tstd_Option_3ee93bd4;
let mut r_641: Tstd_Tuple2_32dfedd4;
let mut r_664: Tstd_Tuple2_32dfedd4;
t_628 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_629 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_630 = k_std_map_get_a108ffd7_u(t_628, r_626.f_1.clone(), t_629);
{ let __nm_s = t_630;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_631: Tstrata_types_Result_6525f067;
t_631 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_641 = Tstd_Tuple2_32dfedd4 { f_0: t_631, f_1: r_626.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_632: Tstrata_types_Json;
let mut t_633: Arc<String>;
let mut t_634: Arc<String>;
let mut t_635: Arc<String>;
let mut t_636: Arc<String>;
let mut t_637: Tstd_Tuple2_df67bd7f;
let mut t_638: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_639: Arc<String>;
let mut t_640: Tstd_Map_3e2222ea;
v_632 = __f0;
t_633 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_634 = __nm_cat(a1.clone(), &*{t_633});
t_635 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_636 = __nm_cat(t_634, &*{t_635});
t_637 = k_strata_substrate_product_text_to_ast_6607c626_u(v_632, t_636);
t_638 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_639 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_640 = k_std_map_insert_a965dc39_u(t_638, r_626.f_1, t_639, t_637.f_1);
r_641 = Tstd_Tuple2_32dfedd4 { f_0: t_637.f_0, f_1: t_640 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_641.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_643: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_644: Arc<String>;
let mut t_645: Tstd_Option_3ee93bd4;
let mut r_656: Tstd_Tuple2_32dfedd4;
let mut r_661: Tstd_Tuple2_32dfedd4;
t_643 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_644 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_645 = k_std_map_get_a108ffd7_u(t_643, r_641.f_1.clone(), t_644);
{ let __nm_s = t_645;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_646: Tstrata_types_Result_6525f067;
t_646 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_656 = Tstd_Tuple2_32dfedd4 { f_0: t_646, f_1: r_641.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_647: Tstrata_types_Json;
let mut t_648: Arc<String>;
let mut t_649: Arc<String>;
let mut t_650: Arc<String>;
let mut t_651: Arc<String>;
let mut t_652: Tstd_Tuple2_df67bd7f;
let mut t_653: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_654: Arc<String>;
let mut t_655: Tstd_Map_3e2222ea;
v_647 = __f0;
t_648 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_649 = __nm_cat(a1, &*{t_648});
t_650 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_651 = __nm_cat(t_649, &*{t_650});
t_652 = k_strata_substrate_product_text_to_ast_6607c626_u(v_647, t_651);
t_653 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_654 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_655 = k_std_map_insert_a965dc39_u(t_653, r_641.f_1, t_654, t_652.f_1);
r_656 = Tstd_Tuple2_32dfedd4 { f_0: t_652.f_0, f_1: t_655 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_656.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_658: Tstrata_types_Result_6525f067;
t_658 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_661 = Tstd_Tuple2_32dfedd4 { f_0: t_658, f_1: r_656.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_659: Arc<String>;
let mut t_660: Tstrata_types_Result_6525f067;
v_659 = __f0;
t_660 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_659)) };
r_661 = Tstd_Tuple2_32dfedd4 { f_0: t_660, f_1: r_656.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_664 = r_661;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_662: Arc<String>;
let mut t_663: Tstrata_types_Result_6525f067;
v_662 = __f0;
t_663 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_662)) };
r_664 = Tstd_Tuple2_32dfedd4 { f_0: t_663, f_1: r_641.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_667 = r_664;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_665: Arc<String>;
let mut t_666: Tstrata_types_Result_6525f067;
v_665 = __f0;
t_666 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_665)) };
r_667 = Tstd_Tuple2_32dfedd4 { f_0: t_666, f_1: r_626.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_670 = r_667;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_668: Arc<String>;
let mut t_669: Tstrata_types_Result_6525f067;
v_668 = __f0;
t_669 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_668)) };
r_670 = Tstd_Tuple2_32dfedd4 { f_0: t_669, f_1: r_611.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_912 = r_670;
return r_912;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o25(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_671: Arc<String>;
let mut t_672: u8;
let mut r_911: Tstd_Tuple2_32dfedd4;
let mut r_912: Tstd_Tuple2_32dfedd4;
t_671 = k_strata_substrate_product_expressions_of__f2894fa0_u_k31973c69();
t_672 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_671});
if (t_672) != 0 {
r_911 = k_strata_substrate_product_expressions_of__f2894fa0_u_o26(v_27, a1);
} else {
r_911 = k_strata_substrate_product_expressions_of__f2894fa0_u_o27(t_13, v_27, a1);
}
r_912 = r_911;
return r_912;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o26(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_673: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_674: Arc<String>;
let mut t_675: Tstd_Option_3ee93bd4;
let mut r_686: Tstd_Tuple2_32dfedd4;
let mut r_691: Tstd_Tuple2_32dfedd4;
let mut r_911: Tstd_Tuple2_32dfedd4;
t_673 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_674 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_675 = k_std_map_get_a108ffd7_u(t_673, v_27.clone(), t_674);
{ let __nm_s = t_675;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_676: Tstrata_types_Result_6525f067;
t_676 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_686 = Tstd_Tuple2_32dfedd4 { f_0: t_676, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_677: Tstrata_types_Json;
let mut t_678: Arc<String>;
let mut t_679: Arc<String>;
let mut t_680: Arc<String>;
let mut t_681: Arc<String>;
let mut t_682: Tstd_Tuple2_df67bd7f;
let mut t_683: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_684: Arc<String>;
let mut t_685: Tstd_Map_3e2222ea;
v_677 = __f0;
t_678 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_679 = __nm_cat(a1, &*{t_678});
t_680 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_681 = __nm_cat(t_679, &*{t_680});
t_682 = k_strata_substrate_product_text_to_ast_6607c626_u(v_677, t_681);
t_683 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_684 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_685 = k_std_map_insert_a965dc39_u(t_683, v_27, t_684, t_682.f_1);
r_686 = Tstd_Tuple2_32dfedd4 { f_0: t_682.f_0, f_1: t_685 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_686.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_688: Tstrata_types_Result_6525f067;
t_688 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_691 = Tstd_Tuple2_32dfedd4 { f_0: t_688, f_1: r_686.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_689: Arc<String>;
let mut t_690: Tstrata_types_Result_6525f067;
v_689 = __f0;
t_690 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_689)) };
r_691 = Tstd_Tuple2_32dfedd4 { f_0: t_690, f_1: r_686.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_911 = r_691;
return r_911;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o27(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_692: Arc<String>;
let mut t_693: u8;
let mut r_910: Tstd_Tuple2_32dfedd4;
let mut r_911: Tstd_Tuple2_32dfedd4;
t_692 = k_strata_substrate_product_expressions_of__f2894fa0_u_ka0f2ab31();
t_693 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_692});
if (t_693) != 0 {
r_910 = k_strata_substrate_product_expressions_of__f2894fa0_u_o28(v_27, a1);
} else {
r_910 = k_strata_substrate_product_expressions_of__f2894fa0_u_o29(t_13, v_27, a1);
}
r_911 = r_910;
return r_911;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o28(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_694: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_695: Arc<String>;
let mut t_696: Tstd_Option_3ee93bd4;
let mut r_707: Tstd_Tuple2_32dfedd4;
let mut r_712: Tstd_Tuple2_32dfedd4;
let mut r_910: Tstd_Tuple2_32dfedd4;
t_694 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_695 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44();
t_696 = k_std_map_get_a108ffd7_u(t_694, v_27.clone(), t_695);
{ let __nm_s = t_696;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_697: Tstrata_types_Result_6525f067;
t_697 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_707 = Tstd_Tuple2_32dfedd4 { f_0: t_697, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_698: Tstrata_types_Json;
let mut t_699: Arc<String>;
let mut t_700: Arc<String>;
let mut t_701: Arc<String>;
let mut t_702: Arc<String>;
let mut t_703: Tstd_Tuple2_df67bd7f;
let mut t_704: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_705: Arc<String>;
let mut t_706: Tstd_Map_3e2222ea;
v_698 = __f0;
t_699 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_700 = __nm_cat(a1, &*{t_699});
t_701 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44();
t_702 = __nm_cat(t_700, &*{t_701});
t_703 = k_strata_substrate_product_text_to_ast_6607c626_u(v_698, t_702);
t_704 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_705 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44();
t_706 = k_std_map_insert_a965dc39_u(t_704, v_27, t_705, t_703.f_1);
r_707 = Tstd_Tuple2_32dfedd4 { f_0: t_703.f_0, f_1: t_706 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_707.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_709: Tstrata_types_Result_6525f067;
t_709 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_712 = Tstd_Tuple2_32dfedd4 { f_0: t_709, f_1: r_707.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_710: Arc<String>;
let mut t_711: Tstrata_types_Result_6525f067;
v_710 = __f0;
t_711 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_710)) };
r_712 = Tstd_Tuple2_32dfedd4 { f_0: t_711, f_1: r_707.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_910 = r_712;
return r_910;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o29(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_713: Arc<String>;
let mut t_714: u8;
let mut r_909: Tstd_Tuple2_32dfedd4;
let mut r_910: Tstd_Tuple2_32dfedd4;
t_713 = k_strata_substrate_product_expressions_of__f2894fa0_u_k7782f14f();
t_714 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_713});
if (t_714) != 0 {
r_909 = k_strata_substrate_product_expressions_of__f2894fa0_u_o30(v_27, a1);
} else {
r_909 = k_strata_substrate_product_expressions_of__f2894fa0_u_o31(t_13, v_27, a1);
}
r_910 = r_909;
return r_910;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o3(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_28: Arc<String>;
let mut t_29: u8;
let mut r_919: Tstd_Tuple2_32dfedd4;
let mut r_1385: Tstd_Tuple2_32dfedd4;
t_28 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5e3b165c();
t_29 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_28});
if (t_29) != 0 {
r_919 = k_strata_substrate_product_expressions_of__f2894fa0_u_o4(v_27, a1);
} else {
r_919 = k_strata_substrate_product_expressions_of__f2894fa0_u_o5(t_13, v_27, a1);
}
r_1385 = r_919;
return r_1385;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o30(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_715: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_716: Arc<String>;
let mut t_717: Tstd_Option_3ee93bd4;
let mut r_728: Tstd_Tuple2_32dfedd4;
let mut r_751: Tstd_Tuple2_32dfedd4;
let mut r_909: Tstd_Tuple2_32dfedd4;
t_715 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_716 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_717 = k_std_map_get_a108ffd7_u(t_715, v_27.clone(), t_716);
{ let __nm_s = t_717;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_718: Tstrata_types_Result_6525f067;
t_718 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_728 = Tstd_Tuple2_32dfedd4 { f_0: t_718, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_719: Tstrata_types_Json;
let mut t_720: Arc<String>;
let mut t_721: Arc<String>;
let mut t_722: Arc<String>;
let mut t_723: Arc<String>;
let mut t_724: Tstd_Tuple2_df67bd7f;
let mut t_725: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_726: Arc<String>;
let mut t_727: Tstd_Map_3e2222ea;
v_719 = __f0;
t_720 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_721 = __nm_cat(a1.clone(), &*{t_720});
t_722 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_723 = __nm_cat(t_721, &*{t_722});
t_724 = k_strata_substrate_product_text_to_ast_6607c626_u(v_719, t_723);
t_725 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_726 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_727 = k_std_map_insert_a965dc39_u(t_725, v_27, t_726, t_724.f_1);
r_728 = Tstd_Tuple2_32dfedd4 { f_0: t_724.f_0, f_1: t_727 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_728.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_730: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_731: Arc<String>;
let mut t_732: Tstd_Option_3ee93bd4;
let mut r_743: Tstd_Tuple2_32dfedd4;
let mut r_748: Tstd_Tuple2_32dfedd4;
t_730 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_731 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7();
t_732 = k_std_map_get_a108ffd7_u(t_730, r_728.f_1.clone(), t_731);
{ let __nm_s = t_732;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_733: Tstrata_types_Result_6525f067;
t_733 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_743 = Tstd_Tuple2_32dfedd4 { f_0: t_733, f_1: r_728.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_734: Tstrata_types_Json;
let mut t_735: Arc<String>;
let mut t_736: Arc<String>;
let mut t_737: Arc<String>;
let mut t_738: Arc<String>;
let mut t_739: Tstd_Tuple2_df67bd7f;
let mut t_740: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_741: Arc<String>;
let mut t_742: Tstd_Map_3e2222ea;
v_734 = __f0;
t_735 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_736 = __nm_cat(a1, &*{t_735});
t_737 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7();
t_738 = __nm_cat(t_736, &*{t_737});
t_739 = k_strata_substrate_product_text_to_ast_6607c626_u(v_734, t_738);
t_740 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_741 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7();
t_742 = k_std_map_insert_a965dc39_u(t_740, r_728.f_1, t_741, t_739.f_1);
r_743 = Tstd_Tuple2_32dfedd4 { f_0: t_739.f_0, f_1: t_742 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_743.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_745: Tstrata_types_Result_6525f067;
t_745 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_748 = Tstd_Tuple2_32dfedd4 { f_0: t_745, f_1: r_743.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_746: Arc<String>;
let mut t_747: Tstrata_types_Result_6525f067;
v_746 = __f0;
t_747 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_746)) };
r_748 = Tstd_Tuple2_32dfedd4 { f_0: t_747, f_1: r_743.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_751 = r_748;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_749: Arc<String>;
let mut t_750: Tstrata_types_Result_6525f067;
v_749 = __f0;
t_750 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_749)) };
r_751 = Tstd_Tuple2_32dfedd4 { f_0: t_750, f_1: r_728.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_909 = r_751;
return r_909;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o31(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_752: Arc<String>;
let mut t_753: u8;
let mut r_908: Tstd_Tuple2_32dfedd4;
let mut r_909: Tstd_Tuple2_32dfedd4;
t_752 = k_strata_substrate_product_expressions_of__f2894fa0_u_kfedc7e35();
t_753 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_752});
if (t_753) != 0 {
r_908 = k_strata_substrate_product_expressions_of__f2894fa0_u_o32(v_27, a1);
} else {
r_908 = k_strata_substrate_product_expressions_of__f2894fa0_u_o33(t_13, v_27, a1);
}
r_909 = r_908;
return r_909;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o32(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_754: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_755: Arc<String>;
let mut t_756: Tstd_Option_3ee93bd4;
let mut r_767: Tstd_Tuple2_32dfedd4;
let mut r_790: Tstd_Tuple2_32dfedd4;
let mut r_908: Tstd_Tuple2_32dfedd4;
t_754 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_755 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_756 = k_std_map_get_a108ffd7_u(t_754, v_27.clone(), t_755);
{ let __nm_s = t_756;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_757: Tstrata_types_Result_6525f067;
t_757 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_767 = Tstd_Tuple2_32dfedd4 { f_0: t_757, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_758: Tstrata_types_Json;
let mut t_759: Arc<String>;
let mut t_760: Arc<String>;
let mut t_761: Arc<String>;
let mut t_762: Arc<String>;
let mut t_763: Tstd_Tuple2_df67bd7f;
let mut t_764: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_765: Arc<String>;
let mut t_766: Tstd_Map_3e2222ea;
v_758 = __f0;
t_759 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_760 = __nm_cat(a1.clone(), &*{t_759});
t_761 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_762 = __nm_cat(t_760, &*{t_761});
t_763 = k_strata_substrate_product_text_to_ast_6607c626_u(v_758, t_762);
t_764 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_765 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_766 = k_std_map_insert_a965dc39_u(t_764, v_27, t_765, t_763.f_1);
r_767 = Tstd_Tuple2_32dfedd4 { f_0: t_763.f_0, f_1: t_766 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_767.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_769: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_770: Arc<String>;
let mut t_771: Tstd_Option_3ee93bd4;
let mut r_782: Tstd_Tuple2_32dfedd4;
let mut r_787: Tstd_Tuple2_32dfedd4;
t_769 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_770 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_771 = k_std_map_get_a108ffd7_u(t_769, r_767.f_1.clone(), t_770);
{ let __nm_s = t_771;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_772: Tstrata_types_Result_6525f067;
t_772 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_782 = Tstd_Tuple2_32dfedd4 { f_0: t_772, f_1: r_767.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_773: Tstrata_types_Json;
let mut t_774: Arc<String>;
let mut t_775: Arc<String>;
let mut t_776: Arc<String>;
let mut t_777: Arc<String>;
let mut t_778: Tstd_Tuple2_df67bd7f;
let mut t_779: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_780: Arc<String>;
let mut t_781: Tstd_Map_3e2222ea;
v_773 = __f0;
t_774 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_775 = __nm_cat(a1, &*{t_774});
t_776 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_777 = __nm_cat(t_775, &*{t_776});
t_778 = k_strata_substrate_product_text_to_ast_6607c626_u(v_773, t_777);
t_779 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_780 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_781 = k_std_map_insert_a965dc39_u(t_779, r_767.f_1, t_780, t_778.f_1);
r_782 = Tstd_Tuple2_32dfedd4 { f_0: t_778.f_0, f_1: t_781 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_782.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_784: Tstrata_types_Result_6525f067;
t_784 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_787 = Tstd_Tuple2_32dfedd4 { f_0: t_784, f_1: r_782.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_785: Arc<String>;
let mut t_786: Tstrata_types_Result_6525f067;
v_785 = __f0;
t_786 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_785)) };
r_787 = Tstd_Tuple2_32dfedd4 { f_0: t_786, f_1: r_782.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_790 = r_787;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_788: Arc<String>;
let mut t_789: Tstrata_types_Result_6525f067;
v_788 = __f0;
t_789 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_788)) };
r_790 = Tstd_Tuple2_32dfedd4 { f_0: t_789, f_1: r_767.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_908 = r_790;
return r_908;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o33(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_791: Arc<String>;
let mut t_792: u8;
let mut r_907: Tstd_Tuple2_32dfedd4;
let mut r_908: Tstd_Tuple2_32dfedd4;
t_791 = k_strata_substrate_product_expressions_of__f2894fa0_u_kdbc8f8f1();
t_792 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_791});
if (t_792) != 0 {
r_907 = k_strata_substrate_product_expressions_of__f2894fa0_u_o34(v_27, a1);
} else {
r_907 = k_strata_substrate_product_expressions_of__f2894fa0_u_o35(t_13, v_27, a1);
}
r_908 = r_907;
return r_908;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o34(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_793: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_794: Arc<String>;
let mut t_795: Tstd_Option_3ee93bd4;
let mut r_838: Tstd_Tuple2_32dfedd4;
let mut r_843: Tstd_Tuple2_32dfedd4;
let mut r_907: Tstd_Tuple2_32dfedd4;
t_793 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_794 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717();
t_795 = k_std_map_get_a108ffd7_u(t_793, v_27.clone(), t_794);
{ let __nm_s = t_795;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_796: Tstrata_types_Result_6525f067;
t_796 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_838 = Tstd_Tuple2_32dfedd4 { f_0: t_796, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_797: Tstrata_types_Json;
let mut r_834: Tstd_Tuple2_df67bd7f;
let mut t_835: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_836: Arc<String>;
let mut t_837: Tstd_Map_3e2222ea;
v_797 = __f0;
{ let __nm_s = v_797.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_807: Tstd_Map_3e2222ea;
let mut t_808: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_809: Tstd_Tuple2_47456d24;
let mut t_810: Tstd_Tuple2_47456d24;
let mut t_812: u64;
let mut t_813: u64;
let mut t_830: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_831: Tstd_Map_3e2222ea;
let mut t_832: Tstd_Tuple2_32dfedd4;
let mut t_833: Tstrata_types_Json;
v_807 = __f0.clone();
t_808 = k_std_map_entries_cdcfb600(v_807);
t_809 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_810 = t_809;
t_812 = 0u64;
t_813 = (t_808.len() as u64);
'l_L_814: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_811: Tstd_Tuple2_10f8778a;
let mut r_829: Tstd_Tuple2_47456d24;
if ((((t_812) >= (t_813)) as u8)) != 0 {
break 'l_L_814;
} else {
}
t_811 = t_808[__nm_ix(t_812)].clone();
{ let __nm_s = t_810.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_816: Arc<String>;
let mut t_817: Arc<String>;
let mut t_818: Arc<String>;
let mut t_819: Arc<String>;
let mut t_820: Arc<String>;
let mut t_821: Arc<String>;
let mut t_822: Arc<String>;
let mut t_823: Tstd_Tuple2_df67bd7f;
let mut t_824: Tstd_Tuple2_10f8778a;
let mut t_825: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_816 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_817 = __nm_cat(a1.clone(), &*{t_816});
t_818 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717();
t_819 = __nm_cat(t_817, &*{t_818});
t_820 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_821 = __nm_cat(t_819, &*{t_820});
t_822 = __nm_cat(t_821, &*{t_811.f_0.clone()});
t_823 = k_strata_substrate_product_text_to_ast_6607c626_u(t_811.f_1, t_822);
t_824 = Tstd_Tuple2_10f8778a { f_0: t_811.f_0, f_1: t_823.f_1 };
t_825 = { let mut __t = t_810.f_1; let __v = t_824; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_829 = Tstd_Tuple2_47456d24 { f_0: t_823.f_0, f_1: t_825 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_826: Arc<String>;
let mut t_827: Tstrata_types_Result_6525f067;
let mut t_828: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_826 = __f0;
t_827 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_826)) };
t_828 = { let mut __t = t_810.f_1; let __v = t_811; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_829 = Tstd_Tuple2_47456d24 { f_0: t_827, f_1: t_828 };
}
_ => {
__nm_trap();
}
}
}
t_810 = r_829;
t_812 = (t_812).wrapping_add(1u64);
}
t_830 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_831 = k_std_map_of_entries_4c8f995d_u(t_830, t_810.f_1);
t_832 = Tstd_Tuple2_32dfedd4 { f_0: t_810.f_0, f_1: t_831 };
t_833 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_832.f_1)) };
r_834 = Tstd_Tuple2_df67bd7f { f_0: t_832.f_0, f_1: t_833 };
}
_ => {
let mut t_798: Tstrata_types_Result_6525f067;
t_798 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_834 = Tstd_Tuple2_df67bd7f { f_0: t_798, f_1: v_797 };
}
}
}
t_835 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_836 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717();
t_837 = k_std_map_insert_a965dc39_u(t_835, v_27, t_836, r_834.f_1);
r_838 = Tstd_Tuple2_32dfedd4 { f_0: r_834.f_0, f_1: t_837 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_838.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_840: Tstrata_types_Result_6525f067;
t_840 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_843 = Tstd_Tuple2_32dfedd4 { f_0: t_840, f_1: r_838.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_841: Arc<String>;
let mut t_842: Tstrata_types_Result_6525f067;
v_841 = __f0;
t_842 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_841)) };
r_843 = Tstd_Tuple2_32dfedd4 { f_0: t_842, f_1: r_838.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_907 = r_843;
return r_907;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o35(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_844: Arc<String>;
let mut t_845: u8;
let mut r_906: Tstd_Tuple2_32dfedd4;
let mut r_907: Tstd_Tuple2_32dfedd4;
t_844 = k_strata_substrate_product_expressions_of__f2894fa0_u_k83f66610();
t_845 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_844});
if (t_845) != 0 {
let mut t_846: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_847: Arc<String>;
let mut t_848: Tstd_Option_3ee93bd4;
let mut r_859: Tstd_Tuple2_32dfedd4;
let mut r_864: Tstd_Tuple2_32dfedd4;
t_846 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_847 = k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558();
t_848 = k_std_map_get_a108ffd7_u(t_846, v_27.clone(), t_847);
{ let __nm_s = t_848;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_849: Tstrata_types_Result_6525f067;
t_849 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_859 = Tstd_Tuple2_32dfedd4 { f_0: t_849, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_850: Tstrata_types_Json;
let mut t_851: Arc<String>;
let mut t_852: Arc<String>;
let mut t_853: Arc<String>;
let mut t_854: Arc<String>;
let mut t_855: Tstd_Tuple2_df67bd7f;
let mut t_856: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_857: Arc<String>;
let mut t_858: Tstd_Map_3e2222ea;
v_850 = __f0;
t_851 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_852 = __nm_cat(a1, &*{t_851});
t_853 = k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558();
t_854 = __nm_cat(t_852, &*{t_853});
t_855 = k_strata_substrate_product_text_to_ast_6607c626_u(v_850, t_854);
t_856 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_857 = k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558();
t_858 = k_std_map_insert_a965dc39_u(t_856, v_27, t_857, t_855.f_1);
r_859 = Tstd_Tuple2_32dfedd4 { f_0: t_855.f_0, f_1: t_858 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_859.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_861: Tstrata_types_Result_6525f067;
t_861 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_864 = Tstd_Tuple2_32dfedd4 { f_0: t_861, f_1: r_859.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_862: Arc<String>;
let mut t_863: Tstrata_types_Result_6525f067;
v_862 = __f0;
t_863 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_862)) };
r_864 = Tstd_Tuple2_32dfedd4 { f_0: t_863, f_1: r_859.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_906 = r_864;
} else {
let mut t_865: Arc<String>;
let mut t_866: u8;
let mut r_905: Tstd_Tuple2_32dfedd4;
t_865 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3();
t_866 = __nm_seq(&*{t_13.f_0}, &*{t_865});
if (t_866) != 0 {
let mut t_867: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_868: Arc<String>;
let mut t_869: Tstd_Option_3ee93bd4;
let mut r_880: Tstd_Tuple2_32dfedd4;
let mut r_903: Tstd_Tuple2_32dfedd4;
t_867 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_868 = k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639();
t_869 = k_std_map_get_a108ffd7_u(t_867, v_27.clone(), t_868);
{ let __nm_s = t_869;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_870: Tstrata_types_Result_6525f067;
t_870 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_880 = Tstd_Tuple2_32dfedd4 { f_0: t_870, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_871: Tstrata_types_Json;
let mut t_872: Arc<String>;
let mut t_873: Arc<String>;
let mut t_874: Arc<String>;
let mut t_875: Arc<String>;
let mut t_876: Tstd_Tuple2_df67bd7f;
let mut t_877: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_878: Arc<String>;
let mut t_879: Tstd_Map_3e2222ea;
v_871 = __f0;
t_872 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_873 = __nm_cat(a1.clone(), &*{t_872});
t_874 = k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639();
t_875 = __nm_cat(t_873, &*{t_874});
t_876 = k_strata_substrate_product_text_to_ast_6607c626_u(v_871, t_875);
t_877 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_878 = k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639();
t_879 = k_std_map_insert_a965dc39_u(t_877, v_27, t_878, t_876.f_1);
r_880 = Tstd_Tuple2_32dfedd4 { f_0: t_876.f_0, f_1: t_879 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_880.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_882: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_883: Arc<String>;
let mut t_884: Tstd_Option_3ee93bd4;
let mut r_895: Tstd_Tuple2_32dfedd4;
let mut r_900: Tstd_Tuple2_32dfedd4;
t_882 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_883 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_884 = k_std_map_get_a108ffd7_u(t_882, r_880.f_1.clone(), t_883);
{ let __nm_s = t_884;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_885: Tstrata_types_Result_6525f067;
t_885 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_895 = Tstd_Tuple2_32dfedd4 { f_0: t_885, f_1: r_880.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_886: Tstrata_types_Json;
let mut t_887: Arc<String>;
let mut t_888: Arc<String>;
let mut t_889: Arc<String>;
let mut t_890: Arc<String>;
let mut t_891: Tstd_Tuple2_df67bd7f;
let mut t_892: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_893: Arc<String>;
let mut t_894: Tstd_Map_3e2222ea;
v_886 = __f0;
t_887 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_888 = __nm_cat(a1, &*{t_887});
t_889 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_890 = __nm_cat(t_888, &*{t_889});
t_891 = k_strata_substrate_product_text_to_ast_6607c626_u(v_886, t_890);
t_892 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_893 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_894 = k_std_map_insert_a965dc39_u(t_892, r_880.f_1, t_893, t_891.f_1);
r_895 = Tstd_Tuple2_32dfedd4 { f_0: t_891.f_0, f_1: t_894 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_895.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_897: Tstrata_types_Result_6525f067;
t_897 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_900 = Tstd_Tuple2_32dfedd4 { f_0: t_897, f_1: r_895.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_898: Arc<String>;
let mut t_899: Tstrata_types_Result_6525f067;
v_898 = __f0;
t_899 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_898)) };
r_900 = Tstd_Tuple2_32dfedd4 { f_0: t_899, f_1: r_895.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_903 = r_900;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_901: Arc<String>;
let mut t_902: Tstrata_types_Result_6525f067;
v_901 = __f0;
t_902 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_901)) };
r_903 = Tstd_Tuple2_32dfedd4 { f_0: t_902, f_1: r_880.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_905 = r_903;
} else {
let mut t_904: Tstrata_types_Result_6525f067;
t_904 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_905 = Tstd_Tuple2_32dfedd4 { f_0: t_904, f_1: v_27 };
}
r_906 = r_905;
}
r_907 = r_906;
return r_907;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o36(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_920: Arc<String>;
let mut t_921: u8;
let mut r_1384: Tstd_Tuple2_32dfedd4;
let mut r_1385: Tstd_Tuple2_32dfedd4;
t_920 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5459674();
t_921 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_920});
if (t_921) != 0 {
r_1384 = k_strata_substrate_product_expressions_of__f2894fa0_u_o37(v_27, a1);
} else {
r_1384 = k_strata_substrate_product_expressions_of__f2894fa0_u_o38(t_13, v_27, a1);
}
r_1385 = r_1384;
return r_1385;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o37(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_922: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_923: Arc<String>;
let mut t_924: Tstd_Option_3ee93bd4;
let mut r_967: Tstd_Tuple2_32dfedd4;
let mut r_972: Tstd_Tuple2_32dfedd4;
let mut r_1384: Tstd_Tuple2_32dfedd4;
t_922 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_923 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_924 = k_std_map_get_a108ffd7_u(t_922, v_27.clone(), t_923);
{ let __nm_s = t_924;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_925: Tstrata_types_Result_6525f067;
t_925 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_967 = Tstd_Tuple2_32dfedd4 { f_0: t_925, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_926: Tstrata_types_Json;
let mut r_963: Tstd_Tuple2_df67bd7f;
let mut t_964: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_965: Arc<String>;
let mut t_966: Tstd_Map_3e2222ea;
v_926 = __f0;
{ let __nm_s = v_926.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_936: Tstd_Map_3e2222ea;
let mut t_937: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_938: Tstd_Tuple2_47456d24;
let mut t_939: Tstd_Tuple2_47456d24;
let mut t_941: u64;
let mut t_942: u64;
let mut t_959: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_960: Tstd_Map_3e2222ea;
let mut t_961: Tstd_Tuple2_32dfedd4;
let mut t_962: Tstrata_types_Json;
v_936 = __f0.clone();
t_937 = k_std_map_entries_cdcfb600(v_936);
t_938 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_939 = t_938;
t_941 = 0u64;
t_942 = (t_937.len() as u64);
'l_L_943: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_940: Tstd_Tuple2_10f8778a;
let mut r_958: Tstd_Tuple2_47456d24;
if ((((t_941) >= (t_942)) as u8)) != 0 {
break 'l_L_943;
} else {
}
t_940 = t_937[__nm_ix(t_941)].clone();
{ let __nm_s = t_939.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_945: Arc<String>;
let mut t_946: Arc<String>;
let mut t_947: Arc<String>;
let mut t_948: Arc<String>;
let mut t_949: Arc<String>;
let mut t_950: Arc<String>;
let mut t_951: Arc<String>;
let mut t_952: Tstd_Tuple2_df67bd7f;
let mut t_953: Tstd_Tuple2_10f8778a;
let mut t_954: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_945 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_946 = __nm_cat(a1.clone(), &*{t_945});
t_947 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_948 = __nm_cat(t_946, &*{t_947});
t_949 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_950 = __nm_cat(t_948, &*{t_949});
t_951 = __nm_cat(t_950, &*{t_940.f_0.clone()});
t_952 = k_strata_substrate_product_text_to_ast_6607c626_u(t_940.f_1, t_951);
t_953 = Tstd_Tuple2_10f8778a { f_0: t_940.f_0, f_1: t_952.f_1 };
t_954 = { let mut __t = t_939.f_1; let __v = t_953; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_958 = Tstd_Tuple2_47456d24 { f_0: t_952.f_0, f_1: t_954 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_955: Arc<String>;
let mut t_956: Tstrata_types_Result_6525f067;
let mut t_957: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_955 = __f0;
t_956 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_955)) };
t_957 = { let mut __t = t_939.f_1; let __v = t_940; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_958 = Tstd_Tuple2_47456d24 { f_0: t_956, f_1: t_957 };
}
_ => {
__nm_trap();
}
}
}
t_939 = r_958;
t_941 = (t_941).wrapping_add(1u64);
}
t_959 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_960 = k_std_map_of_entries_4c8f995d_u(t_959, t_939.f_1);
t_961 = Tstd_Tuple2_32dfedd4 { f_0: t_939.f_0, f_1: t_960 };
t_962 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_961.f_1)) };
r_963 = Tstd_Tuple2_df67bd7f { f_0: t_961.f_0, f_1: t_962 };
}
_ => {
let mut t_927: Tstrata_types_Result_6525f067;
t_927 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_963 = Tstd_Tuple2_df67bd7f { f_0: t_927, f_1: v_926 };
}
}
}
t_964 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_965 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_966 = k_std_map_insert_a965dc39_u(t_964, v_27, t_965, r_963.f_1);
r_967 = Tstd_Tuple2_32dfedd4 { f_0: r_963.f_0, f_1: t_966 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_967.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_969: Tstrata_types_Result_6525f067;
t_969 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_972 = Tstd_Tuple2_32dfedd4 { f_0: t_969, f_1: r_967.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_970: Arc<String>;
let mut t_971: Tstrata_types_Result_6525f067;
v_970 = __f0;
t_971 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_970)) };
r_972 = Tstd_Tuple2_32dfedd4 { f_0: t_971, f_1: r_967.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1384 = r_972;
return r_1384;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o38(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_973: Arc<String>;
let mut t_974: u8;
let mut r_1383: Tstd_Tuple2_32dfedd4;
let mut r_1384: Tstd_Tuple2_32dfedd4;
t_973 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3764b246();
t_974 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_973});
if (t_974) != 0 {
r_1383 = k_strata_substrate_product_expressions_of__f2894fa0_u_o39(v_27, a1);
} else {
r_1383 = k_strata_substrate_product_expressions_of__f2894fa0_u_o40(t_13, v_27, a1);
}
r_1384 = r_1383;
return r_1384;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o39(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_975: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_976: Arc<String>;
let mut t_977: Tstd_Option_3ee93bd4;
let mut r_988: Tstd_Tuple2_32dfedd4;
let mut r_1043: Tstd_Tuple2_32dfedd4;
let mut r_1383: Tstd_Tuple2_32dfedd4;
t_975 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_976 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_977 = k_std_map_get_a108ffd7_u(t_975, v_27.clone(), t_976);
{ let __nm_s = t_977;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_978: Tstrata_types_Result_6525f067;
t_978 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_988 = Tstd_Tuple2_32dfedd4 { f_0: t_978, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_979: Tstrata_types_Json;
let mut t_980: Arc<String>;
let mut t_981: Arc<String>;
let mut t_982: Arc<String>;
let mut t_983: Arc<String>;
let mut t_984: Tstd_Tuple2_df67bd7f;
let mut t_985: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_986: Arc<String>;
let mut t_987: Tstd_Map_3e2222ea;
v_979 = __f0;
t_980 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_981 = __nm_cat(a1.clone(), &*{t_980});
t_982 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_983 = __nm_cat(t_981, &*{t_982});
t_984 = k_strata_substrate_product_text_to_ast_6607c626_u(v_979, t_983);
t_985 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_986 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_987 = k_std_map_insert_a965dc39_u(t_985, v_27, t_986, t_984.f_1);
r_988 = Tstd_Tuple2_32dfedd4 { f_0: t_984.f_0, f_1: t_987 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_988.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_990: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_991: Arc<String>;
let mut t_992: Tstd_Option_3ee93bd4;
let mut r_1035: Tstd_Tuple2_32dfedd4;
let mut r_1040: Tstd_Tuple2_32dfedd4;
t_990 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_991 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_992 = k_std_map_get_a108ffd7_u(t_990, r_988.f_1.clone(), t_991);
{ let __nm_s = t_992;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_993: Tstrata_types_Result_6525f067;
t_993 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1035 = Tstd_Tuple2_32dfedd4 { f_0: t_993, f_1: r_988.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_994: Tstrata_types_Json;
let mut r_1031: Tstd_Tuple2_df67bd7f;
let mut t_1032: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1033: Arc<String>;
let mut t_1034: Tstd_Map_3e2222ea;
v_994 = __f0;
{ let __nm_s = v_994.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_1004: Tstd_Map_3e2222ea;
let mut t_1005: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_1006: Tstd_Tuple2_47456d24;
let mut t_1007: Tstd_Tuple2_47456d24;
let mut t_1009: u64;
let mut t_1010: u64;
let mut t_1027: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1028: Tstd_Map_3e2222ea;
let mut t_1029: Tstd_Tuple2_32dfedd4;
let mut t_1030: Tstrata_types_Json;
v_1004 = __f0.clone();
t_1005 = k_std_map_entries_cdcfb600(v_1004);
t_1006 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_1007 = t_1006;
t_1009 = 0u64;
t_1010 = (t_1005.len() as u64);
'l_L_1011: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_1008: Tstd_Tuple2_10f8778a;
let mut r_1026: Tstd_Tuple2_47456d24;
if ((((t_1009) >= (t_1010)) as u8)) != 0 {
break 'l_L_1011;
} else {
}
t_1008 = t_1005[__nm_ix(t_1009)].clone();
{ let __nm_s = t_1007.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1013: Arc<String>;
let mut t_1014: Arc<String>;
let mut t_1015: Arc<String>;
let mut t_1016: Arc<String>;
let mut t_1017: Arc<String>;
let mut t_1018: Arc<String>;
let mut t_1019: Arc<String>;
let mut t_1020: Tstd_Tuple2_df67bd7f;
let mut t_1021: Tstd_Tuple2_10f8778a;
let mut t_1022: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_1013 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1014 = __nm_cat(a1.clone(), &*{t_1013});
t_1015 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_1016 = __nm_cat(t_1014, &*{t_1015});
t_1017 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1018 = __nm_cat(t_1016, &*{t_1017});
t_1019 = __nm_cat(t_1018, &*{t_1008.f_0.clone()});
t_1020 = k_strata_substrate_product_text_to_ast_6607c626_u(t_1008.f_1, t_1019);
t_1021 = Tstd_Tuple2_10f8778a { f_0: t_1008.f_0, f_1: t_1020.f_1 };
t_1022 = { let mut __t = t_1007.f_1; let __v = t_1021; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1026 = Tstd_Tuple2_47456d24 { f_0: t_1020.f_0, f_1: t_1022 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1023: Arc<String>;
let mut t_1024: Tstrata_types_Result_6525f067;
let mut t_1025: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_1023 = __f0;
t_1024 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1023)) };
t_1025 = { let mut __t = t_1007.f_1; let __v = t_1008; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1026 = Tstd_Tuple2_47456d24 { f_0: t_1024, f_1: t_1025 };
}
_ => {
__nm_trap();
}
}
}
t_1007 = r_1026;
t_1009 = (t_1009).wrapping_add(1u64);
}
t_1027 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1028 = k_std_map_of_entries_4c8f995d_u(t_1027, t_1007.f_1);
t_1029 = Tstd_Tuple2_32dfedd4 { f_0: t_1007.f_0, f_1: t_1028 };
t_1030 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_1029.f_1)) };
r_1031 = Tstd_Tuple2_df67bd7f { f_0: t_1029.f_0, f_1: t_1030 };
}
_ => {
let mut t_995: Tstrata_types_Result_6525f067;
t_995 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1031 = Tstd_Tuple2_df67bd7f { f_0: t_995, f_1: v_994 };
}
}
}
t_1032 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1033 = k_strata_substrate_product_expressions_of__f2894fa0_u_k6c932d1d();
t_1034 = k_std_map_insert_a965dc39_u(t_1032, r_988.f_1, t_1033, r_1031.f_1);
r_1035 = Tstd_Tuple2_32dfedd4 { f_0: r_1031.f_0, f_1: t_1034 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1035.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1037: Tstrata_types_Result_6525f067;
t_1037 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1040 = Tstd_Tuple2_32dfedd4 { f_0: t_1037, f_1: r_1035.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1038: Arc<String>;
let mut t_1039: Tstrata_types_Result_6525f067;
v_1038 = __f0;
t_1039 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1038)) };
r_1040 = Tstd_Tuple2_32dfedd4 { f_0: t_1039, f_1: r_1035.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1043 = r_1040;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1041: Arc<String>;
let mut t_1042: Tstrata_types_Result_6525f067;
v_1041 = __f0;
t_1042 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1041)) };
r_1043 = Tstd_Tuple2_32dfedd4 { f_0: t_1042, f_1: r_988.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1383 = r_1043;
return r_1383;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o4(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_30: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_31: Arc<String>;
let mut t_32: Tstd_Option_3ee93bd4;
let mut r_39: Tstd_Tuple2_32dfedd4;
let mut r_44: Tstd_Tuple2_32dfedd4;
let mut r_919: Tstd_Tuple2_32dfedd4;
t_30 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_31 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636c5c24();
t_32 = k_std_map_get_a108ffd7_u(t_30, v_27.clone(), t_31);
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_33: Tstrata_types_Result_6525f067;
t_33 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_39 = Tstd_Tuple2_32dfedd4 { f_0: t_33, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_34: Tstrata_types_Json;
let mut t_35: Tstd_Tuple2_df67bd7f;
let mut t_36: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_37: Arc<String>;
let mut t_38: Tstd_Map_3e2222ea;
v_34 = __f0;
t_35 = k_strata_substrate_product_text_to_ast_6607c626_u(v_34, a1);
t_36 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_37 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636c5c24();
t_38 = k_std_map_insert_a965dc39_u(t_36, v_27, t_37, t_35.f_1);
r_39 = Tstd_Tuple2_32dfedd4 { f_0: t_35.f_0, f_1: t_38 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_39.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_41: Tstrata_types_Result_6525f067;
t_41 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_44 = Tstd_Tuple2_32dfedd4 { f_0: t_41, f_1: r_39.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_42: Arc<String>;
let mut t_43: Tstrata_types_Result_6525f067;
v_42 = __f0;
t_43 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_42)) };
r_44 = Tstd_Tuple2_32dfedd4 { f_0: t_43, f_1: r_39.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_919 = r_44;
return r_919;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o40(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1044: Arc<String>;
let mut t_1045: u8;
let mut r_1382: Tstd_Tuple2_32dfedd4;
let mut r_1383: Tstd_Tuple2_32dfedd4;
t_1044 = k_strata_substrate_product_expressions_of__f2894fa0_u_k8e802345();
t_1045 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1044});
if (t_1045) != 0 {
r_1382 = k_strata_substrate_product_expressions_of__f2894fa0_u_o41(v_27, a1);
} else {
r_1382 = k_strata_substrate_product_expressions_of__f2894fa0_u_o42(t_13, v_27, a1);
}
r_1383 = r_1382;
return r_1383;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o41(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1046: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1047: Arc<String>;
let mut t_1048: Tstd_Option_3ee93bd4;
let mut r_1059: Tstd_Tuple2_32dfedd4;
let mut r_1064: Tstd_Tuple2_32dfedd4;
let mut r_1382: Tstd_Tuple2_32dfedd4;
t_1046 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1047 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1048 = k_std_map_get_a108ffd7_u(t_1046, v_27.clone(), t_1047);
{ let __nm_s = t_1048;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1049: Tstrata_types_Result_6525f067;
t_1049 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1059 = Tstd_Tuple2_32dfedd4 { f_0: t_1049, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1050: Tstrata_types_Json;
let mut t_1051: Arc<String>;
let mut t_1052: Arc<String>;
let mut t_1053: Arc<String>;
let mut t_1054: Arc<String>;
let mut t_1055: Tstd_Tuple2_df67bd7f;
let mut t_1056: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1057: Arc<String>;
let mut t_1058: Tstd_Map_3e2222ea;
v_1050 = __f0;
t_1051 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1052 = __nm_cat(a1, &*{t_1051});
t_1053 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1054 = __nm_cat(t_1052, &*{t_1053});
t_1055 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1050, t_1054);
t_1056 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1057 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1058 = k_std_map_insert_a965dc39_u(t_1056, v_27, t_1057, t_1055.f_1);
r_1059 = Tstd_Tuple2_32dfedd4 { f_0: t_1055.f_0, f_1: t_1058 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1059.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1061: Tstrata_types_Result_6525f067;
t_1061 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1064 = Tstd_Tuple2_32dfedd4 { f_0: t_1061, f_1: r_1059.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1062: Arc<String>;
let mut t_1063: Tstrata_types_Result_6525f067;
v_1062 = __f0;
t_1063 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1062)) };
r_1064 = Tstd_Tuple2_32dfedd4 { f_0: t_1063, f_1: r_1059.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1382 = r_1064;
return r_1382;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o42(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1065: Arc<String>;
let mut t_1066: u8;
let mut r_1381: Tstd_Tuple2_32dfedd4;
let mut r_1382: Tstd_Tuple2_32dfedd4;
t_1065 = k_strata_substrate_product_expressions_of__f2894fa0_u_k81f776f3();
t_1066 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1065});
if (t_1066) != 0 {
r_1381 = k_strata_substrate_product_expressions_of__f2894fa0_u_o43(v_27, a1);
} else {
r_1381 = k_strata_substrate_product_expressions_of__f2894fa0_u_o44(t_13, v_27, a1);
}
r_1382 = r_1381;
return r_1382;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o43(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1067: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1068: Arc<String>;
let mut t_1069: Tstd_Option_3ee93bd4;
let mut r_1080: Tstd_Tuple2_32dfedd4;
let mut r_1139: Tstd_Tuple2_32dfedd4;
let mut r_1381: Tstd_Tuple2_32dfedd4;
t_1067 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1068 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_1069 = k_std_map_get_a108ffd7_u(t_1067, v_27.clone(), t_1068);
{ let __nm_s = t_1069;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1070: Tstrata_types_Result_6525f067;
t_1070 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1080 = Tstd_Tuple2_32dfedd4 { f_0: t_1070, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1071: Tstrata_types_Json;
let mut t_1072: Arc<String>;
let mut t_1073: Arc<String>;
let mut t_1074: Arc<String>;
let mut t_1075: Arc<String>;
let mut t_1076: Tstd_Tuple2_df67bd7f;
let mut t_1077: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1078: Arc<String>;
let mut t_1079: Tstd_Map_3e2222ea;
v_1071 = __f0;
t_1072 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1073 = __nm_cat(a1.clone(), &*{t_1072});
t_1074 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_1075 = __nm_cat(t_1073, &*{t_1074});
t_1076 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1071, t_1075);
t_1077 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1078 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf9e9fd9c();
t_1079 = k_std_map_insert_a965dc39_u(t_1077, v_27, t_1078, t_1076.f_1);
r_1080 = Tstd_Tuple2_32dfedd4 { f_0: t_1076.f_0, f_1: t_1079 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1080.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1082: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1083: Arc<String>;
let mut t_1084: Tstd_Option_3ee93bd4;
let mut r_1095: Tstd_Tuple2_32dfedd4;
let mut r_1136: Tstd_Tuple2_32dfedd4;
t_1082 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1083 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_1084 = k_std_map_get_a108ffd7_u(t_1082, r_1080.f_1.clone(), t_1083);
{ let __nm_s = t_1084;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1085: Tstrata_types_Result_6525f067;
t_1085 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1095 = Tstd_Tuple2_32dfedd4 { f_0: t_1085, f_1: r_1080.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1086: Tstrata_types_Json;
let mut t_1087: Arc<String>;
let mut t_1088: Arc<String>;
let mut t_1089: Arc<String>;
let mut t_1090: Arc<String>;
let mut t_1091: Tstd_Tuple2_df67bd7f;
let mut t_1092: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1093: Arc<String>;
let mut t_1094: Tstd_Map_3e2222ea;
v_1086 = __f0;
t_1087 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1088 = __nm_cat(a1.clone(), &*{t_1087});
t_1089 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_1090 = __nm_cat(t_1088, &*{t_1089});
t_1091 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1086, t_1090);
t_1092 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1093 = k_strata_substrate_product_expressions_of__f2894fa0_u_kd75b9c46();
t_1094 = k_std_map_insert_a965dc39_u(t_1092, r_1080.f_1, t_1093, t_1091.f_1);
r_1095 = Tstd_Tuple2_32dfedd4 { f_0: t_1091.f_0, f_1: t_1094 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1095.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1097: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1098: Arc<String>;
let mut t_1099: Tstd_Option_3ee93bd4;
let mut r_1110: Tstd_Tuple2_32dfedd4;
let mut r_1133: Tstd_Tuple2_32dfedd4;
t_1097 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1098 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_1099 = k_std_map_get_a108ffd7_u(t_1097, r_1095.f_1.clone(), t_1098);
{ let __nm_s = t_1099;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1100: Tstrata_types_Result_6525f067;
t_1100 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1110 = Tstd_Tuple2_32dfedd4 { f_0: t_1100, f_1: r_1095.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1101: Tstrata_types_Json;
let mut t_1102: Arc<String>;
let mut t_1103: Arc<String>;
let mut t_1104: Arc<String>;
let mut t_1105: Arc<String>;
let mut t_1106: Tstd_Tuple2_df67bd7f;
let mut t_1107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1108: Arc<String>;
let mut t_1109: Tstd_Map_3e2222ea;
v_1101 = __f0;
t_1102 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1103 = __nm_cat(a1.clone(), &*{t_1102});
t_1104 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_1105 = __nm_cat(t_1103, &*{t_1104});
t_1106 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1101, t_1105);
t_1107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1108 = k_strata_substrate_product_expressions_of__f2894fa0_u_kbfd44c4b();
t_1109 = k_std_map_insert_a965dc39_u(t_1107, r_1095.f_1, t_1108, t_1106.f_1);
r_1110 = Tstd_Tuple2_32dfedd4 { f_0: t_1106.f_0, f_1: t_1109 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1110.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1113: Arc<String>;
let mut t_1114: Tstd_Option_3ee93bd4;
let mut r_1125: Tstd_Tuple2_32dfedd4;
let mut r_1130: Tstd_Tuple2_32dfedd4;
t_1112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1113 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_1114 = k_std_map_get_a108ffd7_u(t_1112, r_1110.f_1.clone(), t_1113);
{ let __nm_s = t_1114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1115: Tstrata_types_Result_6525f067;
t_1115 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1125 = Tstd_Tuple2_32dfedd4 { f_0: t_1115, f_1: r_1110.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1116: Tstrata_types_Json;
let mut t_1117: Arc<String>;
let mut t_1118: Arc<String>;
let mut t_1119: Arc<String>;
let mut t_1120: Arc<String>;
let mut t_1121: Tstd_Tuple2_df67bd7f;
let mut t_1122: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1123: Arc<String>;
let mut t_1124: Tstd_Map_3e2222ea;
v_1116 = __f0;
t_1117 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1118 = __nm_cat(a1, &*{t_1117});
t_1119 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_1120 = __nm_cat(t_1118, &*{t_1119});
t_1121 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1116, t_1120);
t_1122 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1123 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_1124 = k_std_map_insert_a965dc39_u(t_1122, r_1110.f_1, t_1123, t_1121.f_1);
r_1125 = Tstd_Tuple2_32dfedd4 { f_0: t_1121.f_0, f_1: t_1124 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1125.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1127: Tstrata_types_Result_6525f067;
t_1127 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1130 = Tstd_Tuple2_32dfedd4 { f_0: t_1127, f_1: r_1125.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1128: Arc<String>;
let mut t_1129: Tstrata_types_Result_6525f067;
v_1128 = __f0;
t_1129 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1128)) };
r_1130 = Tstd_Tuple2_32dfedd4 { f_0: t_1129, f_1: r_1125.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1133 = r_1130;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1131: Arc<String>;
let mut t_1132: Tstrata_types_Result_6525f067;
v_1131 = __f0;
t_1132 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1131)) };
r_1133 = Tstd_Tuple2_32dfedd4 { f_0: t_1132, f_1: r_1110.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1136 = r_1133;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1134: Arc<String>;
let mut t_1135: Tstrata_types_Result_6525f067;
v_1134 = __f0;
t_1135 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1134)) };
r_1136 = Tstd_Tuple2_32dfedd4 { f_0: t_1135, f_1: r_1095.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1139 = r_1136;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1137: Arc<String>;
let mut t_1138: Tstrata_types_Result_6525f067;
v_1137 = __f0;
t_1138 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1137)) };
r_1139 = Tstd_Tuple2_32dfedd4 { f_0: t_1138, f_1: r_1080.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1381 = r_1139;
return r_1381;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o44(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1140: Arc<String>;
let mut t_1141: u8;
let mut r_1380: Tstd_Tuple2_32dfedd4;
let mut r_1381: Tstd_Tuple2_32dfedd4;
t_1140 = k_strata_substrate_product_expressions_of__f2894fa0_u_k31973c69();
t_1141 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1140});
if (t_1141) != 0 {
r_1380 = k_strata_substrate_product_expressions_of__f2894fa0_u_o45(v_27, a1);
} else {
r_1380 = k_strata_substrate_product_expressions_of__f2894fa0_u_o46(t_13, v_27, a1);
}
r_1381 = r_1380;
return r_1381;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o45(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1142: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1143: Arc<String>;
let mut t_1144: Tstd_Option_3ee93bd4;
let mut r_1155: Tstd_Tuple2_32dfedd4;
let mut r_1160: Tstd_Tuple2_32dfedd4;
let mut r_1380: Tstd_Tuple2_32dfedd4;
t_1142 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1143 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_1144 = k_std_map_get_a108ffd7_u(t_1142, v_27.clone(), t_1143);
{ let __nm_s = t_1144;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1145: Tstrata_types_Result_6525f067;
t_1145 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1155 = Tstd_Tuple2_32dfedd4 { f_0: t_1145, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1146: Tstrata_types_Json;
let mut t_1147: Arc<String>;
let mut t_1148: Arc<String>;
let mut t_1149: Arc<String>;
let mut t_1150: Arc<String>;
let mut t_1151: Tstd_Tuple2_df67bd7f;
let mut t_1152: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1153: Arc<String>;
let mut t_1154: Tstd_Map_3e2222ea;
v_1146 = __f0;
t_1147 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1148 = __nm_cat(a1, &*{t_1147});
t_1149 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_1150 = __nm_cat(t_1148, &*{t_1149});
t_1151 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1146, t_1150);
t_1152 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1153 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_1154 = k_std_map_insert_a965dc39_u(t_1152, v_27, t_1153, t_1151.f_1);
r_1155 = Tstd_Tuple2_32dfedd4 { f_0: t_1151.f_0, f_1: t_1154 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1155.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1157: Tstrata_types_Result_6525f067;
t_1157 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1160 = Tstd_Tuple2_32dfedd4 { f_0: t_1157, f_1: r_1155.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1158: Arc<String>;
let mut t_1159: Tstrata_types_Result_6525f067;
v_1158 = __f0;
t_1159 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1158)) };
r_1160 = Tstd_Tuple2_32dfedd4 { f_0: t_1159, f_1: r_1155.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1380 = r_1160;
return r_1380;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o46(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1161: Arc<String>;
let mut t_1162: u8;
let mut r_1379: Tstd_Tuple2_32dfedd4;
let mut r_1380: Tstd_Tuple2_32dfedd4;
t_1161 = k_strata_substrate_product_expressions_of__f2894fa0_u_ka0f2ab31();
t_1162 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1161});
if (t_1162) != 0 {
r_1379 = k_strata_substrate_product_expressions_of__f2894fa0_u_o47(v_27, a1);
} else {
r_1379 = k_strata_substrate_product_expressions_of__f2894fa0_u_o48(t_13, v_27, a1);
}
r_1380 = r_1379;
return r_1380;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o47(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1163: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1164: Arc<String>;
let mut t_1165: Tstd_Option_3ee93bd4;
let mut r_1176: Tstd_Tuple2_32dfedd4;
let mut r_1181: Tstd_Tuple2_32dfedd4;
let mut r_1379: Tstd_Tuple2_32dfedd4;
t_1163 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1164 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44();
t_1165 = k_std_map_get_a108ffd7_u(t_1163, v_27.clone(), t_1164);
{ let __nm_s = t_1165;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1166: Tstrata_types_Result_6525f067;
t_1166 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1176 = Tstd_Tuple2_32dfedd4 { f_0: t_1166, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1167: Tstrata_types_Json;
let mut t_1168: Arc<String>;
let mut t_1169: Arc<String>;
let mut t_1170: Arc<String>;
let mut t_1171: Arc<String>;
let mut t_1172: Tstd_Tuple2_df67bd7f;
let mut t_1173: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1174: Arc<String>;
let mut t_1175: Tstd_Map_3e2222ea;
v_1167 = __f0;
t_1168 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1169 = __nm_cat(a1, &*{t_1168});
t_1170 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44();
t_1171 = __nm_cat(t_1169, &*{t_1170});
t_1172 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1167, t_1171);
t_1173 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1174 = k_strata_substrate_product_expressions_of__f2894fa0_u_k5a2e0c44();
t_1175 = k_std_map_insert_a965dc39_u(t_1173, v_27, t_1174, t_1172.f_1);
r_1176 = Tstd_Tuple2_32dfedd4 { f_0: t_1172.f_0, f_1: t_1175 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1176.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1178: Tstrata_types_Result_6525f067;
t_1178 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1181 = Tstd_Tuple2_32dfedd4 { f_0: t_1178, f_1: r_1176.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1179: Arc<String>;
let mut t_1180: Tstrata_types_Result_6525f067;
v_1179 = __f0;
t_1180 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1179)) };
r_1181 = Tstd_Tuple2_32dfedd4 { f_0: t_1180, f_1: r_1176.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1379 = r_1181;
return r_1379;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o48(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1182: Arc<String>;
let mut t_1183: u8;
let mut r_1378: Tstd_Tuple2_32dfedd4;
let mut r_1379: Tstd_Tuple2_32dfedd4;
t_1182 = k_strata_substrate_product_expressions_of__f2894fa0_u_k7782f14f();
t_1183 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1182});
if (t_1183) != 0 {
r_1378 = k_strata_substrate_product_expressions_of__f2894fa0_u_o49(v_27, a1);
} else {
r_1378 = k_strata_substrate_product_expressions_of__f2894fa0_u_o50(t_13, v_27, a1);
}
r_1379 = r_1378;
return r_1379;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o49(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1184: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1185: Arc<String>;
let mut t_1186: Tstd_Option_3ee93bd4;
let mut r_1197: Tstd_Tuple2_32dfedd4;
let mut r_1220: Tstd_Tuple2_32dfedd4;
let mut r_1378: Tstd_Tuple2_32dfedd4;
t_1184 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1185 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_1186 = k_std_map_get_a108ffd7_u(t_1184, v_27.clone(), t_1185);
{ let __nm_s = t_1186;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1187: Tstrata_types_Result_6525f067;
t_1187 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1197 = Tstd_Tuple2_32dfedd4 { f_0: t_1187, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1188: Tstrata_types_Json;
let mut t_1189: Arc<String>;
let mut t_1190: Arc<String>;
let mut t_1191: Arc<String>;
let mut t_1192: Arc<String>;
let mut t_1193: Tstd_Tuple2_df67bd7f;
let mut t_1194: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1195: Arc<String>;
let mut t_1196: Tstd_Map_3e2222ea;
v_1188 = __f0;
t_1189 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1190 = __nm_cat(a1.clone(), &*{t_1189});
t_1191 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_1192 = __nm_cat(t_1190, &*{t_1191});
t_1193 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1188, t_1192);
t_1194 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1195 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_1196 = k_std_map_insert_a965dc39_u(t_1194, v_27, t_1195, t_1193.f_1);
r_1197 = Tstd_Tuple2_32dfedd4 { f_0: t_1193.f_0, f_1: t_1196 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1197.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1199: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1200: Arc<String>;
let mut t_1201: Tstd_Option_3ee93bd4;
let mut r_1212: Tstd_Tuple2_32dfedd4;
let mut r_1217: Tstd_Tuple2_32dfedd4;
t_1199 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1200 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7();
t_1201 = k_std_map_get_a108ffd7_u(t_1199, r_1197.f_1.clone(), t_1200);
{ let __nm_s = t_1201;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1202: Tstrata_types_Result_6525f067;
t_1202 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1212 = Tstd_Tuple2_32dfedd4 { f_0: t_1202, f_1: r_1197.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1203: Tstrata_types_Json;
let mut t_1204: Arc<String>;
let mut t_1205: Arc<String>;
let mut t_1206: Arc<String>;
let mut t_1207: Arc<String>;
let mut t_1208: Tstd_Tuple2_df67bd7f;
let mut t_1209: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1210: Arc<String>;
let mut t_1211: Tstd_Map_3e2222ea;
v_1203 = __f0;
t_1204 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1205 = __nm_cat(a1, &*{t_1204});
t_1206 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7();
t_1207 = __nm_cat(t_1205, &*{t_1206});
t_1208 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1203, t_1207);
t_1209 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1210 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb11a5dd7();
t_1211 = k_std_map_insert_a965dc39_u(t_1209, r_1197.f_1, t_1210, t_1208.f_1);
r_1212 = Tstd_Tuple2_32dfedd4 { f_0: t_1208.f_0, f_1: t_1211 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1212.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1214: Tstrata_types_Result_6525f067;
t_1214 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1217 = Tstd_Tuple2_32dfedd4 { f_0: t_1214, f_1: r_1212.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1215: Arc<String>;
let mut t_1216: Tstrata_types_Result_6525f067;
v_1215 = __f0;
t_1216 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1215)) };
r_1217 = Tstd_Tuple2_32dfedd4 { f_0: t_1216, f_1: r_1212.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1220 = r_1217;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1218: Arc<String>;
let mut t_1219: Tstrata_types_Result_6525f067;
v_1218 = __f0;
t_1219 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1218)) };
r_1220 = Tstd_Tuple2_32dfedd4 { f_0: t_1219, f_1: r_1197.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1378 = r_1220;
return r_1378;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o5(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_45: Arc<String>;
let mut t_46: u8;
let mut r_918: Tstd_Tuple2_32dfedd4;
let mut r_919: Tstd_Tuple2_32dfedd4;
t_45 = k_strata_substrate_product_expressions_of__f2894fa0_u_kab8a5c43();
t_46 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_45});
if (t_46) != 0 {
r_918 = k_strata_substrate_product_expressions_of__f2894fa0_u_o6(v_27, a1);
} else {
r_918 = k_strata_substrate_product_expressions_of__f2894fa0_u_o11(t_13, v_27, a1);
}
r_919 = r_918;
return r_919;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o50(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1221: Arc<String>;
let mut t_1222: u8;
let mut r_1377: Tstd_Tuple2_32dfedd4;
let mut r_1378: Tstd_Tuple2_32dfedd4;
t_1221 = k_strata_substrate_product_expressions_of__f2894fa0_u_kfedc7e35();
t_1222 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1221});
if (t_1222) != 0 {
r_1377 = k_strata_substrate_product_expressions_of__f2894fa0_u_o51(v_27, a1);
} else {
r_1377 = k_strata_substrate_product_expressions_of__f2894fa0_u_o52(t_13, v_27, a1);
}
r_1378 = r_1377;
return r_1378;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o51(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1223: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1224: Arc<String>;
let mut t_1225: Tstd_Option_3ee93bd4;
let mut r_1236: Tstd_Tuple2_32dfedd4;
let mut r_1259: Tstd_Tuple2_32dfedd4;
let mut r_1377: Tstd_Tuple2_32dfedd4;
t_1223 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1224 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_1225 = k_std_map_get_a108ffd7_u(t_1223, v_27.clone(), t_1224);
{ let __nm_s = t_1225;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1226: Tstrata_types_Result_6525f067;
t_1226 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1236 = Tstd_Tuple2_32dfedd4 { f_0: t_1226, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1227: Tstrata_types_Json;
let mut t_1228: Arc<String>;
let mut t_1229: Arc<String>;
let mut t_1230: Arc<String>;
let mut t_1231: Arc<String>;
let mut t_1232: Tstd_Tuple2_df67bd7f;
let mut t_1233: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1234: Arc<String>;
let mut t_1235: Tstd_Map_3e2222ea;
v_1227 = __f0;
t_1228 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1229 = __nm_cat(a1.clone(), &*{t_1228});
t_1230 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_1231 = __nm_cat(t_1229, &*{t_1230});
t_1232 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1227, t_1231);
t_1233 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1234 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3e4f8d7e();
t_1235 = k_std_map_insert_a965dc39_u(t_1233, v_27, t_1234, t_1232.f_1);
r_1236 = Tstd_Tuple2_32dfedd4 { f_0: t_1232.f_0, f_1: t_1235 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1236.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1238: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1239: Arc<String>;
let mut t_1240: Tstd_Option_3ee93bd4;
let mut r_1251: Tstd_Tuple2_32dfedd4;
let mut r_1256: Tstd_Tuple2_32dfedd4;
t_1238 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1239 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1240 = k_std_map_get_a108ffd7_u(t_1238, r_1236.f_1.clone(), t_1239);
{ let __nm_s = t_1240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1241: Tstrata_types_Result_6525f067;
t_1241 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1251 = Tstd_Tuple2_32dfedd4 { f_0: t_1241, f_1: r_1236.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1242: Tstrata_types_Json;
let mut t_1243: Arc<String>;
let mut t_1244: Arc<String>;
let mut t_1245: Arc<String>;
let mut t_1246: Arc<String>;
let mut t_1247: Tstd_Tuple2_df67bd7f;
let mut t_1248: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1249: Arc<String>;
let mut t_1250: Tstd_Map_3e2222ea;
v_1242 = __f0;
t_1243 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1244 = __nm_cat(a1, &*{t_1243});
t_1245 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1246 = __nm_cat(t_1244, &*{t_1245});
t_1247 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1242, t_1246);
t_1248 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1249 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1250 = k_std_map_insert_a965dc39_u(t_1248, r_1236.f_1, t_1249, t_1247.f_1);
r_1251 = Tstd_Tuple2_32dfedd4 { f_0: t_1247.f_0, f_1: t_1250 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1251.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1253: Tstrata_types_Result_6525f067;
t_1253 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1256 = Tstd_Tuple2_32dfedd4 { f_0: t_1253, f_1: r_1251.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1254: Arc<String>;
let mut t_1255: Tstrata_types_Result_6525f067;
v_1254 = __f0;
t_1255 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1254)) };
r_1256 = Tstd_Tuple2_32dfedd4 { f_0: t_1255, f_1: r_1251.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1259 = r_1256;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1257: Arc<String>;
let mut t_1258: Tstrata_types_Result_6525f067;
v_1257 = __f0;
t_1258 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1257)) };
r_1259 = Tstd_Tuple2_32dfedd4 { f_0: t_1258, f_1: r_1236.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1377 = r_1259;
return r_1377;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o52(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1260: Arc<String>;
let mut t_1261: u8;
let mut r_1376: Tstd_Tuple2_32dfedd4;
let mut r_1377: Tstd_Tuple2_32dfedd4;
t_1260 = k_strata_substrate_product_expressions_of__f2894fa0_u_kdbc8f8f1();
t_1261 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1260});
if (t_1261) != 0 {
r_1376 = k_strata_substrate_product_expressions_of__f2894fa0_u_o53(v_27, a1);
} else {
r_1376 = k_strata_substrate_product_expressions_of__f2894fa0_u_o54(t_13, v_27, a1);
}
r_1377 = r_1376;
return r_1377;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o53(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1262: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1263: Arc<String>;
let mut t_1264: Tstd_Option_3ee93bd4;
let mut r_1307: Tstd_Tuple2_32dfedd4;
let mut r_1312: Tstd_Tuple2_32dfedd4;
let mut r_1376: Tstd_Tuple2_32dfedd4;
t_1262 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1263 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717();
t_1264 = k_std_map_get_a108ffd7_u(t_1262, v_27.clone(), t_1263);
{ let __nm_s = t_1264;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1265: Tstrata_types_Result_6525f067;
t_1265 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1307 = Tstd_Tuple2_32dfedd4 { f_0: t_1265, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1266: Tstrata_types_Json;
let mut r_1303: Tstd_Tuple2_df67bd7f;
let mut t_1304: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1305: Arc<String>;
let mut t_1306: Tstd_Map_3e2222ea;
v_1266 = __f0;
{ let __nm_s = v_1266.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_1276: Tstd_Map_3e2222ea;
let mut t_1277: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_1278: Tstd_Tuple2_47456d24;
let mut t_1279: Tstd_Tuple2_47456d24;
let mut t_1281: u64;
let mut t_1282: u64;
let mut t_1299: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1300: Tstd_Map_3e2222ea;
let mut t_1301: Tstd_Tuple2_32dfedd4;
let mut t_1302: Tstrata_types_Json;
v_1276 = __f0.clone();
t_1277 = k_std_map_entries_cdcfb600(v_1276);
t_1278 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_1279 = t_1278;
t_1281 = 0u64;
t_1282 = (t_1277.len() as u64);
'l_L_1283: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_1280: Tstd_Tuple2_10f8778a;
let mut r_1298: Tstd_Tuple2_47456d24;
if ((((t_1281) >= (t_1282)) as u8)) != 0 {
break 'l_L_1283;
} else {
}
t_1280 = t_1277[__nm_ix(t_1281)].clone();
{ let __nm_s = t_1279.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1285: Arc<String>;
let mut t_1286: Arc<String>;
let mut t_1287: Arc<String>;
let mut t_1288: Arc<String>;
let mut t_1289: Arc<String>;
let mut t_1290: Arc<String>;
let mut t_1291: Arc<String>;
let mut t_1292: Tstd_Tuple2_df67bd7f;
let mut t_1293: Tstd_Tuple2_10f8778a;
let mut t_1294: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_1285 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1286 = __nm_cat(a1.clone(), &*{t_1285});
t_1287 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717();
t_1288 = __nm_cat(t_1286, &*{t_1287});
t_1289 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1290 = __nm_cat(t_1288, &*{t_1289});
t_1291 = __nm_cat(t_1290, &*{t_1280.f_0.clone()});
t_1292 = k_strata_substrate_product_text_to_ast_6607c626_u(t_1280.f_1, t_1291);
t_1293 = Tstd_Tuple2_10f8778a { f_0: t_1280.f_0, f_1: t_1292.f_1 };
t_1294 = { let mut __t = t_1279.f_1; let __v = t_1293; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1298 = Tstd_Tuple2_47456d24 { f_0: t_1292.f_0, f_1: t_1294 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1295: Arc<String>;
let mut t_1296: Tstrata_types_Result_6525f067;
let mut t_1297: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_1295 = __f0;
t_1296 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1295)) };
t_1297 = { let mut __t = t_1279.f_1; let __v = t_1280; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1298 = Tstd_Tuple2_47456d24 { f_0: t_1296, f_1: t_1297 };
}
_ => {
__nm_trap();
}
}
}
t_1279 = r_1298;
t_1281 = (t_1281).wrapping_add(1u64);
}
t_1299 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1300 = k_std_map_of_entries_4c8f995d_u(t_1299, t_1279.f_1);
t_1301 = Tstd_Tuple2_32dfedd4 { f_0: t_1279.f_0, f_1: t_1300 };
t_1302 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_1301.f_1)) };
r_1303 = Tstd_Tuple2_df67bd7f { f_0: t_1301.f_0, f_1: t_1302 };
}
_ => {
let mut t_1267: Tstrata_types_Result_6525f067;
t_1267 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1303 = Tstd_Tuple2_df67bd7f { f_0: t_1267, f_1: v_1266 };
}
}
}
t_1304 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1305 = k_strata_substrate_product_expressions_of__f2894fa0_u_kf5fa6717();
t_1306 = k_std_map_insert_a965dc39_u(t_1304, v_27, t_1305, r_1303.f_1);
r_1307 = Tstd_Tuple2_32dfedd4 { f_0: r_1303.f_0, f_1: t_1306 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1307.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1309: Tstrata_types_Result_6525f067;
t_1309 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1312 = Tstd_Tuple2_32dfedd4 { f_0: t_1309, f_1: r_1307.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1310: Arc<String>;
let mut t_1311: Tstrata_types_Result_6525f067;
v_1310 = __f0;
t_1311 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1310)) };
r_1312 = Tstd_Tuple2_32dfedd4 { f_0: t_1311, f_1: r_1307.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1376 = r_1312;
return r_1376;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o54(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1313: Arc<String>;
let mut t_1314: u8;
let mut r_1375: Tstd_Tuple2_32dfedd4;
let mut r_1376: Tstd_Tuple2_32dfedd4;
t_1313 = k_strata_substrate_product_expressions_of__f2894fa0_u_k83f66610();
t_1314 = __nm_seq(&*{t_13.f_0.clone()}, &*{t_1313});
if (t_1314) != 0 {
let mut t_1315: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1316: Arc<String>;
let mut t_1317: Tstd_Option_3ee93bd4;
let mut r_1328: Tstd_Tuple2_32dfedd4;
let mut r_1333: Tstd_Tuple2_32dfedd4;
t_1315 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1316 = k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558();
t_1317 = k_std_map_get_a108ffd7_u(t_1315, v_27.clone(), t_1316);
{ let __nm_s = t_1317;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1318: Tstrata_types_Result_6525f067;
t_1318 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1328 = Tstd_Tuple2_32dfedd4 { f_0: t_1318, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1319: Tstrata_types_Json;
let mut t_1320: Arc<String>;
let mut t_1321: Arc<String>;
let mut t_1322: Arc<String>;
let mut t_1323: Arc<String>;
let mut t_1324: Tstd_Tuple2_df67bd7f;
let mut t_1325: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1326: Arc<String>;
let mut t_1327: Tstd_Map_3e2222ea;
v_1319 = __f0;
t_1320 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1321 = __nm_cat(a1, &*{t_1320});
t_1322 = k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558();
t_1323 = __nm_cat(t_1321, &*{t_1322});
t_1324 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1319, t_1323);
t_1325 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1326 = k_strata_substrate_product_expressions_of__f2894fa0_u_k262d3558();
t_1327 = k_std_map_insert_a965dc39_u(t_1325, v_27, t_1326, t_1324.f_1);
r_1328 = Tstd_Tuple2_32dfedd4 { f_0: t_1324.f_0, f_1: t_1327 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1328.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1330: Tstrata_types_Result_6525f067;
t_1330 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1333 = Tstd_Tuple2_32dfedd4 { f_0: t_1330, f_1: r_1328.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1331: Arc<String>;
let mut t_1332: Tstrata_types_Result_6525f067;
v_1331 = __f0;
t_1332 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1331)) };
r_1333 = Tstd_Tuple2_32dfedd4 { f_0: t_1332, f_1: r_1328.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1375 = r_1333;
} else {
let mut t_1334: Arc<String>;
let mut t_1335: u8;
let mut r_1374: Tstd_Tuple2_32dfedd4;
t_1334 = k_strata_substrate_product_expressions_of__f2894fa0_u_k3af607a3();
t_1335 = __nm_seq(&*{t_13.f_0}, &*{t_1334});
if (t_1335) != 0 {
let mut t_1336: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1337: Arc<String>;
let mut t_1338: Tstd_Option_3ee93bd4;
let mut r_1349: Tstd_Tuple2_32dfedd4;
let mut r_1372: Tstd_Tuple2_32dfedd4;
t_1336 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1337 = k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639();
t_1338 = k_std_map_get_a108ffd7_u(t_1336, v_27.clone(), t_1337);
{ let __nm_s = t_1338;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1339: Tstrata_types_Result_6525f067;
t_1339 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1349 = Tstd_Tuple2_32dfedd4 { f_0: t_1339, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1340: Tstrata_types_Json;
let mut t_1341: Arc<String>;
let mut t_1342: Arc<String>;
let mut t_1343: Arc<String>;
let mut t_1344: Arc<String>;
let mut t_1345: Tstd_Tuple2_df67bd7f;
let mut t_1346: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1347: Arc<String>;
let mut t_1348: Tstd_Map_3e2222ea;
v_1340 = __f0;
t_1341 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1342 = __nm_cat(a1.clone(), &*{t_1341});
t_1343 = k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639();
t_1344 = __nm_cat(t_1342, &*{t_1343});
t_1345 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1340, t_1344);
t_1346 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1347 = k_strata_substrate_product_expressions_of__f2894fa0_u_k427a4639();
t_1348 = k_std_map_insert_a965dc39_u(t_1346, v_27, t_1347, t_1345.f_1);
r_1349 = Tstd_Tuple2_32dfedd4 { f_0: t_1345.f_0, f_1: t_1348 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1349.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1351: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1352: Arc<String>;
let mut t_1353: Tstd_Option_3ee93bd4;
let mut r_1364: Tstd_Tuple2_32dfedd4;
let mut r_1369: Tstd_Tuple2_32dfedd4;
t_1351 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1352 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1353 = k_std_map_get_a108ffd7_u(t_1351, r_1349.f_1.clone(), t_1352);
{ let __nm_s = t_1353;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1354: Tstrata_types_Result_6525f067;
t_1354 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1364 = Tstd_Tuple2_32dfedd4 { f_0: t_1354, f_1: r_1349.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1355: Tstrata_types_Json;
let mut t_1356: Arc<String>;
let mut t_1357: Arc<String>;
let mut t_1358: Arc<String>;
let mut t_1359: Arc<String>;
let mut t_1360: Tstd_Tuple2_df67bd7f;
let mut t_1361: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1362: Arc<String>;
let mut t_1363: Tstd_Map_3e2222ea;
v_1355 = __f0;
t_1356 = k_strata_substrate_product_expressions_of__f2894fa0_u_k0e56b1c1();
t_1357 = __nm_cat(a1, &*{t_1356});
t_1358 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1359 = __nm_cat(t_1357, &*{t_1358});
t_1360 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1355, t_1359);
t_1361 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1362 = k_strata_substrate_product_expressions_of__f2894fa0_u_k636d0544();
t_1363 = k_std_map_insert_a965dc39_u(t_1361, r_1349.f_1, t_1362, t_1360.f_1);
r_1364 = Tstd_Tuple2_32dfedd4 { f_0: t_1360.f_0, f_1: t_1363 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1364.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1366: Tstrata_types_Result_6525f067;
t_1366 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1369 = Tstd_Tuple2_32dfedd4 { f_0: t_1366, f_1: r_1364.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1367: Arc<String>;
let mut t_1368: Tstrata_types_Result_6525f067;
v_1367 = __f0;
t_1368 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1367)) };
r_1369 = Tstd_Tuple2_32dfedd4 { f_0: t_1368, f_1: r_1364.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1372 = r_1369;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1370: Arc<String>;
let mut t_1371: Tstrata_types_Result_6525f067;
v_1370 = __f0;
t_1371 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1370)) };
r_1372 = Tstd_Tuple2_32dfedd4 { f_0: t_1371, f_1: r_1349.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1374 = r_1372;
} else {
let mut t_1373: Tstrata_types_Result_6525f067;
t_1373 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1374 = Tstd_Tuple2_32dfedd4 { f_0: t_1373, f_1: v_27 };
}
r_1375 = r_1374;
}
r_1376 = r_1375;
return r_1376;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o6(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<String>;
let mut t_49: Tstd_Option_3ee93bd4;
let mut r_56: Tstd_Tuple2_32dfedd4;
let mut r_226: Tstd_Tuple2_32dfedd4;
let mut r_918: Tstd_Tuple2_32dfedd4;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_49 = k_std_map_get_a108ffd7_u(t_47, v_27.clone(), t_48);
{ let __nm_s = t_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_50: Tstrata_types_Result_6525f067;
t_50 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_56 = Tstd_Tuple2_32dfedd4 { f_0: t_50, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_51: Tstrata_types_Json;
let mut t_52: Tstd_Tuple2_df67bd7f;
let mut t_53: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_54: Arc<String>;
let mut t_55: Tstd_Map_3e2222ea;
v_51 = __f0;
t_52 = k_strata_substrate_product_text_to_ast_6607c626_u(v_51, a1.clone());
t_53 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_54 = k_strata_substrate_product_expressions_of__f2894fa0_u_k10217586();
t_55 = k_std_map_insert_a965dc39_u(t_53, v_27, t_54, t_52.f_1);
r_56 = Tstd_Tuple2_32dfedd4 { f_0: t_52.f_0, f_1: t_55 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_56.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_226 = k_strata_substrate_product_expressions_of__f2894fa0_u_o7(r_56, a1);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_224: Arc<String>;
let mut t_225: Tstrata_types_Result_6525f067;
v_224 = __f0.clone();
t_225 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_224)) };
r_226 = Tstd_Tuple2_32dfedd4 { f_0: t_225, f_1: r_56.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_918 = r_226;
return r_918;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o7(mut r_56: Tstd_Tuple2_32dfedd4, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Arc<String>;
let mut t_60: Tstd_Option_3ee93bd4;
let mut r_218: Tstd_Tuple2_32dfedd4;
let mut r_223: Tstd_Tuple2_32dfedd4;
let mut r_226: Tstd_Tuple2_32dfedd4;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_strata_substrate_product_expressions_of__f2894fa0_u_k968e58d9();
t_60 = k_std_map_get_a108ffd7_u(t_58, r_56.f_1.clone(), t_59);
{ let __nm_s = t_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_61: Tstrata_types_Result_6525f067;
t_61 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_218 = Tstd_Tuple2_32dfedd4 { f_0: t_61, f_1: r_56.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_62: Tstrata_types_Json;
v_62 = __f0;
r_218 = k_strata_substrate_product_expressions_of__f2894fa0_u_o8(v_62, a1, r_56);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_218.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_220: Tstrata_types_Result_6525f067;
t_220 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_223 = Tstd_Tuple2_32dfedd4 { f_0: t_220, f_1: r_218.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_221: Arc<String>;
let mut t_222: Tstrata_types_Result_6525f067;
v_221 = __f0;
t_222 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_221)) };
r_223 = Tstd_Tuple2_32dfedd4 { f_0: t_222, f_1: r_218.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_226 = r_223;
return r_226;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o8(mut v_62: Tstrata_types_Json, mut a1: Arc<String>, mut r_56: Tstd_Tuple2_32dfedd4) -> Tstd_Tuple2_32dfedd4 {
let mut r_214: Tstd_Tuple2_df67bd7f;
let mut t_215: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_216: Arc<String>;
let mut t_217: Tstd_Map_3e2222ea;
let mut r_218: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_62.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_70: Arc<Vec<Tstrata_types_Json>>;
v_70 = __f0.clone();
r_214 = k_strata_substrate_product_expressions_of__f2894fa0_u_o9(v_70, a1);
}
_ => {
let mut t_63: Tstrata_types_Result_6525f067;
t_63 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_214 = Tstd_Tuple2_df67bd7f { f_0: t_63, f_1: v_62 };
}
}
}
t_215 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_216 = k_strata_substrate_product_expressions_of__f2894fa0_u_k968e58d9();
t_217 = k_std_map_insert_a965dc39_u(t_215, r_56.f_1, t_216, r_214.f_1);
r_218 = Tstd_Tuple2_32dfedd4 { f_0: r_214.f_0, f_1: t_217 };
return r_218;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o9(mut v_70: Arc<Vec<Tstrata_types_Json>>, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_71: Big;
let mut t_72: Big;
let mut t_73: Arc<Vec<Big>>;
let mut t_74: Tstd_Tuple2_fb7c312f;
let mut t_75: Tstd_Tuple2_fb7c312f;
let mut t_77: u64;
let mut t_78: u64;
let mut t_211: Tstrata_types_Json;
let mut r_214: Tstd_Tuple2_df67bd7f;
t_71 = Big::S(0i64);
t_72 = __nm_bofu((((v_70.len() as u64)) as u128));
t_73 = k_std_array_range_b5e8a0dd_u(t_71, t_72);
t_74 = k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926();
t_75 = t_74;
t_77 = 0u64;
t_78 = (t_73.len() as u64);
'l_L_79: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_76: Big;
let mut r_210: Tstd_Tuple2_fb7c312f;
if ((((t_77) >= (t_78)) as u8)) != 0 {
break 'l_L_79;
} else {
}
t_76 = t_73[__nm_ix(t_77)].clone();
{ let __nm_s = t_75.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_210 = k_strata_substrate_product_expressions_of__f2894fa0_u_o10(v_70.clone(), t_76, a1.clone(), t_75);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_205: Arc<String>;
let mut t_206: Tstrata_types_Result_6525f067;
let mut t_207: Big;
let mut t_208: Tstrata_types_Json;
let mut t_209: Arc<Vec<Tstrata_types_Json>>;
v_205 = __f0.clone();
t_206 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_205)) };
t_207 = __nm_bofu((((v_70.len() as u64)) as u128));
if (((__nm_blt(t_76.clone(), Big::S(0i64))) | (__nm_ble(t_207, t_76.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_208 = v_70[__nm_ix(((__nm_btos(t_76)) as u64))].clone();
t_209 = { let mut __t = t_75.f_1; let __v = t_208; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_210 = Tstd_Tuple2_fb7c312f { f_0: t_206, f_1: t_209 };
}
_ => {
__nm_trap();
}
}
}
t_75 = r_210;
t_77 = (t_77).wrapping_add(1u64);
}
t_211 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_75.f_1)) };
r_214 = Tstd_Tuple2_df67bd7f { f_0: t_75.f_0, f_1: t_211 };
return r_214;
}

pub fn k_strata_substrate_product_expressions_of__f5ffb31c(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__f5ffb31c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672__nm_init() -> Arc<String> {
return Arc::new(String::from("condition"));
}

pub fn k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672() -> Arc<String> { __nm_konst(5961130297547599655u64, "k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672", k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672__nm_init) }

fn k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc() -> Tstrata_types_Result_6525f067 { __nm_konst(17997122336365443321u64, "k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc", k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc__nm_init) }

fn k_strata_substrate_product_expressions_of__f5ffb31c_k5868fba6__nm_init() -> Arc<String> {
return Arc::new(String::from("."));
}

pub fn k_strata_substrate_product_expressions_of__f5ffb31c_k5868fba6() -> Arc<String> { __nm_konst(10465151146230092675u64, "k_strata_substrate_product_expressions_of__f5ffb31c_k5868fba6", k_strata_substrate_product_expressions_of__f5ffb31c_k5868fba6__nm_init) }

pub fn k_strata_substrate_product_expressions_of__f5ffb31c_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_27: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<String>;
let mut t_14: Tstd_Option_3ee93bd4;
let mut r_25: Tstd_Tuple2_32dfedd4;
let mut t_26: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672();
t_14 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_15: Tstrata_types_Result_6525f067;
t_15 = k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc();
r_25 = Tstd_Tuple2_32dfedd4 { f_0: t_15, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstd_Tuple2_df67bd7f;
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Arc<String>;
let mut t_24: Tstd_Map_3e2222ea;
v_16 = __f0;
t_17 = k_strata_substrate_product_expressions_of__f5ffb31c_k5868fba6();
t_18 = __nm_cat(a0, &*{t_17});
t_19 = k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672();
t_20 = __nm_cat(t_18, &*{t_19});
t_21 = k_strata_substrate_product_text_to_ast_6607c626_u(v_16, t_20);
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_strata_substrate_product_expressions_of__f5ffb31c_k302a5672();
t_24 = k_std_map_insert_a965dc39_u(t_22, v_11, t_23, t_21.f_1);
r_25 = Tstd_Tuple2_32dfedd4 { f_0: t_21.f_0, f_1: t_24 };
}
_ => {
__nm_trap();
}
}
}
t_26 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_25.f_1)) };
r_27 = Tstd_Tuple2_df67bd7f { f_0: r_25.f_0, f_1: t_26 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc();
r_27 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_27;
}

pub fn k_strata_substrate_product_is_product_id_c9d60a64(mut a0: Arc<String>) -> u8 {
let mut x_0: Arc<Vec<u32>>;
let mut t_1: Big;
let mut t_2: Big;
let mut t_3: u8;
let mut r_20: u8;
x_0 = k_std_str_chars_34ebed42(a0.clone());
t_1 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_2 = Big::S(64i64);
t_3 = __nm_ble(t_1, t_2);
if (t_3) != 0 {
let mut t_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: u8;
let mut r_19: u8;
t_4 = __nm_bofu((((x_0.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_beq(t_4, t_5);
if (t_6) != 0 {
r_10 = 0u8;
} else {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: u32;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((x_0.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.substrate.product.is_product_id", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
t_9 = {x_0}[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_std_char_is_ascii_lower_bf9a6c9e(t_9);
}
if (r_10) != 0 {
let mut t_18: Arc<dyn Fn(u32) -> u8>;
t_18 = { (Arc::new(move |_a0: u32| -> u8 { k_strata_substrate_product_is_product_id_c9d60a64_l_11(_a0) }) as Arc<dyn Fn(u32) -> u8>) };
r_19 = k_std_str_all_chars_2cab6ee1_u(a0, t_18);
} else {
r_19 = 0u8;
}
r_20 = r_19;
} else {
r_20 = 0u8;
}
return r_20;
}

pub fn k_strata_substrate_product_is_product_id_c9d60a64_l_11(mut a0: u32) -> u8 {
let mut t_12: u8;
let mut r_17: u8;
t_12 = k_std_char_is_ascii_lower_bf9a6c9e(a0);
if (t_12) != 0 {
r_17 = 1u8;
} else {
let mut t_13: u8;
let mut r_16: u8;
t_13 = k_std_char_is_ascii_digit_17c11b4a(a0);
if (t_13) != 0 {
r_16 = 1u8;
} else {
let mut t_14: Big;
let mut t_15: Big;
t_14 = k_std_char_code_b1b749bb(a0);
t_15 = Big::S(45i64);
r_16 = __nm_beq(t_14, t_15);
}
r_17 = r_16;
}
return r_17;
}

pub fn k_strata_substrate_product_parse_list_03a31595_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b161a16>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId>) -> Tstd_Tuple2_daa077fa {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_daa077fa;
t_0 = k_strata_substrate_product_parse_list_03a31595_u_k3142fec1();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_03a31595_u_k966d896d();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_03a31595_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_f397ee50;
t_12 = k_strata_substrate_product_parse_list_03a31595_u_k72d4062a();
r_117 = Tstd_Tuple2_daa077fa { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_daa077fa;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_f397ee50;
t_14 = k_strata_substrate_product_parse_list_03a31595_u_k72d4062a();
r_116 = Tstd_Tuple2_daa077fa { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_f397ee50;
let mut t_32: Tstrata_types_Result_f397ee50;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_daa077fa;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_03a31595_u_k72d4062a();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_f397ee50;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f397ee50::C0(__f0) => {
let mut v_37: Tstd_Map_6067714f;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_f397ee50;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_03a31595_u_k36404688();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_03a31595_u_k36404688();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_03a31595_u_k36404688();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_6b161a16;
let mut r_98: Tstrata_types_Result_f397ee50;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6b161a16::C0(__f0) => {
let mut v_84: Tstrata_types_NoticeTemplateDecl;
let mut x_85: Tstrata_types_TemplateId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_f397ee50;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_ed48918e_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_03a31595_u_k9acd71d7();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_6067714f;
t_91 = k_std_map_insert_8bfa2cff_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_6b161a16::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_03a31595_u_k966d896d();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_03a31595_u_k966d896d();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_f397ee50::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f397ee50::C0(__f0) => {
let mut v_107: Tstd_Map_6067714f;
let mut t_108: Tstrata_types_Result_f397ee50;
v_107 = __f0;
t_108 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(v_107)) };
r_111 = Tstd_Tuple2_daa077fa { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_f397ee50::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_f397ee50;
v_109 = __f0;
t_110 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(v_109)) };
r_111 = Tstd_Tuple2_daa077fa { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_f397ee50;
t_16 = k_strata_substrate_product_parse_list_03a31595_u_k730d3f99();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_17)) };
r_116 = Tstd_Tuple2_daa077fa { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_03a31595_u_k72d4062a__nm_init() -> Tstrata_types_Result_f397ee50 {
let mut t_0: Tstd_Map_6067714f;
t_0 = k_std_map_empty_bfe20ba6();
return Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_03a31595_u_k72d4062a() -> Tstrata_types_Result_f397ee50 { __nm_konst(11733921161810657453u64, "k_strata_substrate_product_parse_list_03a31595_u_k72d4062a", k_strata_substrate_product_parse_list_03a31595_u_k72d4062a__nm_init) }

pub fn k_strata_substrate_product_parse_list_03a31595_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_1bbbc158_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_53ab3231>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingId>) -> Tstd_Tuple2_f89c4f6b {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_f89c4f6b;
t_0 = k_strata_substrate_product_parse_list_1bbbc158_u_k7a61b3de();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_1bbbc158_u_k7cee1111();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_1bbbc158_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_1827b603;
t_12 = k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b();
r_117 = Tstd_Tuple2_f89c4f6b { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_f89c4f6b;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_1827b603;
t_14 = k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b();
r_116 = Tstd_Tuple2_f89c4f6b { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_1827b603;
let mut t_32: Tstrata_types_Result_1827b603;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_f89c4f6b;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_1827b603;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1827b603::C0(__f0) => {
let mut v_37: Tstd_Map_ca3cda9c;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_1827b603;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_1bbbc158_u_k34953727();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_1bbbc158_u_k34953727();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_1bbbc158_u_k34953727();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_53ab3231;
let mut r_98: Tstrata_types_Result_1827b603;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_53ab3231::C0(__f0) => {
let mut v_84: Tstrata_types_SettingDef;
let mut x_85: Tstrata_types_SettingId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_1827b603;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_cfe66c13_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_1bbbc158_u_kda7474ea();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_ca3cda9c;
t_91 = k_std_map_insert_7019178c_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_53ab3231::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_1bbbc158_u_k7cee1111();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_1bbbc158_u_k7cee1111();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_1827b603::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1827b603::C0(__f0) => {
let mut v_107: Tstd_Map_ca3cda9c;
let mut t_108: Tstrata_types_Result_1827b603;
v_107 = __f0;
t_108 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(v_107)) };
r_111 = Tstd_Tuple2_f89c4f6b { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_1827b603::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_1827b603;
v_109 = __f0;
t_110 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(v_109)) };
r_111 = Tstd_Tuple2_f89c4f6b { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_1827b603;
t_16 = k_strata_substrate_product_parse_list_1bbbc158_u_kab8887fc();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_17)) };
r_116 = Tstd_Tuple2_f89c4f6b { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b__nm_init() -> Tstrata_types_Result_1827b603 {
let mut t_0: Tstd_Map_ca3cda9c;
t_0 = k_std_map_empty_a2c469c7();
return Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b() -> Tstrata_types_Result_1827b603 { __nm_konst(17459079822654776465u64, "k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b", k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b__nm_init) }

pub fn k_strata_substrate_product_parse_list_1bbbc158_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_27ef959f_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit>) -> Tstd_Tuple2_4b8b992a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_4b8b992a;
t_0 = k_strata_substrate_product_parse_list_27ef959f_u_kfe7518a0();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_27ef959f_u_k695c1b2e();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_27ef959f_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_c923305f;
t_12 = k_strata_substrate_product_parse_list_27ef959f_u_k7468871a();
r_117 = Tstd_Tuple2_4b8b992a { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_4b8b992a;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_c923305f;
t_14 = k_strata_substrate_product_parse_list_27ef959f_u_k7468871a();
r_116 = Tstd_Tuple2_4b8b992a { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_c923305f;
let mut t_32: Tstrata_types_Result_c923305f;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_4b8b992a;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_27ef959f_u_k7468871a();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_c923305f;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c923305f::C0(__f0) => {
let mut v_37: Tstd_Map_918c0c4a;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_c923305f;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_27ef959f_u_keaf7e828();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_27ef959f_u_keaf7e828();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_27ef959f_u_keaf7e828();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_0c3b7cdf;
let mut r_98: Tstrata_types_Result_c923305f;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c3b7cdf::C0(__f0) => {
let mut v_84: Tstrata_types_LedgerUnitDecl;
let mut x_85: Tstrata_types_LedgerUnit;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_c923305f;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_cccebae6_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_27ef959f_u_kfae9073b();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_918c0c4a;
t_91 = k_std_map_insert_8c89215b_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_0c3b7cdf::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_27ef959f_u_k695c1b2e();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_27ef959f_u_k695c1b2e();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_c923305f::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c923305f::C0(__f0) => {
let mut v_107: Tstd_Map_918c0c4a;
let mut t_108: Tstrata_types_Result_c923305f;
v_107 = __f0;
t_108 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(v_107)) };
r_111 = Tstd_Tuple2_4b8b992a { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_c923305f::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_c923305f;
v_109 = __f0;
t_110 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(v_109)) };
r_111 = Tstd_Tuple2_4b8b992a { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_c923305f;
t_16 = k_strata_substrate_product_parse_list_27ef959f_u_kfa5cccb9();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_17)) };
r_116 = Tstd_Tuple2_4b8b992a { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_27ef959f_u_k7468871a__nm_init() -> Tstrata_types_Result_c923305f {
let mut t_0: Tstd_Map_918c0c4a;
t_0 = k_std_map_empty_51f5c724();
return Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_27ef959f_u_k7468871a() -> Tstrata_types_Result_c923305f { __nm_konst(3745411270719057379u64, "k_strata_substrate_product_parse_list_27ef959f_u_k7468871a", k_strata_substrate_product_parse_list_27ef959f_u_k7468871a__nm_init) }

pub fn k_strata_substrate_product_parse_list_27ef959f_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_4f74e55d_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_549cf52b>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName>) -> Tstd_Tuple2_08d16738 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_08d16738;
t_0 = k_strata_substrate_product_parse_list_4f74e55d_u_k3023a5f0();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_4f74e55d_u_ke62d9e95();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_4f74e55d_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_e7d1b428;
t_12 = k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1();
r_117 = Tstd_Tuple2_08d16738 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_08d16738;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_e7d1b428;
t_14 = k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1();
r_116 = Tstd_Tuple2_08d16738 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_e7d1b428;
let mut t_32: Tstrata_types_Result_e7d1b428;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_08d16738;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_e7d1b428;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_e7d1b428::C0(__f0) => {
let mut v_37: Tstd_Map_19741f96;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_e7d1b428;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_4f74e55d_u_kcbe1451b();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_4f74e55d_u_kcbe1451b();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_4f74e55d_u_kcbe1451b();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_549cf52b;
let mut r_98: Tstrata_types_Result_e7d1b428;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_549cf52b::C0(__f0) => {
let mut v_84: Tstrata_types_LedgerPoolDecl;
let mut x_85: Tstrata_types_LedgerPoolName;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_e7d1b428;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_b0354769_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_4f74e55d_u_k0cdf094a();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_19741f96;
t_91 = k_std_map_insert_5d476e96_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_549cf52b::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_4f74e55d_u_ke62d9e95();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_4f74e55d_u_ke62d9e95();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_e7d1b428::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e7d1b428::C0(__f0) => {
let mut v_107: Tstd_Map_19741f96;
let mut t_108: Tstrata_types_Result_e7d1b428;
v_107 = __f0;
t_108 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(v_107)) };
r_111 = Tstd_Tuple2_08d16738 { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_e7d1b428::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_e7d1b428;
v_109 = __f0;
t_110 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(v_109)) };
r_111 = Tstd_Tuple2_08d16738 { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_e7d1b428;
t_16 = k_strata_substrate_product_parse_list_4f74e55d_u_k95d5a00c();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_17)) };
r_116 = Tstd_Tuple2_08d16738 { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1__nm_init() -> Tstrata_types_Result_e7d1b428 {
let mut t_0: Tstd_Map_19741f96;
t_0 = k_std_map_empty_80467b7b();
return Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1() -> Tstrata_types_Result_e7d1b428 { __nm_konst(6608366046515997731u64, "k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1", k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1__nm_init) }

pub fn k_strata_substrate_product_parse_list_4f74e55d_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_5a015007_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId>) -> Tstd_Tuple2_b488f046 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_b488f046;
t_0 = k_strata_substrate_product_parse_list_5a015007_u_k58644694();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_5a015007_u_k5e160292();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_5a015007_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_68f31d50;
t_12 = k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6();
r_117 = Tstd_Tuple2_b488f046 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_b488f046;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_68f31d50;
t_14 = k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6();
r_116 = Tstd_Tuple2_b488f046 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_68f31d50;
let mut t_32: Tstrata_types_Result_68f31d50;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_b488f046;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_68f31d50;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_68f31d50::C0(__f0) => {
let mut v_37: Tstd_Map_f76c967d;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_68f31d50;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_5a015007_u_k4f131b5d();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_5a015007_u_k4f131b5d();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_5a015007_u_k4f131b5d();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_b1c04f2e;
let mut r_98: Tstrata_types_Result_68f31d50;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b1c04f2e::C0(__f0) => {
let mut v_84: Tstrata_types_SeparationDef;
let mut x_85: Tstrata_types_SeparationId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_68f31d50;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_9bc28bfd_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_5a015007_u_k8349c334();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_f76c967d;
t_91 = k_std_map_insert_fcfffe62_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_b1c04f2e::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_5a015007_u_k5e160292();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_5a015007_u_k5e160292();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_68f31d50::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68f31d50::C0(__f0) => {
let mut v_107: Tstd_Map_f76c967d;
let mut t_108: Tstrata_types_Result_68f31d50;
v_107 = __f0;
t_108 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(v_107)) };
r_111 = Tstd_Tuple2_b488f046 { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_68f31d50::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_68f31d50;
v_109 = __f0;
t_110 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(v_109)) };
r_111 = Tstd_Tuple2_b488f046 { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_68f31d50;
t_16 = k_strata_substrate_product_parse_list_5a015007_u_k4fe2dddf();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_17)) };
r_116 = Tstd_Tuple2_b488f046 { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6__nm_init() -> Tstrata_types_Result_68f31d50 {
let mut t_0: Tstd_Map_f76c967d;
t_0 = k_std_map_empty_e79d73a8();
return Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6() -> Tstrata_types_Result_68f31d50 { __nm_konst(12385561230983751661u64, "k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6", k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6__nm_init) }

pub fn k_strata_substrate_product_parse_list_5a015007_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_764e8f80_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_19845a09>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId>) -> Tstd_Tuple2_9415a829 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_9415a829;
t_0 = k_strata_substrate_product_parse_list_764e8f80_u_kffd1653a();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_764e8f80_u_kaaa95d04();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_764e8f80_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_5fa1f897;
t_12 = k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142();
r_117 = Tstd_Tuple2_9415a829 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_9415a829;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_5fa1f897;
t_14 = k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142();
r_116 = Tstd_Tuple2_9415a829 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_5fa1f897;
let mut t_32: Tstrata_types_Result_5fa1f897;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_9415a829;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_5fa1f897;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5fa1f897::C0(__f0) => {
let mut v_37: Tstd_Map_a25d6b91;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_5fa1f897;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_764e8f80_u_kfc88fb0a();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_764e8f80_u_kfc88fb0a();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_764e8f80_u_kfc88fb0a();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_19845a09;
let mut r_98: Tstrata_types_Result_5fa1f897;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_19845a09::C0(__f0) => {
let mut v_84: Tstrata_types_TriggerDef;
let mut x_85: Tstrata_types_TriggerId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_5fa1f897;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_652e82ba_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_764e8f80_u_kef322922();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_a25d6b91;
t_91 = k_std_map_insert_c0c5a642_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_19845a09::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_764e8f80_u_kaaa95d04();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_764e8f80_u_kaaa95d04();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_5fa1f897::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5fa1f897::C0(__f0) => {
let mut v_107: Tstd_Map_a25d6b91;
let mut t_108: Tstrata_types_Result_5fa1f897;
v_107 = __f0;
t_108 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(v_107)) };
r_111 = Tstd_Tuple2_9415a829 { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_5fa1f897::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_5fa1f897;
v_109 = __f0;
t_110 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(v_109)) };
r_111 = Tstd_Tuple2_9415a829 { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_5fa1f897;
t_16 = k_strata_substrate_product_parse_list_764e8f80_u_k2ecf4017();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_17)) };
r_116 = Tstd_Tuple2_9415a829 { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142__nm_init() -> Tstrata_types_Result_5fa1f897 {
let mut t_0: Tstd_Map_a25d6b91;
t_0 = k_std_map_empty_2954f082();
return Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142() -> Tstrata_types_Result_5fa1f897 { __nm_konst(3223328258885199570u64, "k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142", k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142__nm_init) }

pub fn k_strata_substrate_product_parse_list_764e8f80_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_78c795db_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_94a80fa1>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Arc<String>>) -> Tstd_Tuple2_6e974609 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_6e974609;
t_0 = k_strata_substrate_product_parse_list_78c795db_u_ke433fa4d();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_78c795db_u_ke32bad56();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_78c795db_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_527b125c;
t_12 = k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45();
r_117 = Tstd_Tuple2_6e974609 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_6e974609;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_527b125c;
t_14 = k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45();
r_116 = Tstd_Tuple2_6e974609 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_527b125c;
let mut t_32: Tstrata_types_Result_527b125c;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_6e974609;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_527b125c;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_527b125c::C0(__f0) => {
let mut v_37: Tstd_Map_19a9c94d;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_527b125c;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_78c795db_u_k21fb6c40();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_78c795db_u_k21fb6c40();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_78c795db_u_k21fb6c40();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_94a80fa1;
let mut r_98: Tstrata_types_Result_527b125c;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_94a80fa1::C0(__f0) => {
let mut v_84: Tstrata_types_TokenDecl;
let mut x_85: Arc<String>;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_527b125c;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_e04d1dcc_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_78c795db_u_kf0ae0f60();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_19a9c94d;
t_91 = k_std_map_insert_0cec6db1_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_94a80fa1::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_78c795db_u_ke32bad56();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_78c795db_u_ke32bad56();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_527b125c::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_527b125c::C0(__f0) => {
let mut v_107: Tstd_Map_19a9c94d;
let mut t_108: Tstrata_types_Result_527b125c;
v_107 = __f0;
t_108 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(v_107)) };
r_111 = Tstd_Tuple2_6e974609 { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_527b125c::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_527b125c;
v_109 = __f0;
t_110 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(v_109)) };
r_111 = Tstd_Tuple2_6e974609 { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_527b125c;
t_16 = k_strata_substrate_product_parse_list_78c795db_u_kae4f2020();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_17)) };
r_116 = Tstd_Tuple2_6e974609 { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45__nm_init() -> Tstrata_types_Result_527b125c {
let mut t_0: Tstd_Map_19a9c94d;
t_0 = k_std_map_empty_de481d65();
return Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45() -> Tstrata_types_Result_527b125c { __nm_konst(14298097061941817697u64, "k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45", k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45__nm_init) }

pub fn k_strata_substrate_product_parse_list_78c795db_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_8f85c32c_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4b667a77>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId>) -> Tstd_Tuple2_3e28698a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_3e28698a;
t_0 = k_strata_substrate_product_parse_list_8f85c32c_u_kfc4da978();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_8f85c32c_u_k5e79e2da();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_8f85c32c_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_a3fcc7b6;
t_12 = k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8();
r_117 = Tstd_Tuple2_3e28698a { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_3e28698a;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_a3fcc7b6;
t_14 = k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8();
r_116 = Tstd_Tuple2_3e28698a { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_a3fcc7b6;
let mut t_32: Tstrata_types_Result_a3fcc7b6;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_3e28698a;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_a3fcc7b6;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3fcc7b6::C0(__f0) => {
let mut v_37: Tstd_Map_b34b1416;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_a3fcc7b6;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_8f85c32c_u_k6cf7e870();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_8f85c32c_u_k6cf7e870();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_8f85c32c_u_k6cf7e870();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_4b667a77;
let mut r_98: Tstrata_types_Result_a3fcc7b6;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4b667a77::C0(__f0) => {
let mut v_84: Tstrata_types_HoldRule;
let mut x_85: Tstrata_types_HoldRuleId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_a3fcc7b6;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_549458a0_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_8f85c32c_u_kd4a60ec1();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_b34b1416;
t_91 = k_std_map_insert_8b46477e_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_4b667a77::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_8f85c32c_u_k5e79e2da();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_8f85c32c_u_k5e79e2da();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_a3fcc7b6::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3fcc7b6::C0(__f0) => {
let mut v_107: Tstd_Map_b34b1416;
let mut t_108: Tstrata_types_Result_a3fcc7b6;
v_107 = __f0;
t_108 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(v_107)) };
r_111 = Tstd_Tuple2_3e28698a { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_a3fcc7b6::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_a3fcc7b6;
v_109 = __f0;
t_110 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(v_109)) };
r_111 = Tstd_Tuple2_3e28698a { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_a3fcc7b6;
t_16 = k_strata_substrate_product_parse_list_8f85c32c_u_kbe58f728();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_17)) };
r_116 = Tstd_Tuple2_3e28698a { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8__nm_init() -> Tstrata_types_Result_a3fcc7b6 {
let mut t_0: Tstd_Map_b34b1416;
t_0 = k_std_map_empty_2c7b9743();
return Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8() -> Tstrata_types_Result_a3fcc7b6 { __nm_konst(9344468667757854129u64, "k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8", k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8__nm_init) }

pub fn k_strata_substrate_product_parse_list_8f85c32c_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_9134bfda_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId>) -> Tstd_Tuple2_53688c0a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_53688c0a;
t_0 = k_strata_substrate_product_parse_list_9134bfda_u_k7f9dfcb3();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_9134bfda_u_k1aa8c0d3();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_9134bfda_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_ba13e324;
t_12 = k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0();
r_117 = Tstd_Tuple2_53688c0a { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_53688c0a;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_ba13e324;
t_14 = k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0();
r_116 = Tstd_Tuple2_53688c0a { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_ba13e324;
let mut t_32: Tstrata_types_Result_ba13e324;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_53688c0a;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_ba13e324;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ba13e324::C0(__f0) => {
let mut v_37: Tstd_Map_89c59361;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_ba13e324;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_9134bfda_u_k9fa22d22();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_9134bfda_u_k9fa22d22();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_9134bfda_u_k9fa22d22();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_acf0c4f9;
let mut r_98: Tstrata_types_Result_ba13e324;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_acf0c4f9::C0(__f0) => {
let mut v_84: Tstrata_types_MailTemplateDecl;
let mut x_85: Tstrata_types_TemplateId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_ba13e324;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_5bd37e71_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_9134bfda_u_k4a3dd098();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_89c59361;
t_91 = k_std_map_insert_bce1e17f_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_acf0c4f9::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_9134bfda_u_k1aa8c0d3();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_9134bfda_u_k1aa8c0d3();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_ba13e324::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ba13e324::C0(__f0) => {
let mut v_107: Tstd_Map_89c59361;
let mut t_108: Tstrata_types_Result_ba13e324;
v_107 = __f0;
t_108 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(v_107)) };
r_111 = Tstd_Tuple2_53688c0a { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_ba13e324::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_ba13e324;
v_109 = __f0;
t_110 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(v_109)) };
r_111 = Tstd_Tuple2_53688c0a { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_ba13e324;
t_16 = k_strata_substrate_product_parse_list_9134bfda_u_k1f2e36a1();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_17)) };
r_116 = Tstd_Tuple2_53688c0a { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0__nm_init() -> Tstrata_types_Result_ba13e324 {
let mut t_0: Tstd_Map_89c59361;
t_0 = k_std_map_empty_35cc26e1();
return Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0() -> Tstrata_types_Result_ba13e324 { __nm_konst(2834270119685584768u64, "k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0", k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0__nm_init) }

pub fn k_strata_substrate_product_parse_list_9134bfda_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_b3966baf_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<String>>) -> Tstd_Tuple2_9942f373 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_9942f373;
t_0 = k_strata_substrate_product_parse_list_b3966baf_u_k4d176cdf();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_b3966baf_u_k5b5b5b3c();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_b3966baf_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_f84ddcb6;
t_12 = k_strata_substrate_product_parse_list_b3966baf_u_k08c03369();
r_117 = Tstd_Tuple2_9942f373 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_9942f373;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_f84ddcb6;
t_14 = k_strata_substrate_product_parse_list_b3966baf_u_k08c03369();
r_116 = Tstd_Tuple2_9942f373 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_f84ddcb6;
let mut t_32: Tstrata_types_Result_f84ddcb6;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_9942f373;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_b3966baf_u_k08c03369();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_f84ddcb6;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f84ddcb6::C0(__f0) => {
let mut v_37: Tstd_Map_25bae264;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_f84ddcb6;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_b3966baf_u_k123cb281();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_b3966baf_u_k123cb281();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_b3966baf_u_k123cb281();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_a53cdeae;
let mut r_98: Tstrata_types_Result_f84ddcb6;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a53cdeae::C0(__f0) => {
let mut v_84: Tstrata_types_LedgerLimit;
let mut x_85: Arc<String>;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_f84ddcb6;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_f16136f5_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_b3966baf_u_k9fb48809();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_25bae264;
t_91 = k_std_map_insert_557fbcc4_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_a53cdeae::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_b3966baf_u_k5b5b5b3c();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_b3966baf_u_k5b5b5b3c();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_f84ddcb6::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f84ddcb6::C0(__f0) => {
let mut v_107: Tstd_Map_25bae264;
let mut t_108: Tstrata_types_Result_f84ddcb6;
v_107 = __f0;
t_108 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(v_107)) };
r_111 = Tstd_Tuple2_9942f373 { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_f84ddcb6::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_f84ddcb6;
v_109 = __f0;
t_110 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(v_109)) };
r_111 = Tstd_Tuple2_9942f373 { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_f84ddcb6;
t_16 = k_strata_substrate_product_parse_list_b3966baf_u_kce7b2e64();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_17)) };
r_116 = Tstd_Tuple2_9942f373 { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_b3966baf_u_k08c03369__nm_init() -> Tstrata_types_Result_f84ddcb6 {
let mut t_0: Tstd_Map_25bae264;
t_0 = k_std_map_empty_99892e1c();
return Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_b3966baf_u_k08c03369() -> Tstrata_types_Result_f84ddcb6 { __nm_konst(5630877948467570053u64, "k_strata_substrate_product_parse_list_b3966baf_u_k08c03369", k_strata_substrate_product_parse_list_b3966baf_u_k08c03369__nm_init) }

pub fn k_strata_substrate_product_parse_list_b3966baf_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_c8ed93c0_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ce2e1641>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId>) -> Tstd_Tuple2_f711689c {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_f711689c;
t_0 = k_strata_substrate_product_parse_list_c8ed93c0_u_ka2ae5344();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_c8ed93c0_u_kecba1d64();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_c8ed93c0_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_d894e8d5;
t_12 = k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653();
r_117 = Tstd_Tuple2_f711689c { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_f711689c;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_d894e8d5;
t_14 = k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653();
r_116 = Tstd_Tuple2_f711689c { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_d894e8d5;
let mut t_32: Tstrata_types_Result_d894e8d5;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_f711689c;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_d894e8d5;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_d894e8d5::C0(__f0) => {
let mut v_37: Tstd_Map_2d8a65c3;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_d894e8d5;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_c8ed93c0_u_k2ad53d54();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_c8ed93c0_u_k2ad53d54();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_c8ed93c0_u_k2ad53d54();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_ce2e1641;
let mut r_98: Tstrata_types_Result_d894e8d5;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ce2e1641::C0(__f0) => {
let mut v_84: Tstrata_types_AutomationDef;
let mut x_85: Tstrata_types_WorkflowId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_d894e8d5;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_c4ce051a_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_c8ed93c0_u_k09489ac0();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_2d8a65c3;
t_91 = k_std_map_insert_7e1520b1_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_ce2e1641::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_c8ed93c0_u_kecba1d64();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_c8ed93c0_u_kecba1d64();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_d894e8d5::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d894e8d5::C0(__f0) => {
let mut v_107: Tstd_Map_2d8a65c3;
let mut t_108: Tstrata_types_Result_d894e8d5;
v_107 = __f0;
t_108 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(v_107)) };
r_111 = Tstd_Tuple2_f711689c { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_d894e8d5::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_d894e8d5;
v_109 = __f0;
t_110 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(v_109)) };
r_111 = Tstd_Tuple2_f711689c { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_d894e8d5;
t_16 = k_strata_substrate_product_parse_list_c8ed93c0_u_ke76b65ba();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_17)) };
r_116 = Tstd_Tuple2_f711689c { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653__nm_init() -> Tstrata_types_Result_d894e8d5 {
let mut t_0: Tstd_Map_2d8a65c3;
t_0 = k_std_map_empty_6e5998d2();
return Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653() -> Tstrata_types_Result_d894e8d5 { __nm_konst(9536626462279674832u64, "k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653", k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653__nm_init) }

pub fn k_strata_substrate_product_parse_list_c8ed93c0_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_f1f80a7e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId>) -> Tstd_Tuple2_6a359e6d {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_6a359e6d;
t_0 = k_strata_substrate_product_parse_list_f1f80a7e_u_kf687931f();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_f1f80a7e_u_k2dd01b84();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_f1f80a7e_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_381138ac;
t_12 = k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512();
r_117 = Tstd_Tuple2_6a359e6d { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_6a359e6d;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_381138ac;
t_14 = k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512();
r_116 = Tstd_Tuple2_6a359e6d { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_381138ac;
let mut t_32: Tstrata_types_Result_381138ac;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_6a359e6d;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_381138ac;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_381138ac::C0(__f0) => {
let mut v_37: Tstd_Map_4319e4a8;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_381138ac;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_f1f80a7e_u_kb2829cbc();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_f1f80a7e_u_kb2829cbc();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_f1f80a7e_u_kb2829cbc();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_ff1d8be6;
let mut r_98: Tstrata_types_Result_381138ac;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ff1d8be6::C0(__f0) => {
let mut v_84: Tstrata_types_TenantOperationDef;
let mut x_85: Tstrata_types_TenantOperationId;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_381138ac;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_62d58222_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_f1f80a7e_u_kaa329fe2();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_4319e4a8;
t_91 = k_std_map_insert_80c0a0e4_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_ff1d8be6::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_f1f80a7e_u_k2dd01b84();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_f1f80a7e_u_k2dd01b84();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_381138ac::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_381138ac::C0(__f0) => {
let mut v_107: Tstd_Map_4319e4a8;
let mut t_108: Tstrata_types_Result_381138ac;
v_107 = __f0;
t_108 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(v_107)) };
r_111 = Tstd_Tuple2_6a359e6d { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_381138ac::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_381138ac;
v_109 = __f0;
t_110 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(v_109)) };
r_111 = Tstd_Tuple2_6a359e6d { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_381138ac;
t_16 = k_strata_substrate_product_parse_list_f1f80a7e_u_kd797d68f();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_17)) };
r_116 = Tstd_Tuple2_6a359e6d { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512__nm_init() -> Tstrata_types_Result_381138ac {
let mut t_0: Tstd_Map_4319e4a8;
t_0 = k_std_map_empty_40674507();
return Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512() -> Tstrata_types_Result_381138ac { __nm_konst(14480684838656578110u64, "k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512", k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512__nm_init) }

pub fn k_strata_substrate_product_parse_list_f1f80a7e_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_list_f7a49db3_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bc05778e>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName>) -> Tstd_Tuple2_313657a9 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_117: Tstd_Tuple2_313657a9;
t_0 = k_strata_substrate_product_parse_list_f7a49db3_u_k6284c0a6();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_list_f7a49db3_u_ka1c04ca9();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_f7a49db3_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_5e593781;
t_12 = k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec();
r_117 = Tstd_Tuple2_313657a9 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_313657a9;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_5e593781;
t_14 = k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec();
r_116 = Tstd_Tuple2_313657a9 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: Big;
let mut t_29: Big;
let mut t_30: Arc<Vec<Big>>;
let mut t_31: Tstrata_types_Result_5e593781;
let mut t_32: Tstrata_types_Result_5e593781;
let mut t_34: u64;
let mut t_35: u64;
let mut r_111: Tstd_Tuple2_313657a9;
v_27 = __f0;
t_28 = Big::S(0i64);
t_29 = __nm_bofu((((v_27.len() as u64)) as u128));
t_30 = k_std_array_range_b5e8a0dd_u(t_28, t_29);
t_31 = k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec();
t_32 = t_31;
t_34 = 0u64;
t_35 = (t_30.len() as u64);
'l_L_36: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_33: Big;
let mut r_106: Tstrata_types_Result_5e593781;
if ((((t_34) >= (t_35)) as u8)) != 0 {
break 'l_L_36;
} else {
}
t_33 = t_30[__nm_ix(t_34)].clone();
{ let __nm_s = t_32.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5e593781::C0(__f0) => {
let mut v_37: Tstd_Map_d4f4b733;
let mut t_38: Big;
let mut x_39: Tstrata_types_Json;
let mut r_77: Arc<String>;
let mut x_78: Arc<String>;
let mut x_79: Tstrata_types_Json;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_81: Tstd_Tuple2_df67bd7f;
let mut r_104: Tstrata_types_Result_5e593781;
v_37 = __f0.clone();
t_38 = __nm_bofu((((v_27.len() as u64)) as u128));
if (((__nm_blt(t_33.clone(), Big::S(0i64))) | (__nm_ble(t_38, t_33.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_39 = v_27[__nm_ix(((__nm_btos(t_33.clone())) as u64))].clone();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Tstd_Option_3ee93bd4;
let mut r_76: Arc<String>;
v_54 = __f0.clone();
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_std_map_get_a108ffd7_u(t_55, v_54, a5.clone());
{ let __nm_s = t_56;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_57: Arc<String>;
let mut t_58: Arc<String>;
t_57 = k_strata_substrate_product_parse_list_f7a49db3_u_kf9f20de1();
t_58 = __nm_bdec(t_33);
r_76 = __nm_cat(t_57, &*{t_58});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut r_75: Arc<String>;
v_59 = __f0;
{ let __nm_s = v_59;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_68: Arc<String>;
v_68 = __f0;
r_75 = v_68;
}
_ => {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
t_60 = k_strata_substrate_product_parse_list_f7a49db3_u_kf9f20de1();
t_61 = __nm_bdec(t_33);
r_75 = __nm_cat(t_60, &*{t_61});
}
}
}
r_76 = r_75;
}
_ => {
__nm_trap();
}
}
}
r_77 = r_76;
}
_ => {
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
t_40 = k_strata_substrate_product_parse_list_f7a49db3_u_kf9f20de1();
t_41 = __nm_bdec(t_33);
r_77 = __nm_cat(t_40, &*{t_41});
}
}
}
x_78 = r_77;
x_79 = k_strata_substrate_product_snake_keys_3a8f97f5(x_39);
t_80 = (&*(a6.clone()))(x_79);
t_81 = (&*(t_80))(x_78.clone());
{ let __nm_s = t_81.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_83: Tstrata_types_Result_bc05778e;
let mut r_98: Tstrata_types_Result_5e593781;
t_83 = (&*(a2.clone()))(t_81.f_1);
{ let __nm_s = t_83;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bc05778e::C0(__f0) => {
let mut v_84: Tstrata_types_CapabilityDef;
let mut x_85: Tstrata_types_CapabilityName;
let mut t_86: u8;
let mut r_92: Tstrata_types_Result_5e593781;
v_84 = __f0;
x_85 = (&*(a7.clone()))(v_84.clone());
t_86 = k_std_map_has_0c120a9d_u(a0.clone(), v_37.clone(), x_85.clone());
if (t_86) != 0 {
let mut t_87: Arc<String>;
let mut t_88: Arc<String>;
let mut t_89: Arc<String>;
let mut t_90: Tstrata_substrate_product_BundleError;
t_87 = (&*(a1.clone()))(x_85);
t_88 = k_strata_substrate_product_parse_list_f7a49db3_u_kd22fbcda();
t_89 = __nm_cat(t_87, &*{t_88});
t_90 = (&*(x_7.clone()))(t_89);
r_92 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_90)) };
} else {
let mut t_91: Tstd_Map_d4f4b733;
t_91 = k_std_map_insert_5775c0c6_u(a0.clone(), v_37, x_85, v_84);
r_92 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(t_91)) };
}
r_98 = r_92;
}
__nm_Tstrata_types_Result_bc05778e::C1(__f0) => {
let mut v_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Tstrata_substrate_product_BundleError;
v_93 = __f0;
t_94 = k_strata_substrate_product_parse_list_f7a49db3_u_ka1c04ca9();
t_95 = __nm_cat(x_78, &*{t_94});
t_96 = __nm_cat(t_95, &*{v_93});
t_97 = (&*(x_7.clone()))(t_96);
r_98 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_97)) };
}
_ => {
__nm_trap();
}
}
}
r_104 = r_98;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_99: Arc<String>;
let mut t_100: Arc<String>;
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_99 = __f0;
t_100 = k_strata_substrate_product_parse_list_f7a49db3_u_ka1c04ca9();
t_101 = __nm_cat(x_78, &*{t_100});
t_102 = __nm_cat(t_101, &*{v_99});
t_103 = (&*(x_7.clone()))(t_102);
r_104 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
r_106 = r_104;
}
__nm_Tstrata_types_Result_5e593781::C1(__f0) => {
r_106 = t_32;
}
_ => {
__nm_trap();
}
}
}
t_32 = r_106;
t_34 = (t_34).wrapping_add(1u64);
}
{ let __nm_s = t_32;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5e593781::C0(__f0) => {
let mut v_107: Tstd_Map_d4f4b733;
let mut t_108: Tstrata_types_Result_5e593781;
v_107 = __f0;
t_108 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(v_107)) };
r_111 = Tstd_Tuple2_313657a9 { f_0: t_108, f_1: x_9 };
}
__nm_Tstrata_types_Result_5e593781::C1(__f0) => {
let mut v_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_5e593781;
v_109 = __f0;
t_110 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(v_109)) };
r_111 = Tstd_Tuple2_313657a9 { f_0: t_110, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_116 = r_111;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_5e593781;
t_16 = k_strata_substrate_product_parse_list_f7a49db3_u_kf0b98238();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_17)) };
r_116 = Tstd_Tuple2_313657a9 { f_0: t_18, f_1: x_9 };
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
return r_117;
}

fn k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec__nm_init() -> Tstrata_types_Result_5e593781 {
let mut t_0: Tstd_Map_d4f4b733;
t_0 = k_std_map_empty_c595c352();
return Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec() -> Tstrata_types_Result_5e593781 { __nm_konst(15422758749191668068u64, "k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec", k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec__nm_init) }

pub fn k_strata_substrate_product_parse_list_f7a49db3_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_00411a99_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>, mut a1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_33874c05 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_33874c05;
t_0 = k_strata_substrate_product_parse_map_00411a99_u_k1faafaf8();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_00411a99_u_k74fa01c2();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_00411a99_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_64a2a18d;
t_12 = k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2();
r_103 = Tstd_Tuple2_33874c05 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_33874c05;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_64a2a18d;
t_14 = k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2();
r_102 = Tstd_Tuple2_33874c05 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_33874c05;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_00411a99_u_k82904ad0();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_00411a99_u_k952bfd18();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_00411a99_u_k952bfd18();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_00411a99_u_k952bfd18();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_00411a99_u_k93925f3f();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_00411a99_u_k97cd7de8();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_00411a99_u_k74fa01c2();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_165047e6>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_af50785b;
let mut r_98: Tstd_Tuple2_33874c05;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_165047e6 { k_strata_substrate_product_parse_map_00411a99_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_165047e6>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_bf08baea_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af50785b::C0(__f0) => {
let mut v_93: Tstd_Map_d57eb5a3;
let mut t_94: Tstrata_types_Result_64a2a18d;
v_93 = __f0;
t_94 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C0(v_93)) };
r_98 = Tstd_Tuple2_33874c05 { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_af50785b::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_64a2a18d;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C1(t_96)) };
r_98 = Tstd_Tuple2_33874c05 { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_64a2a18d;
v_99 = __f0;
t_100 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C1(v_99)) };
r_101 = Tstd_Tuple2_33874c05 { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_64a2a18d;
t_16 = k_strata_substrate_product_parse_map_00411a99_u_k5240b9c9();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C1(t_17)) };
r_102 = Tstd_Tuple2_33874c05 { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c() -> Tstrata_types_Result_8e9abfbe { __nm_konst(9292657442015925771u64, "k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c", k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c__nm_init) }

fn k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2__nm_init() -> Tstrata_types_Result_64a2a18d {
let mut t_0: Tstd_Map_d57eb5a3;
t_0 = k_std_map_empty_4b941242();
return Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2() -> Tstrata_types_Result_64a2a18d { __nm_konst(1604151063296918352u64, "k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2", k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2__nm_init) }

pub fn k_strata_substrate_product_parse_map_00411a99_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_12b0c934_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>, mut a1: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_8b11824a {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_8b11824a;
t_0 = k_strata_substrate_product_parse_map_12b0c934_u_k98d6221a();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_12b0c934_u_kbef9c3fb();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_12b0c934_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_689205c2;
t_12 = k_strata_substrate_product_parse_map_12b0c934_u_k11789278();
r_103 = Tstd_Tuple2_8b11824a { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_8b11824a;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_689205c2;
t_14 = k_strata_substrate_product_parse_map_12b0c934_u_k11789278();
r_102 = Tstd_Tuple2_8b11824a { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_8b11824a;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_12b0c934_u_k1e9bd112();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_12b0c934_u_k1a100feb();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_12b0c934_u_k1a100feb();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_12b0c934_u_k1a100feb();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_12b0c934_u_k79622002();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_12b0c934_u_k34e10aac();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_12b0c934_u_kbef9c3fb();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_d86628b4>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_1ad2654c;
let mut r_98: Tstd_Tuple2_8b11824a;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_d86628b4 { k_strata_substrate_product_parse_map_12b0c934_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_d86628b4>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_795c71b3_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1ad2654c::C0(__f0) => {
let mut v_93: Tstd_Map_c971934e;
let mut t_94: Tstrata_types_Result_689205c2;
v_93 = __f0;
t_94 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C0(v_93)) };
r_98 = Tstd_Tuple2_8b11824a { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_1ad2654c::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_689205c2;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C1(t_96)) };
r_98 = Tstd_Tuple2_8b11824a { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_689205c2;
v_99 = __f0;
t_100 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C1(v_99)) };
r_101 = Tstd_Tuple2_8b11824a { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_689205c2;
t_16 = k_strata_substrate_product_parse_map_12b0c934_u_k334c72e3();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C1(t_17)) };
r_102 = Tstd_Tuple2_8b11824a { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_12b0c934_u_k11789278__nm_init() -> Tstrata_types_Result_689205c2 {
let mut t_0: Tstd_Map_c971934e;
t_0 = k_std_map_empty_ab6a9b92();
return Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_12b0c934_u_k11789278() -> Tstrata_types_Result_689205c2 { __nm_konst(1647190487913729646u64, "k_strata_substrate_product_parse_map_12b0c934_u_k11789278", k_strata_substrate_product_parse_map_12b0c934_u_k11789278__nm_init) }

fn k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad() -> Tstrata_types_Result_8e9abfbe { __nm_konst(9876393448331009869u64, "k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad", k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad__nm_init) }

pub fn k_strata_substrate_product_parse_map_12b0c934_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8e211b41>, mut a1: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_0b505f21 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_0b505f21;
t_0 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k274eb2bc();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k37de894a();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_1fe2ec6a_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_1af50578;
t_12 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3();
r_103 = Tstd_Tuple2_0b505f21 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_0b505f21;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_1af50578;
t_14 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3();
r_102 = Tstd_Tuple2_0b505f21 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_0b505f21;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_1fe2ec6a_u_kd2133d7f();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k942e2731();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k942e2731();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k942e2731();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k89fd4ebf();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k97523896();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k37de894a();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_8e211b41>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_edba7f23;
let mut r_98: Tstd_Tuple2_0b505f21;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_8e211b41 { k_strata_substrate_product_parse_map_1fe2ec6a_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_8e211b41>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_b6127643_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edba7f23::C0(__f0) => {
let mut v_93: Tstd_Map_2cf67cf9;
let mut t_94: Tstrata_types_Result_1af50578;
v_93 = __f0;
t_94 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C0(v_93)) };
r_98 = Tstd_Tuple2_0b505f21 { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_edba7f23::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_1af50578;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C1(t_96)) };
r_98 = Tstd_Tuple2_0b505f21 { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_1af50578;
v_99 = __f0;
t_100 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C1(v_99)) };
r_101 = Tstd_Tuple2_0b505f21 { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_1af50578;
t_16 = k_strata_substrate_product_parse_map_1fe2ec6a_u_kf1aa51bd();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C1(t_17)) };
r_102 = Tstd_Tuple2_0b505f21 { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe() -> Tstrata_types_Result_8e9abfbe { __nm_konst(13637060037117949222u64, "k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe", k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe__nm_init) }

fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3__nm_init() -> Tstrata_types_Result_1af50578 {
let mut t_0: Tstd_Map_2cf67cf9;
t_0 = k_std_map_empty_440c0bca();
return Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3() -> Tstrata_types_Result_1af50578 { __nm_konst(170188691318632362u64, "k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3", k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3__nm_init) }

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_23b0cd18_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_26b73618 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_26b73618;
t_0 = k_strata_substrate_product_parse_map_23b0cd18_u_ka41b0677();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_23b0cd18_u_k4ae7e789();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_23b0cd18_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_e95f812c;
t_12 = k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902();
r_103 = Tstd_Tuple2_26b73618 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_26b73618;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_e95f812c;
t_14 = k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902();
r_102 = Tstd_Tuple2_26b73618 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_26b73618;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_23b0cd18_u_k8490cda9();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_23b0cd18_u_k57327541();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_23b0cd18_u_k57327541();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_23b0cd18_u_k57327541();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_23b0cd18_u_k8d6ebf95();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_23b0cd18_u_k59d14875();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_23b0cd18_u_k4ae7e789();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_26e20af4;
let mut r_98: Tstd_Tuple2_26b73618;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_substrate_product_parse_map_23b0cd18_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_0b1ae323_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_26e20af4::C0(__f0) => {
let mut v_93: Tstd_Map_074347ad;
let mut t_94: Tstrata_types_Result_e95f812c;
v_93 = __f0;
t_94 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C0(v_93)) };
r_98 = Tstd_Tuple2_26b73618 { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_26e20af4::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_e95f812c;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C1(t_96)) };
r_98 = Tstd_Tuple2_26b73618 { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_e95f812c;
v_99 = __f0;
t_100 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C1(v_99)) };
r_101 = Tstd_Tuple2_26b73618 { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_e95f812c;
t_16 = k_strata_substrate_product_parse_map_23b0cd18_u_kb9fbb7f0();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C1(t_17)) };
r_102 = Tstd_Tuple2_26b73618 { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee() -> Tstrata_types_Result_8e9abfbe { __nm_konst(3189930066876593789u64, "k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee", k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee__nm_init) }

fn k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902__nm_init() -> Tstrata_types_Result_e95f812c {
let mut t_0: Tstd_Map_074347ad;
t_0 = k_std_map_empty_b421d5ee();
return Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902() -> Tstrata_types_Result_e95f812c { __nm_konst(13501437055466217587u64, "k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902", k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902__nm_init) }

pub fn k_strata_substrate_product_parse_map_23b0cd18_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_68ffad28_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5974e53d>, mut a1: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_befa5c50 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_befa5c50;
t_0 = k_strata_substrate_product_parse_map_68ffad28_u_k1c74084a();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_68ffad28_u_kfa07874a();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_68ffad28_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_70bc78bf;
t_12 = k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d();
r_103 = Tstd_Tuple2_befa5c50 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_befa5c50;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_70bc78bf;
t_14 = k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d();
r_102 = Tstd_Tuple2_befa5c50 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_befa5c50;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_68ffad28_u_k528eded5();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_68ffad28_u_k6b083b45();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_68ffad28_u_ka65b3ea5();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_68ffad28_u_ka65b3ea5();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_68ffad28_u_ka65b3ea5();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_68ffad28_u_k58b18303();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_68ffad28_u_k977a1d34();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_68ffad28_u_kfa07874a();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5974e53d>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_ad75409e;
let mut r_98: Tstd_Tuple2_befa5c50;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5974e53d { k_strata_substrate_product_parse_map_68ffad28_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5974e53d>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_2be91ea2_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ad75409e::C0(__f0) => {
let mut v_93: Tstd_Map_3b27ed69;
let mut t_94: Tstrata_types_Result_70bc78bf;
v_93 = __f0;
t_94 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C0(v_93)) };
r_98 = Tstd_Tuple2_befa5c50 { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_ad75409e::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_70bc78bf;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C1(t_96)) };
r_98 = Tstd_Tuple2_befa5c50 { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_70bc78bf;
v_99 = __f0;
t_100 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C1(v_99)) };
r_101 = Tstd_Tuple2_befa5c50 { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_70bc78bf;
t_16 = k_strata_substrate_product_parse_map_68ffad28_u_k2f475305();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C1(t_17)) };
r_102 = Tstd_Tuple2_befa5c50 { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d__nm_init() -> Tstrata_types_Result_70bc78bf {
let mut t_0: Tstd_Map_3b27ed69;
t_0 = k_std_map_empty_c5d141f4();
return Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d() -> Tstrata_types_Result_70bc78bf { __nm_konst(3623755719637679632u64, "k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d", k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d__nm_init) }

fn k_strata_substrate_product_parse_map_68ffad28_u_k528eded5__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_68ffad28_u_k528eded5() -> Tstrata_types_Result_8e9abfbe { __nm_konst(14929473811163439741u64, "k_strata_substrate_product_parse_map_68ffad28_u_k528eded5", k_strata_substrate_product_parse_map_68ffad28_u_k528eded5__nm_init) }

pub fn k_strata_substrate_product_parse_map_68ffad28_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_7a6d4389_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5d158359>, mut a1: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_6c0f117f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_6c0f117f;
t_0 = k_strata_substrate_product_parse_map_7a6d4389_u_k0e02b8a2();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_7a6d4389_u_k17370fbc();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_7a6d4389_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_8686fe9c;
t_12 = k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd();
r_103 = Tstd_Tuple2_6c0f117f { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_6c0f117f;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_8686fe9c;
t_14 = k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd();
r_102 = Tstd_Tuple2_6c0f117f { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_6c0f117f;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_7a6d4389_u_k833683ff();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_7a6d4389_u_k7c1e300f();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_7a6d4389_u_k7c1e300f();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_7a6d4389_u_k7c1e300f();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_7a6d4389_u_k77d6ae29();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_7a6d4389_u_k585c5572();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_7a6d4389_u_k17370fbc();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5d158359>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_db0b5a61;
let mut r_98: Tstd_Tuple2_6c0f117f;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5d158359 { k_strata_substrate_product_parse_map_7a6d4389_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5d158359>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_c23f7c16_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db0b5a61::C0(__f0) => {
let mut v_93: Tstd_Map_c09b7cca;
let mut t_94: Tstrata_types_Result_8686fe9c;
v_93 = __f0;
t_94 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C0(v_93)) };
r_98 = Tstd_Tuple2_6c0f117f { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_db0b5a61::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_8686fe9c;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C1(t_96)) };
r_98 = Tstd_Tuple2_6c0f117f { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_8686fe9c;
v_99 = __f0;
t_100 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C1(v_99)) };
r_101 = Tstd_Tuple2_6c0f117f { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_8686fe9c;
t_16 = k_strata_substrate_product_parse_map_7a6d4389_u_k343e7957();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C1(t_17)) };
r_102 = Tstd_Tuple2_6c0f117f { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3() -> Tstrata_types_Result_8e9abfbe { __nm_konst(15396628079883517569u64, "k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3", k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3__nm_init) }

fn k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd__nm_init() -> Tstrata_types_Result_8686fe9c {
let mut t_0: Tstd_Map_c09b7cca;
t_0 = k_std_map_empty_a1d39b7e();
return Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd() -> Tstrata_types_Result_8686fe9c { __nm_konst(2360418667040404021u64, "k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd", k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd__nm_init) }

pub fn k_strata_substrate_product_parse_map_7a6d4389_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b458f903>, mut a1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_9db3c99f {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_9db3c99f;
t_0 = k_strata_substrate_product_parse_map_ae7dd33d_u_kf7621b70();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_ae7dd33d_u_k2e126666();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_ae7dd33d_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_6816c1b3;
t_12 = k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264();
r_103 = Tstd_Tuple2_9db3c99f { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_9db3c99f;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_6816c1b3;
t_14 = k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264();
r_102 = Tstd_Tuple2_9db3c99f { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_9db3c99f;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_ae7dd33d_u_kc776cbf6();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_ae7dd33d_u_kc815ea79();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_ae7dd33d_u_kc815ea79();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_ae7dd33d_u_kc815ea79();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_ae7dd33d_u_k0dfae3f8();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_ae7dd33d_u_ke2e8f60d();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_ae7dd33d_u_k2e126666();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_b458f903>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_5978ea5a;
let mut r_98: Tstd_Tuple2_9db3c99f;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_b458f903 { k_strata_substrate_product_parse_map_ae7dd33d_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_b458f903>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_6630efe6_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5978ea5a::C0(__f0) => {
let mut v_93: Tstd_Map_8000f1a8;
let mut t_94: Tstrata_types_Result_6816c1b3;
v_93 = __f0;
t_94 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C0(v_93)) };
r_98 = Tstd_Tuple2_9db3c99f { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_5978ea5a::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_6816c1b3;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C1(t_96)) };
r_98 = Tstd_Tuple2_9db3c99f { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_6816c1b3;
v_99 = __f0;
t_100 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C1(v_99)) };
r_101 = Tstd_Tuple2_9db3c99f { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_6816c1b3;
t_16 = k_strata_substrate_product_parse_map_ae7dd33d_u_k49155151();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C1(t_17)) };
r_102 = Tstd_Tuple2_9db3c99f { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264__nm_init() -> Tstrata_types_Result_6816c1b3 {
let mut t_0: Tstd_Map_8000f1a8;
t_0 = k_std_map_empty_e2f99e6f();
return Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264() -> Tstrata_types_Result_6816c1b3 { __nm_konst(6593743658889728665u64, "k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264", k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264__nm_init) }

fn k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae() -> Tstrata_types_Result_8e9abfbe { __nm_konst(12515039539653594870u64, "k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae", k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae__nm_init) }

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1a60211b>, mut a1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_f348a204 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut x_3: Arc<String>;
let mut x_7: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_9: Tstd_Map_3e2222ea;
let mut t_10: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_11: Tstd_Option_3ee93bd4;
let mut r_103: Tstd_Tuple2_f348a204;
t_0 = k_strata_substrate_product_parse_map_b93eaa0e_u_k8235de2d();
t_1 = __nm_cat(t_0, &*{a4.clone()});
t_2 = k_strata_substrate_product_parse_map_b93eaa0e_u_k5738ce72();
x_3 = __nm_cat(t_1, &*{t_2});
x_7 = { let __c0 = x_3; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_b93eaa0e_u_l_4(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_9 = k_std_map_remove_4051ab66_u(t_8, a3.clone(), a4.clone());
t_10 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_11 = k_std_map_get_a108ffd7_u(t_10, a3, a4);
{ let __nm_s = t_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_12: Tstrata_types_Result_fa2f71ab;
t_12 = k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f();
r_103 = Tstd_Tuple2_f348a204 { f_0: t_12, f_1: x_9 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_13: Tstrata_types_Json;
let mut r_102: Tstd_Tuple2_f348a204;
v_13 = __f0;
{ let __nm_s = v_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_14: Tstrata_types_Result_fa2f71ab;
t_14 = k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f();
r_102 = Tstd_Tuple2_f348a204 { f_0: t_14, f_1: x_9 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_31: Tstd_Map_3e2222ea;
let mut t_32: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_33: Tstrata_types_Result_8e9abfbe;
let mut t_34: Tstrata_types_Result_8e9abfbe;
let mut t_36: u64;
let mut t_37: u64;
let mut r_101: Tstd_Tuple2_f348a204;
v_31 = __f0;
t_32 = k_std_map_entries_cdcfb600(v_31);
t_33 = k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7();
t_34 = t_33;
t_36 = 0u64;
t_37 = (t_32.len() as u64);
'l_L_38: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_35: Tstd_Tuple2_10f8778a;
let mut r_85: Tstrata_types_Result_8e9abfbe;
if ((((t_36) >= (t_37)) as u8)) != 0 {
break 'l_L_38;
} else {
}
t_35 = t_32[__nm_ix(t_36)].clone();
{ let __nm_s = t_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut x_40: Tstrata_types_Json;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_42: Tstd_Tuple2_df67bd7f;
let mut r_83: Tstrata_types_Result_8e9abfbe;
v_39 = __f0.clone();
x_40 = k_strata_substrate_product_snake_keys_3a8f97f5(t_35.f_1);
t_41 = (&*(a5.clone()))(x_40);
t_42 = (&*(t_41))(t_35.f_0.clone());
{ let __nm_s = t_42.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_60: Tstd_Option_ac72a09a;
let mut r_77: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_42.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_48: Tstd_Map_3e2222ea;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Option_3ee93bd4;
let mut r_59: Tstd_Option_ac72a09a;
v_48 = __f0.clone();
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_50 = k_strata_substrate_product_parse_map_b93eaa0e_u_k3d463f42();
t_51 = k_std_map_get_a108ffd7_u(t_49, v_48, t_50);
{ let __nm_s = t_51;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_59 = k_strata_substrate_product_parse_map_b93eaa0e_u_kd7f0e8ea();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_52: Tstrata_types_Json;
let mut r_58: Tstd_Option_ac72a09a;
v_52 = __f0;
{ let __nm_s = v_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_55: Arc<String>;
v_55 = __f0;
r_58 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_55)) };
}
_ => {
r_58 = k_strata_substrate_product_parse_map_b93eaa0e_u_kd7f0e8ea();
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
r_60 = r_59;
}
_ => {
r_60 = k_strata_substrate_product_parse_map_b93eaa0e_u_kd7f0e8ea();
}
}
}
{ let __nm_s = r_60;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_39, t_35.f_0, t_42.f_1);
r_77 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_62)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_63: Arc<String>;
let mut t_64: u8;
let mut r_76: Tstrata_types_Result_8e9abfbe;
v_63 = __f0;
t_64 = __nm_seq(&*{v_63.clone()}, &*{t_35.f_0.clone()});
if (t_64) != 0 {
let mut t_65: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_66: Tstd_Map_3e2222ea;
t_65 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_66 = k_std_map_insert_a965dc39_u(t_65, v_39, t_35.f_0, t_42.f_1);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_66)) };
} else {
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
t_67 = k_strata_substrate_product_parse_map_b93eaa0e_u_ka4c04c71();
t_68 = __nm_cat(t_35.f_0.clone(), &*{t_67});
t_69 = k_strata_kernel_debug_str_366768f8(t_35.f_0);
t_70 = __nm_cat(t_68, &*{t_69});
t_71 = k_strata_substrate_product_parse_map_b93eaa0e_u_k1d5af163();
t_72 = __nm_cat(t_70, &*{t_71});
t_73 = k_strata_kernel_debug_str_366768f8(v_63);
t_74 = __nm_cat(t_72, &*{t_73});
t_75 = (&*(x_7.clone()))(t_74);
r_76 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_75)) };
}
r_77 = r_76;
}
_ => {
__nm_trap();
}
}
}
r_83 = r_77;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_78: Arc<String>;
let mut t_79: Arc<String>;
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
v_78 = __f0;
t_79 = k_strata_substrate_product_parse_map_b93eaa0e_u_k5738ce72();
t_80 = __nm_cat(t_35.f_0, &*{t_79});
t_81 = __nm_cat(t_80, &*{v_78});
t_82 = (&*(x_7.clone()))(t_81);
r_83 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_82)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_83;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_85 = t_34;
}
_ => {
__nm_trap();
}
}
}
t_34 = r_85;
t_36 = (t_36).wrapping_add(1u64);
}
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_86: Tstd_Map_3e2222ea;
let mut t_90: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_1a60211b>;
let mut t_91: Tstrata_types_Json;
let mut t_92: Tstrata_types_Result_ea2749df;
let mut r_98: Tstd_Tuple2_f348a204;
v_86 = __f0;
t_90 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_1a60211b { k_strata_substrate_product_parse_map_b93eaa0e_u_l_87(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_1a60211b>) };
t_91 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_86)) };
t_92 = k_strata_kernel_json_de_map_5bbe4a74_u(a1, t_90, a2, t_91);
{ let __nm_s = t_92;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2749df::C0(__f0) => {
let mut v_93: Tstd_Map_83000ed9;
let mut t_94: Tstrata_types_Result_fa2f71ab;
v_93 = __f0;
t_94 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C0(v_93)) };
r_98 = Tstd_Tuple2_f348a204 { f_0: t_94, f_1: x_9 };
}
__nm_Tstrata_types_Result_ea2749df::C1(__f0) => {
let mut v_95: Arc<String>;
let mut t_96: Tstrata_substrate_product_BundleError;
let mut t_97: Tstrata_types_Result_fa2f71ab;
v_95 = __f0;
t_96 = (&*(x_7))(v_95);
t_97 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C1(t_96)) };
r_98 = Tstd_Tuple2_f348a204 { f_0: t_97, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_101 = r_98;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_99: Tstrata_substrate_product_BundleError;
let mut t_100: Tstrata_types_Result_fa2f71ab;
v_99 = __f0;
t_100 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C1(v_99)) };
r_101 = Tstd_Tuple2_f348a204 { f_0: t_100, f_1: x_9 };
}
_ => {
__nm_trap();
}
}
}
r_102 = r_101;
}
_ => {
let mut t_16: Arc<String>;
let mut t_17: Tstrata_substrate_product_BundleError;
let mut t_18: Tstrata_types_Result_fa2f71ab;
t_16 = k_strata_substrate_product_parse_map_b93eaa0e_u_k6d8b8a0a();
t_17 = (&*(x_7))(t_16);
t_18 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C1(t_17)) };
r_102 = Tstd_Tuple2_f348a204 { f_0: t_18, f_1: x_9 };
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
return r_103;
}

fn k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7() -> Tstrata_types_Result_8e9abfbe { __nm_konst(12379567572382418472u64, "k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7", k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7__nm_init) }

fn k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f__nm_init() -> Tstrata_types_Result_fa2f71ab {
let mut t_0: Tstd_Map_83000ed9;
t_0 = k_std_map_empty_635fc13a();
return Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f() -> Tstrata_types_Result_fa2f71ab { __nm_konst(672698492095594944u64, "k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f", k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f__nm_init) }

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u_l_4(mut cp_5: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_6: Arc<String>;
t_6 = __nm_cat(cp_5, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_6);
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_93285e6e {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<String>;
let mut t_2: Tstd_Option_3ee93bd4;
let mut r_51: Tstd_Tuple2_93285e6e;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94();
t_2 = k_std_map_get_a108ffd7_u(t_0, a0.clone(), t_1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_3: Tstrata_types_Result_d629980e;
let mut t_4: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_5: Arc<String>;
let mut t_6: Tstd_Map_3e2222ea;
t_3 = k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b();
t_4 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_5 = k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94();
t_6 = k_std_map_remove_4051ab66_u(t_4, a0, t_5);
r_51 = Tstd_Tuple2_93285e6e { f_0: t_3, f_1: t_6 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_7: Tstrata_types_Json;
let mut r_50: Tstd_Tuple2_93285e6e;
v_7 = __f0;
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_8: Tstrata_types_Result_d629980e;
let mut t_9: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_10: Arc<String>;
let mut t_11: Tstd_Map_3e2222ea;
t_8 = k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b();
t_9 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_10 = k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94();
t_11 = k_std_map_remove_4051ab66_u(t_9, a0, t_10);
r_50 = Tstd_Tuple2_93285e6e { f_0: t_8, f_1: t_11 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_40: Tstd_Map_3e2222ea;
let mut t_41: Big;
let mut t_42: Tstd_Tuple2_57f12d19;
let mut t_43: Tstd_Tuple2_57f12d19;
let mut r_46: Tstrata_types_Result_d629980e;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_48: Arc<String>;
let mut t_49: Tstd_Map_3e2222ea;
v_40 = __f0;
t_41 = Big::S(0i64);
t_42 = k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3();
t_43 = k_strata_substrate_product_parse_role_perm_e0122ea4_u(v_40, t_41, t_42);
{ let __nm_s = t_43.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_46 = Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C0(t_43.f_1)) };
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
let mut v_45: Tstrata_substrate_product_BundleError;
v_45 = __f0;
r_46 = Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C1(v_45)) };
}
_ => {
__nm_trap();
}
}
}
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_48 = k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94();
t_49 = k_std_map_remove_4051ab66_u(t_47, a0, t_48);
r_50 = Tstd_Tuple2_93285e6e { f_0: r_46, f_1: t_49 };
}
_ => {
let mut t_13: Arc<String>;
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_d629980e;
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Map_3e2222ea;
t_13 = k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da();
t_14 = k_strata_substrate_product_BundleError_inv_c219b889(t_13);
t_15 = Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C1(t_14)) };
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_17 = k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94();
t_18 = k_std_map_remove_4051ab66_u(t_16, a0, t_17);
r_50 = Tstd_Tuple2_93285e6e { f_0: t_15, f_1: t_18 };
}
}
}
r_51 = r_50;
}
_ => {
__nm_trap();
}
}
}
return r_51;
}

fn k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("tenant bundle: role-permissions: ")), &*{Arc::new(String::from("must be a map from a role id to its permissions"))});
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da() -> Arc<String> { __nm_konst(1401433691515283620u64, "k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da", k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da__nm_init) }

fn k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94__nm_init() -> Arc<String> {
return Arc::new(String::from("role-permissions"));
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94() -> Arc<String> { __nm_konst(16573315013824704415u64, "k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94", k_strata_substrate_product_parse_role_perm_4996b9de_kc56afa94__nm_init) }

fn k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3__nm_init() -> Tstd_Tuple2_57f12d19 {
let mut t_0: Tstrata_types_Result_c86416eb;
let mut t_1: Tstd_Map_31574068;
t_0 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
t_1 = k_std_map_empty_91e5b045();
return Tstd_Tuple2_57f12d19 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3() -> Tstd_Tuple2_57f12d19 { __nm_konst(16666532751523995648u64, "k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3", k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3__nm_init) }

fn k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b__nm_init() -> Tstrata_types_Result_d629980e {
let mut t_0: Tstd_Map_31574068;
t_0 = k_std_map_empty_91e5b045();
return Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b() -> Tstrata_types_Result_d629980e { __nm_konst(8307548675639011910u64, "k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b", k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b__nm_init) }

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u(mut a0: Tstd_Map_3e2222ea, mut a1: Big, mut a2: Tstd_Tuple2_57f12d19) -> Tstd_Tuple2_57f12d19 {
'l_tail: loop {
__nm_tick("strata.substrate.product.parse_role_permissions/loop0");
let mut t_0: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_1: Big;
let mut t_2: u8;
let mut r_88: Tstd_Tuple2_57f12d19;
t_0 = k_std_map_entries_cdcfb600(a0.clone());
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = __nm_blt(a1.clone(), t_1);
if (t_2) != 0 {
let mut x_3: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_4: Big;
let mut x_5: Tstd_Tuple2_10f8778a;
let mut r_80: Tstd_Tuple2_57f12d19;
let mut x_81: Tstd_Tuple2_57f12d19;
let mut r_84: u8;
let mut r_87: Tstd_Tuple2_57f12d19;
x_3 = k_std_map_entries_cdcfb600(a0.clone());
t_4 = __nm_bofu((((x_3.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_4, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_role_permissions/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_5 = {x_3}[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
{ let __nm_s = x_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_33: Arc<Vec<Tstrata_types_Json>>;
let mut t_34: Tstrata_types_Result_6609bc17;
let mut r_72: Tstd_Tuple2_57f12d19;
v_33 = __f0;
t_34 = k_strata_kernel_model_RoleId_new_e9c8ab63(x_5.f_0.clone());
{ let __nm_s = t_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
let mut v_35: Tstrata_types_RoleId;
let mut t_36: Tstrata_types_Result_426dc635;
let mut t_37: Tstrata_types_Result_426dc635;
let mut t_39: u64;
let mut t_40: u64;
let mut r_62: Tstd_Tuple2_57f12d19;
v_35 = __f0;
t_36 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a();
t_37 = t_36;
t_39 = 0u64;
t_40 = (v_33.len() as u64);
'l_L_41: loop {
__nm_tick("strata.substrate.product.parse_role_permissions/loop0");
let mut t_38: Tstrata_types_Json;
let mut r_55: Tstrata_types_Result_426dc635;
if ((((t_39) >= (t_40)) as u8)) != 0 {
break 'l_L_41;
} else {
}
t_38 = v_33[__nm_ix(t_39)].clone();
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_426dc635::C0(__f0) => {
let mut v_42: Arc<Vec<Tstrata_types_Permission>>;
let mut t_43: Tstrata_types_Result_bc233240;
let mut r_53: Tstrata_types_Result_426dc635;
v_42 = __f0;
t_43 = k_strata_substrate_product_permission_from_b7fa73d3(t_38);
{ let __nm_s = t_43;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bc233240::C0(__f0) => {
let mut v_44: Tstrata_types_Permission;
let mut t_45: Arc<Vec<Tstrata_types_Permission>>;
v_44 = __f0;
t_45 = { let mut __t = v_42; let __v = v_44; __nm_push("strata.substrate.product.parse_role_permissions/loop0", &mut __t, __v); __t };
r_53 = Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C0(t_45)) };
}
__nm_Tstrata_types_Result_bc233240::C1(__f0) => {
let mut v_46: Arc<String>;
let mut t_47: Arc<String>;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Tstrata_substrate_product_BundleError;
v_46 = __f0;
t_47 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a();
t_48 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_kd27c2a27();
t_49 = __nm_cat(x_5.f_0.clone(), &*{t_48});
t_50 = __nm_cat(t_49, &*{v_46});
t_51 = __nm_cat(t_47, &*{t_50});
t_52 = k_strata_substrate_product_BundleError_inv_c219b889(t_51);
r_53 = Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C1(t_52)) };
}
_ => {
__nm_trap();
}
}
}
r_55 = r_53;
}
__nm_Tstrata_types_Result_426dc635::C1(__f0) => {
let mut v_54: Tstrata_substrate_product_BundleError;
v_54 = __f0;
r_55 = Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C1(v_54)) };
}
_ => {
__nm_trap();
}
}
}
t_37 = r_55;
t_39 = (t_39).wrapping_add(1u64);
}
{ let __nm_s = t_37;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_426dc635::C0(__f0) => {
let mut v_56: Arc<Vec<Tstrata_types_Permission>>;
let mut t_57: Tstrata_types_Result_c86416eb;
let mut t_58: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_31574068;
v_56 = __f0;
t_57 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae();
t_58 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_3e5051a7_u(t_58, a2.f_1, v_35, v_56);
r_62 = Tstd_Tuple2_57f12d19 { f_0: t_57, f_1: t_59 };
}
__nm_Tstrata_types_Result_426dc635::C1(__f0) => {
let mut v_60: Tstrata_substrate_product_BundleError;
let mut t_61: Tstrata_types_Result_c86416eb;
v_60 = __f0;
t_61 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(v_60)) };
r_62 = Tstd_Tuple2_57f12d19 { f_0: t_61, f_1: a2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_62;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut v_63: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Arc<String>;
let mut t_67: Arc<String>;
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Tstrata_substrate_product_BundleError;
let mut t_71: Tstrata_types_Result_c86416eb;
v_63 = __f0;
t_64 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a();
t_65 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_kd27c2a27();
t_66 = __nm_cat(x_5.f_0, &*{t_65});
t_67 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_63);
t_68 = __nm_cat(t_66, &*{t_67});
t_69 = __nm_cat(t_64, &*{t_68});
t_70 = k_strata_substrate_product_BundleError_inv_c219b889(t_69);
t_71 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_70)) };
r_72 = Tstd_Tuple2_57f12d19 { f_0: t_71, f_1: a2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_80 = r_72;
}
_ => {
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Tstrata_substrate_product_BundleError;
let mut t_11: Tstrata_types_Result_c86416eb;
t_6 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a();
t_7 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_k4234db7f();
t_8 = __nm_cat(x_5.f_0, &*{t_7});
t_9 = __nm_cat(t_6, &*{t_8});
t_10 = k_strata_substrate_product_BundleError_inv_c219b889(t_9);
t_11 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_10)) };
r_80 = Tstd_Tuple2_57f12d19 { f_0: t_11, f_1: a2.f_1 };
}
}
}
x_81 = r_80;
{ let __nm_s = x_81.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_84 = 1u8;
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
r_84 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_84) != 0 {
let mut t_85: Big;
let mut t_86: Big;
let mut tcp_a0: Tstd_Map_3e2222ea;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_57f12d19;
t_85 = Big::S(1i64);
t_86 = __nm_badd(a1, t_85);
tcp_a0 = a0;
tcp_a1 = t_86;
tcp_a2 = x_81;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_87 = x_81;
}
r_88 = r_87;
} else {
r_88 = a2;
}
return r_88;
}
}

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant bundle: role-permissions: "));
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a() -> Arc<String> { __nm_konst(7278217397147041513u64, "k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a", k_strata_substrate_product_parse_role_perm_e0122ea4_u_k0b3f562a__nm_init) }

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k4234db7f__nm_init() -> Arc<String> {
return Arc::new(String::from(": must be a list of permissions"));
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k4234db7f() -> Arc<String> { __nm_konst(3360549224286766000u64, "k_strata_substrate_product_parse_role_perm_e0122ea4_u_k4234db7f", k_strata_substrate_product_parse_role_perm_e0122ea4_u_k4234db7f__nm_init) }

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae__nm_init() -> Tstrata_types_Result_c86416eb {
return Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae() -> Tstrata_types_Result_c86416eb { __nm_konst(17478142399459676770u64, "k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae", k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae__nm_init) }

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a__nm_init() -> Tstrata_types_Result_426dc635 {
let mut t_0: Arc<Vec<Tstrata_types_Permission>>;
t_0 = Arc::new(Vec::<Tstrata_types_Permission>::new());
return Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a() -> Tstrata_types_Result_426dc635 { __nm_konst(73073490443457429u64, "k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a", k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a__nm_init) }

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_kd27c2a27__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_kd27c2a27() -> Arc<String> { __nm_konst(15894377738776390054u64, "k_strata_substrate_product_parse_role_perm_e0122ea4_u_kd27c2a27", k_strata_substrate_product_parse_role_perm_e0122ea4_u_kd27c2a27__nm_init) }

pub fn k_strata_substrate_product_permission_from_b7fa73d3(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_bc233240 {
let mut t_0: Tstrata_types_Result_318929c7;
let mut r_8: Tstrata_types_Result_bc233240;
t_0 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8(a0.clone());
{ let __nm_s = t_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_318929c7::C0(__f0) => {
let mut v_1: Tstrata_substrate_bundle_PermissionSpec;
let mut t_2: Tstrata_types_Permission;
v_1 = __f0;
t_2 = k_strata_substrate_bundle_PermissionSpec_p_f5501be8(v_1);
r_8 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C0(t_2)) };
}
__nm_Tstrata_types_Result_318929c7::C1(__f0) => {
let mut t_4: Tstrata_types_Result_bc233240;
let mut r_7: Tstrata_types_Result_bc233240;
t_4 = k_strata_kernel_json_de_types_Permission_1770cb94(a0);
{ let __nm_s = t_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bc233240::C0(__f0) => {
let mut v_5: Tstrata_types_Permission;
v_5 = __f0;
r_7 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C0(v_5)) };
}
__nm_Tstrata_types_Result_bc233240::C1(__f0) => {
let mut v_6: Arc<String>;
v_6 = __f0;
r_7 = Tstrata_types_Result_bc233240 { v: Arc::new(__nm_Tstrata_types_Result_bc233240::C1(v_6)) };
}
_ => {
__nm_trap();
}
}
}
r_8 = r_7;
}
_ => {
__nm_trap();
}
}
}
return r_8;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_0c066ac6 {
let mut t_0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<String>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bc05778e>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName>;
let mut t_13: Tstd_Tuple2_313657a9;
let mut r_78: Tstd_Tuple2_0c066ac6;
t_0 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<String>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bc05778e { k_strata_kernel_json_de_types_CapabilityDe_368033a8(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bc05778e>) };
t_4 = k_strata_substrate_product_read_declaratio_8a186d91_k8095bfd8();
t_5 = k_strata_substrate_product_read_declaratio_8a186d91_k5f35f40a();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_CapabilityDef| -> Tstrata_types_CapabilityName { k_strata_substrate_product_read_declaratio_8a186d91_l_11(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName>) };
t_13 = k_strata_substrate_product_parse_list_f7a49db3_u(t_0, t_2, t_3, a0, t_4, t_5, t_10, t_12);
{ let __nm_s = t_13.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5e593781::C0(__f0) => {
let mut v_14: Tstd_Map_d4f4b733;
let mut t_15: Tstd_Tuple2_f89c4f6b;
let mut r_75: Tstd_Tuple2_0c066ac6;
v_14 = __f0;
t_15 = k_strata_substrate_product_read_settings_09aeb754(t_13.f_1);
{ let __nm_s = t_15.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1827b603::C0(__f0) => {
let mut v_16: Tstd_Map_ca3cda9c;
let mut t_17: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf>;
let mut t_21: Arc<String>;
let mut t_22: Arc<String>;
let mut t_27: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_29: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit>;
let mut t_30: Tstd_Tuple2_4b8b992a;
let mut r_72: Tstd_Tuple2_0c066ac6;
v_16 = __f0;
t_17 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_18(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0c3b7cdf { k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf>) };
t_21 = k_strata_substrate_product_read_declaratio_8a186d91_ka5d9bef6();
t_22 = k_strata_substrate_product_read_declaratio_8a186d91_kda7fdd18();
t_27 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_23(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_29 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnitDecl| -> Tstrata_types_LedgerUnit { k_strata_substrate_product_read_declaratio_8a186d91_l_28(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit>) };
t_30 = k_strata_substrate_product_parse_list_27ef959f_u(t_17, t_19, t_20, t_15.f_1, t_21, t_22, t_27, t_29);
{ let __nm_s = t_30.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c923305f::C0(__f0) => {
let mut v_31: Tstd_Map_918c0c4a;
let mut t_32: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
let mut t_34: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>;
let mut t_35: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_549cf52b>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_42: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_44: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName>;
let mut t_45: Tstd_Tuple2_08d16738;
let mut r_69: Tstd_Tuple2_0c066ac6;
v_31 = __f0;
t_32 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_34 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_33(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>) };
t_35 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_549cf52b { k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_549cf52b>) };
t_36 = k_strata_substrate_product_read_declaratio_8a186d91_ke342b9a6();
t_37 = k_strata_substrate_product_read_declaratio_8a186d91_k9bcc52f5();
t_42 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_38(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_44 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolDecl| -> Tstrata_types_LedgerPoolName { k_strata_substrate_product_read_declaratio_8a186d91_l_43(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName>) };
t_45 = k_strata_substrate_product_parse_list_4f74e55d_u(t_32, t_34, t_35, t_30.f_1, t_36, t_37, t_42, t_44);
{ let __nm_s = t_45.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e7d1b428::C0(__f0) => {
let mut v_46: Tstd_Map_19741f96;
let mut t_47: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_50: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_57: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_59: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<String>>;
let mut t_60: Tstd_Tuple2_9942f373;
let mut r_66: Tstd_Tuple2_0c066ac6;
v_46 = __f0;
t_47 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_48(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_50 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_a53cdeae { k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae>) };
t_51 = k_strata_substrate_product_read_declaratio_8a186d91_k5c449d51();
t_52 = k_strata_substrate_product_read_declaratio_8a186d91_kda7fdd18();
t_57 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_53(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_59 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_58(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<String>>) };
t_60 = k_strata_substrate_product_parse_list_b3966baf_u(t_47, t_49, t_50, t_45.f_1, t_51, t_52, t_57, t_59);
{ let __nm_s = t_60.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f84ddcb6::C0(__f0) => {
let mut v_61: Tstd_Map_25bae264;
let mut t_62: Tstd_Tuple5_1bae76c9;
let mut t_63: Tstrata_types_Result_a5070a23;
v_61 = __f0;
t_62 = Tstd_Tuple5_1bae76c9 { f_0: v_14, f_1: v_16, f_2: v_31, f_3: v_46, f_4: v_61 };
t_63 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C0(t_62)) };
r_66 = Tstd_Tuple2_0c066ac6 { f_0: t_63, f_1: t_60.f_1 };
}
__nm_Tstrata_types_Result_f84ddcb6::C1(__f0) => {
let mut v_64: Tstrata_substrate_product_BundleError;
let mut t_65: Tstrata_types_Result_a5070a23;
v_64 = __f0;
t_65 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_64)) };
r_66 = Tstd_Tuple2_0c066ac6 { f_0: t_65, f_1: t_60.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_69 = r_66;
}
__nm_Tstrata_types_Result_e7d1b428::C1(__f0) => {
let mut v_67: Tstrata_substrate_product_BundleError;
let mut t_68: Tstrata_types_Result_a5070a23;
v_67 = __f0;
t_68 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_67)) };
r_69 = Tstd_Tuple2_0c066ac6 { f_0: t_68, f_1: t_45.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_72 = r_69;
}
__nm_Tstrata_types_Result_c923305f::C1(__f0) => {
let mut v_70: Tstrata_substrate_product_BundleError;
let mut t_71: Tstrata_types_Result_a5070a23;
v_70 = __f0;
t_71 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_70)) };
r_72 = Tstd_Tuple2_0c066ac6 { f_0: t_71, f_1: t_30.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_72;
}
__nm_Tstrata_types_Result_1827b603::C1(__f0) => {
let mut v_73: Tstrata_substrate_product_BundleError;
let mut t_74: Tstrata_types_Result_a5070a23;
v_73 = __f0;
t_74 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_73)) };
r_75 = Tstd_Tuple2_0c066ac6 { f_0: t_74, f_1: t_15.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_78 = r_75;
}
__nm_Tstrata_types_Result_5e593781::C1(__f0) => {
let mut v_76: Tstrata_substrate_product_BundleError;
let mut t_77: Tstrata_types_Result_a5070a23;
v_76 = __f0;
t_77 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_76)) };
r_78 = Tstd_Tuple2_0c066ac6 { f_0: t_77, f_1: t_13.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_78;
}

fn k_strata_substrate_product_read_declaratio_8a186d91_k5c449d51__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-limits"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_k5c449d51() -> Arc<String> { __nm_konst(15306096473541802669u64, "k_strata_substrate_product_read_declaratio_8a186d91_k5c449d51", k_strata_substrate_product_read_declaratio_8a186d91_k5c449d51__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_k5f35f40a__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_k5f35f40a() -> Arc<String> { __nm_konst(10807066470297809748u64, "k_strata_substrate_product_read_declaratio_8a186d91_k5f35f40a", k_strata_substrate_product_read_declaratio_8a186d91_k5f35f40a__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_k8095bfd8__nm_init() -> Arc<String> {
return Arc::new(String::from("capabilities"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_k8095bfd8() -> Arc<String> { __nm_konst(16642348551953657663u64, "k_strata_substrate_product_read_declaratio_8a186d91_k8095bfd8", k_strata_substrate_product_read_declaratio_8a186d91_k8095bfd8__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4() -> Tstrata_types_Result_6525f067 { __nm_konst(7095666345913148886u64, "k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4", k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_k9bcc52f5__nm_init() -> Arc<String> {
return Arc::new(String::from("pool"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_k9bcc52f5() -> Arc<String> { __nm_konst(7618451267954156944u64, "k_strata_substrate_product_read_declaratio_8a186d91_k9bcc52f5", k_strata_substrate_product_read_declaratio_8a186d91_k9bcc52f5__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_ka5d9bef6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-units"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_ka5d9bef6() -> Arc<String> { __nm_konst(1273976309248611510u64, "k_strata_substrate_product_read_declaratio_8a186d91_ka5d9bef6", k_strata_substrate_product_read_declaratio_8a186d91_ka5d9bef6__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_kda7fdd18__nm_init() -> Arc<String> {
return Arc::new(String::from("unit"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_kda7fdd18() -> Arc<String> { __nm_konst(4788000159522330043u64, "k_strata_substrate_product_read_declaratio_8a186d91_kda7fdd18", k_strata_substrate_product_read_declaratio_8a186d91_kda7fdd18__nm_init) }

fn k_strata_substrate_product_read_declaratio_8a186d91_ke342b9a6__nm_init() -> Arc<String> {
return Arc::new(String::from("ledger-pools"));
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_ke342b9a6() -> Arc<String> { __nm_konst(13144314496355837484u64, "k_strata_substrate_product_read_declaratio_8a186d91_ke342b9a6", k_strata_substrate_product_read_declaratio_8a186d91_ke342b9a6__nm_init) }

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_1(mut a0: Tstrata_types_CapabilityName) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_11(mut a0: Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_18(mut a0: Tstrata_types_LedgerUnit) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_23(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_24(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_24(mut cp_26: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_25: Tstrata_types_Result_6525f067;
t_25 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_25, f_1: cp_26 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_28(mut a0: Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_33(mut a0: Tstrata_types_LedgerPoolName) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_38(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_39(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_39(mut cp_41: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_40: Tstrata_types_Result_6525f067;
t_40 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_40, f_1: cp_41 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_43(mut a0: Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_48(mut a0: Arc<String>) -> Arc<String> {
return a0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_53(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_54(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_54(mut cp_56: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_55: Tstrata_types_Result_6525f067;
t_55 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_55, f_1: cp_56 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_58(mut a0: Tstrata_types_LedgerLimit) -> Arc<String> {
return k_strata_kernel_products_ledger_limit_id_935b7f60_u(a0.f_0, a0.f_1, a0.f_6);
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_6(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_7(mut cp_9: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_8: Tstrata_types_Result_6525f067;
t_8 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_8, f_1: cp_9 };
}

pub fn k_strata_substrate_product_read_definition_2514aace(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_b3fa7ce5 {
let mut t_0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<String>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_19845a09>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_8: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId>;
let mut t_9: Tstd_Tuple2_9415a829;
let mut r_43: Tstd_Tuple2_b3fa7ce5;
t_0 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<String> { k_strata_substrate_product_read_definition_2514aace_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<String>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_19845a09 { k_strata_kernel_json_de_types_TriggerDef_712ce8f9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_19845a09>) };
t_4 = k_strata_substrate_product_read_definition_2514aace_k897f0098();
t_5 = k_strata_substrate_product_read_definition_2514aace_k6de9270b();
t_6 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__f5ffb31c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> Tstrata_types_TriggerId { k_strata_substrate_product_read_definition_2514aace_l_7(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId>) };
t_9 = k_strata_substrate_product_parse_list_764e8f80_u(t_0, t_2, t_3, a0, t_4, t_5, t_6, t_8);
{ let __nm_s = t_9.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5fa1f897::C0(__f0) => {
let mut v_10: Tstd_Map_a25d6b91;
let mut t_11: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>;
let mut t_14: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ce2e1641>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_19: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId>;
let mut t_20: Tstd_Tuple2_f711689c;
let mut r_40: Tstd_Tuple2_b3fa7ce5;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<String> { k_strata_substrate_product_read_definition_2514aace_l_12(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>) };
t_14 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ce2e1641 { k_strata_kernel_json_de_types_AutomationDe_257d718e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ce2e1641>) };
t_15 = k_strata_substrate_product_read_definition_2514aace_k47ef5f84();
t_16 = k_strata_substrate_product_read_definition_2514aace_k6de9270b();
t_17 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__9e906497(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_19 = { (Arc::new(move |_a0: Tstrata_types_AutomationDef| -> Tstrata_types_WorkflowId { k_strata_substrate_product_read_definition_2514aace_l_18(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId>) };
t_20 = k_strata_substrate_product_parse_list_c8ed93c0_u(t_11, t_13, t_14, t_9.f_1, t_15, t_16, t_17, t_19);
{ let __nm_s = t_20.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d894e8d5::C0(__f0) => {
let mut v_21: Tstd_Map_2d8a65c3;
let mut t_22: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<String>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId>;
let mut t_31: Tstd_Tuple2_6a359e6d;
let mut r_37: Tstd_Tuple2_b3fa7ce5;
v_21 = __f0;
t_22 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<String> { k_strata_substrate_product_read_definition_2514aace_l_23(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<String>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ff1d8be6 { k_strata_kernel_json_de_types_TenantOperat_775f5f87(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6>) };
t_26 = k_strata_substrate_product_read_definition_2514aace_ke171c2e3();
t_27 = k_strata_substrate_product_read_definition_2514aace_k6de9270b();
t_28 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__a46447ed(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_30 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationDef| -> Tstrata_types_TenantOperationId { k_strata_substrate_product_read_definition_2514aace_l_29(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId>) };
t_31 = k_strata_substrate_product_parse_list_f1f80a7e_u(t_22, t_24, t_25, t_20.f_1, t_26, t_27, t_28, t_30);
{ let __nm_s = t_31.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_381138ac::C0(__f0) => {
let mut v_32: Tstd_Map_4319e4a8;
let mut t_33: Tstd_Tuple3_e1a1c51f;
let mut t_34: Tstrata_types_Result_5ab8bf58;
v_32 = __f0;
t_33 = Tstd_Tuple3_e1a1c51f { f_0: v_10, f_1: v_21, f_2: v_32 };
t_34 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C0(t_33)) };
r_37 = Tstd_Tuple2_b3fa7ce5 { f_0: t_34, f_1: t_31.f_1 };
}
__nm_Tstrata_types_Result_381138ac::C1(__f0) => {
let mut v_35: Tstrata_substrate_product_BundleError;
let mut t_36: Tstrata_types_Result_5ab8bf58;
v_35 = __f0;
t_36 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C1(v_35)) };
r_37 = Tstd_Tuple2_b3fa7ce5 { f_0: t_36, f_1: t_31.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_40 = r_37;
}
__nm_Tstrata_types_Result_d894e8d5::C1(__f0) => {
let mut v_38: Tstrata_substrate_product_BundleError;
let mut t_39: Tstrata_types_Result_5ab8bf58;
v_38 = __f0;
t_39 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C1(v_38)) };
r_40 = Tstd_Tuple2_b3fa7ce5 { f_0: t_39, f_1: t_20.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_43 = r_40;
}
__nm_Tstrata_types_Result_5fa1f897::C1(__f0) => {
let mut v_41: Tstrata_substrate_product_BundleError;
let mut t_42: Tstrata_types_Result_5ab8bf58;
v_41 = __f0;
t_42 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C1(v_41)) };
r_43 = Tstd_Tuple2_b3fa7ce5 { f_0: t_42, f_1: t_9.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_43;
}

fn k_strata_substrate_product_read_definition_2514aace_k47ef5f84__nm_init() -> Arc<String> {
return Arc::new(String::from("automations"));
}

pub fn k_strata_substrate_product_read_definition_2514aace_k47ef5f84() -> Arc<String> { __nm_konst(15217237145904869771u64, "k_strata_substrate_product_read_definition_2514aace_k47ef5f84", k_strata_substrate_product_read_definition_2514aace_k47ef5f84__nm_init) }

fn k_strata_substrate_product_read_definition_2514aace_k6de9270b__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_product_read_definition_2514aace_k6de9270b() -> Arc<String> { __nm_konst(1251332871755996090u64, "k_strata_substrate_product_read_definition_2514aace_k6de9270b", k_strata_substrate_product_read_definition_2514aace_k6de9270b__nm_init) }

fn k_strata_substrate_product_read_definition_2514aace_k897f0098__nm_init() -> Arc<String> {
return Arc::new(String::from("triggers"));
}

pub fn k_strata_substrate_product_read_definition_2514aace_k897f0098() -> Arc<String> { __nm_konst(16261637199219715423u64, "k_strata_substrate_product_read_definition_2514aace_k897f0098", k_strata_substrate_product_read_definition_2514aace_k897f0098__nm_init) }

fn k_strata_substrate_product_read_definition_2514aace_ke171c2e3__nm_init() -> Arc<String> {
return Arc::new(String::from("operations"));
}

pub fn k_strata_substrate_product_read_definition_2514aace_ke171c2e3() -> Arc<String> { __nm_konst(3837847879410634754u64, "k_strata_substrate_product_read_definition_2514aace_ke171c2e3", k_strata_substrate_product_read_definition_2514aace_ke171c2e3__nm_init) }

pub fn k_strata_substrate_product_read_definition_2514aace_l_1(mut a0: Tstrata_types_TriggerId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_12(mut a0: Tstrata_types_WorkflowId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_18(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_23(mut a0: Tstrata_types_TenantOperationId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_29(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_7(mut a0: Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u(mut a0: Arc<Vec<Tstrata_types_Json>>, mut a1: Big, mut a2: Tstd_Tuple2_f84ccbfb) -> Tstd_Tuple2_f84ccbfb {
'l_tail: loop {
__nm_tick("strata.substrate.product.read_event_kinds/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_179: Tstd_Tuple2_f84ccbfb;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut r_171: Tstd_Tuple2_f84ccbfb;
let mut x_172: Tstd_Tuple2_f84ccbfb;
let mut r_175: u8;
let mut r_178: Tstd_Tuple2_f84ccbfb;
x_2 = a0.clone();
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.read_event_kinds/loop0", &*{Arc::new(String::from("array: out of bounds"))});
} else {
}
x_4 = {x_2}[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_54: Tstd_Map_3e2222ea;
v_54 = __f0;
r_171 = k_strata_substrate_product_read_event_kind_34bcc654_u_o0(v_54, a1.clone(), a2);
}
_ => {
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Tstrata_substrate_product_BundleError;
let mut t_13: Tstrata_types_Result_c86416eb;
t_5 = k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb();
t_6 = k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede();
t_7 = __nm_bdec(a1.clone());
t_8 = __nm_cat(t_6, &*{t_7});
t_9 = k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0();
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = __nm_cat(t_5, &*{t_10});
t_12 = k_strata_substrate_product_BundleError_inv_c219b889(t_11);
t_13 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_12)) };
r_171 = Tstd_Tuple2_f84ccbfb { f_0: t_13, f_1: a2.f_1 };
}
}
}
x_172 = r_171;
{ let __nm_s = x_172.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_175 = 1u8;
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
r_175 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_175) != 0 {
let mut t_176: Big;
let mut t_177: Big;
let mut tcp_a0: Arc<Vec<Tstrata_types_Json>>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_f84ccbfb;
t_176 = Big::S(1i64);
t_177 = __nm_badd(a1, t_176);
tcp_a0 = a0;
tcp_a1 = t_177;
tcp_a2 = x_172;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_178 = x_172;
}
r_179 = r_178;
} else {
r_179 = a2;
}
return r_179;
}
}

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061__nm_init() -> Tstrata_types_Result_c86416eb {
return Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061() -> Tstrata_types_Result_c86416eb { __nm_konst(13929594440409649152u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061", k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k241fc293__nm_init() -> Arc<String> {
return Arc::new(String::from("app."));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k241fc293() -> Arc<String> { __nm_konst(6447827623639146094u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k241fc293", k_strata_substrate_product_read_event_kind_34bcc654_u_k241fc293__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0__nm_init() -> Arc<String> {
return Arc::new(String::from(" has no kind"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0() -> Arc<String> { __nm_konst(9874500429049374681u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0", k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k3fb1e748__nm_init() -> Arc<String> {
return Arc::new(String::from("fields"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k3fb1e748() -> Arc<String> { __nm_konst(4085200997210037945u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k3fb1e748", k_strata_substrate_product_read_event_kind_34bcc654_u_k3fb1e748__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k5830f317__nm_init() -> Arc<String> {
return Arc::new(String::from("kind"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k5830f317() -> Arc<String> { __nm_konst(18310807319208433603u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k5830f317", k_strata_substrate_product_read_event_kind_34bcc654_u_k5830f317__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k74ec019f__nm_init() -> Arc<String> {
return Arc::new(String::from(" has "));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k74ec019f() -> Arc<String> { __nm_konst(4428618571826209373u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k74ec019f", k_strata_substrate_product_read_event_kind_34bcc654_u_k74ec019f__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede__nm_init() -> Arc<String> {
return Arc::new(String::from("#"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede() -> Arc<String> { __nm_konst(6935735694347352883u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede", k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k93b621b6__nm_init() -> Arc<String> {
return Arc::new(String::from(" fields, at most 16"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k93b621b6() -> Arc<String> { __nm_konst(12763847721831313890u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_k93b621b6", k_strata_substrate_product_read_event_kind_34bcc654_u_k93b621b6__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_ka45ff557__nm_init() -> Arc<String> {
return Arc::new(String::from(" must begin with app. and a name"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_ka45ff557() -> Arc<String> { __nm_konst(15343713825280896371u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_ka45ff557", k_strata_substrate_product_read_event_kind_34bcc654_u_ka45ff557__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb__nm_init() -> Arc<String> {
return Arc::new(String::from("tenant bundle: event-kinds: "));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb() -> Arc<String> { __nm_konst(11083294687516058317u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb", k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb__nm_init) }

fn k_strata_substrate_product_read_event_kind_34bcc654_u_kde807b65__nm_init() -> Arc<String> {
return Arc::new(String::from(" is declared twice"));
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_kde807b65() -> Arc<String> { __nm_konst(7281130749126671732u64, "k_strata_substrate_product_read_event_kind_34bcc654_u_kde807b65", k_strata_substrate_product_read_event_kind_34bcc654_u_kde807b65__nm_init) }

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_o0(mut v_54: Tstd_Map_3e2222ea, mut a1: Big, mut a2: Tstd_Tuple2_f84ccbfb) -> Tstd_Tuple2_f84ccbfb {
let mut t_55: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_56: Arc<String>;
let mut t_57: Tstd_Option_3ee93bd4;
let mut r_170: Tstd_Tuple2_f84ccbfb;
let mut r_171: Tstd_Tuple2_f84ccbfb;
t_55 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_56 = k_strata_substrate_product_read_event_kind_34bcc654_u_k5830f317();
t_57 = k_std_map_get_a108ffd7_u(t_55, v_54.clone(), t_56);
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Tstrata_substrate_product_BundleError;
let mut t_66: Tstrata_types_Result_c86416eb;
t_58 = k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb();
t_59 = k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede();
t_60 = __nm_bdec(a1);
t_61 = __nm_cat(t_59, &*{t_60});
t_62 = k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0();
t_63 = __nm_cat(t_61, &*{t_62});
t_64 = __nm_cat(t_58, &*{t_63});
t_65 = k_strata_substrate_product_BundleError_inv_c219b889(t_64);
t_66 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_65)) };
r_170 = Tstd_Tuple2_f84ccbfb { f_0: t_66, f_1: a2.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_67: Tstrata_types_Json;
let mut r_169: Tstd_Tuple2_f84ccbfb;
v_67 = __f0;
{ let __nm_s = v_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_97: Arc<String>;
let mut t_98: Arc<String>;
let mut t_99: u8;
let mut t_100: u8;
let mut t_101: Big;
let mut t_102: Big;
let mut t_103: u8;
let mut t_104: u8;
let mut r_148: Tstd_Tuple2_f84ccbfb;
v_97 = __f0;
t_98 = k_strata_substrate_product_read_event_kind_34bcc654_u_k241fc293();
t_99 = k_std_str_starts_with_27c40306_u(v_97.clone(), t_98);
t_100 = ((t_99) ^ (1u8));
t_101 = __nm_bofu(((__nm_sblen(&*{v_97.clone()})) as u128));
t_102 = Big::S(4i64);
t_103 = __nm_beq(t_101, t_102);
t_104 = ((t_100) | (t_103));
if (t_104) != 0 {
let mut t_105: Arc<String>;
let mut t_106: Arc<String>;
let mut t_107: Arc<String>;
let mut t_108: Arc<String>;
let mut t_109: Tstrata_substrate_product_BundleError;
let mut t_110: Tstrata_types_Result_c86416eb;
t_105 = k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb();
t_106 = k_strata_substrate_product_read_event_kind_34bcc654_u_ka45ff557();
t_107 = __nm_cat(v_97, &*{t_106});
t_108 = __nm_cat(t_105, &*{t_107});
t_109 = k_strata_substrate_product_BundleError_inv_c219b889(t_108);
t_110 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_109)) };
r_148 = Tstd_Tuple2_f84ccbfb { f_0: t_110, f_1: a2.f_1 };
} else {
let mut t_111: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_112: Arc<String>;
let mut t_113: Tstd_Option_3ee93bd4;
let mut r_121: Big;
let mut x_122: Big;
let mut t_123: Big;
let mut t_124: u8;
let mut r_147: Tstd_Tuple2_f84ccbfb;
t_111 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_112 = k_strata_substrate_product_read_event_kind_34bcc654_u_k3fb1e748();
t_113 = k_std_map_get_a108ffd7_u(t_111, v_54, t_112);
{ let __nm_s = t_113;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_121 = Big::S(0i64);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_114: Tstrata_types_Json;
let mut r_120: Big;
v_114 = __f0;
{ let __nm_s = v_114;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_118: Arc<Vec<Tstrata_types_Json>>;
v_118 = __f0;
r_120 = __nm_bofu(((({v_118}.len() as u64)) as u128));
}
_ => {
r_120 = Big::S(0i64);
}
}
}
r_121 = r_120;
}
_ => {
__nm_trap();
}
}
}
x_122 = r_121;
t_123 = Big::S(16i64);
t_124 = __nm_blt(t_123, x_122.clone());
if (t_124) != 0 {
let mut t_125: Arc<String>;
let mut t_126: Arc<String>;
let mut t_127: Arc<String>;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Arc<String>;
let mut t_133: Tstrata_substrate_product_BundleError;
let mut t_134: Tstrata_types_Result_c86416eb;
t_125 = k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb();
t_126 = k_strata_substrate_product_read_event_kind_34bcc654_u_k74ec019f();
t_127 = __nm_cat(v_97, &*{t_126});
t_128 = __nm_bdec(x_122);
t_129 = __nm_cat(t_127, &*{t_128});
t_130 = k_strata_substrate_product_read_event_kind_34bcc654_u_k93b621b6();
t_131 = __nm_cat(t_129, &*{t_130});
t_132 = __nm_cat(t_125, &*{t_131});
t_133 = k_strata_substrate_product_BundleError_inv_c219b889(t_132);
t_134 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_133)) };
r_147 = Tstd_Tuple2_f84ccbfb { f_0: t_134, f_1: a2.f_1 };
} else {
let mut t_135: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_136: u8;
let mut r_146: Tstd_Tuple2_f84ccbfb;
t_135 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_136 = k_std_set_has_d3ea80de_u(t_135, a2.f_1.clone(), v_97.clone());
if (t_136) != 0 {
let mut t_137: Arc<String>;
let mut t_138: Arc<String>;
let mut t_139: Arc<String>;
let mut t_140: Arc<String>;
let mut t_141: Tstrata_substrate_product_BundleError;
let mut t_142: Tstrata_types_Result_c86416eb;
t_137 = k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb();
t_138 = k_strata_substrate_product_read_event_kind_34bcc654_u_kde807b65();
t_139 = __nm_cat(v_97, &*{t_138});
t_140 = __nm_cat(t_137, &*{t_139});
t_141 = k_strata_substrate_product_BundleError_inv_c219b889(t_140);
t_142 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_141)) };
r_146 = Tstd_Tuple2_f84ccbfb { f_0: t_142, f_1: a2.f_1 };
} else {
let mut t_143: Tstrata_types_Result_c86416eb;
let mut t_144: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_145: Tstd_Set_284063f7;
t_143 = k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061();
t_144 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_145 = k_std_set_insert_9d1a40e7_u(t_144, a2.f_1, v_97);
r_146 = Tstd_Tuple2_f84ccbfb { f_0: t_143, f_1: t_145 };
}
r_147 = r_146;
}
r_148 = r_147;
}
r_169 = r_148;
}
_ => {
let mut t_68: Arc<String>;
let mut t_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Arc<String>;
let mut t_75: Tstrata_substrate_product_BundleError;
let mut t_76: Tstrata_types_Result_c86416eb;
t_68 = k_strata_substrate_product_read_event_kind_34bcc654_u_kd2eabfdb();
t_69 = k_strata_substrate_product_read_event_kind_34bcc654_u_k90940ede();
t_70 = __nm_bdec(a1);
t_71 = __nm_cat(t_69, &*{t_70});
t_72 = k_strata_substrate_product_read_event_kind_34bcc654_u_k3a7fc1b0();
t_73 = __nm_cat(t_71, &*{t_72});
t_74 = __nm_cat(t_68, &*{t_73});
t_75 = k_strata_substrate_product_BundleError_inv_c219b889(t_74);
t_76 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_75)) };
r_169 = Tstd_Tuple2_f84ccbfb { f_0: t_76, f_1: a2.f_1 };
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

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_89598b3a {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Arc<String>;
let mut x_2: Tstd_Option_3ee93bd4;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Arc<String>;
let mut x_5: Tstd_Map_3e2222ea;
let mut r_33: Tstd_Tuple2_89598b3a;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_strata_substrate_product_read_event_kind_3a0b46d4_ka83d57fe();
x_2 = k_std_map_get_a108ffd7_u(t_0, a0.clone(), t_1);
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_strata_substrate_product_read_event_kind_3a0b46d4_ka83d57fe();
x_5 = k_std_map_remove_4051ab66_u(t_3, a0, t_4);
{ let __nm_s = x_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_6: Tstrata_types_Result_d57cd77e;
t_6 = k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e();
r_33 = Tstd_Tuple2_89598b3a { f_0: t_6, f_1: x_5 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_7: Tstrata_types_Json;
let mut r_32: Tstd_Tuple2_89598b3a;
v_7 = __f0;
{ let __nm_s = v_7;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_8: Tstrata_types_Result_d57cd77e;
t_8 = k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e();
r_32 = Tstd_Tuple2_89598b3a { f_0: t_8, f_1: x_5 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_21: Arc<Vec<Tstrata_types_Json>>;
let mut t_22: Big;
let mut t_23: Tstd_Tuple2_f84ccbfb;
let mut t_24: Tstd_Tuple2_f84ccbfb;
let mut r_27: Tstrata_types_Result_d57cd77e;
v_21 = __f0;
t_22 = Big::S(0i64);
t_23 = k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e();
t_24 = k_strata_substrate_product_read_event_kind_34bcc654_u(v_21, t_22, t_23);
{ let __nm_s = t_24.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_27 = Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C0(t_24.f_1)) };
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
let mut v_26: Tstrata_substrate_product_BundleError;
v_26 = __f0;
r_27 = Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C1(v_26)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = Tstd_Tuple2_89598b3a { f_0: r_27, f_1: x_5 };
}
_ => {
let mut t_10: Arc<String>;
let mut t_11: Tstrata_substrate_product_BundleError;
let mut t_12: Tstrata_types_Result_d57cd77e;
t_10 = k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c();
t_11 = k_strata_substrate_product_BundleError_inv_c219b889(t_10);
t_12 = Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C1(t_11)) };
r_32 = Tstd_Tuple2_89598b3a { f_0: t_12, f_1: x_5 };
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

fn k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e__nm_init() -> Tstrata_types_Result_d57cd77e {
let mut t_0: Tstd_Set_284063f7;
t_0 = k_std_set_empty_f00da84b();
return Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C0(t_0)) };
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e() -> Tstrata_types_Result_d57cd77e { __nm_konst(5116272065246435336u64, "k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e", k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e__nm_init) }

fn k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c__nm_init() -> Arc<String> {
return __nm_cat(Arc::new(String::from("tenant bundle: event-kinds: ")), &*{Arc::new(String::from("must be a list of event kind declarations"))});
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c() -> Arc<String> { __nm_konst(3806029433686037130u64, "k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c", k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c__nm_init) }

fn k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e__nm_init() -> Tstd_Tuple2_f84ccbfb {
let mut t_0: Tstrata_types_Result_c86416eb;
let mut t_1: Tstd_Set_284063f7;
t_0 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
t_1 = k_std_set_empty_f00da84b();
return Tstd_Tuple2_f84ccbfb { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e() -> Tstd_Tuple2_f84ccbfb { __nm_konst(7327841956443915107u64, "k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e", k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e__nm_init) }

fn k_strata_substrate_product_read_event_kind_3a0b46d4_ka83d57fe__nm_init() -> Arc<String> {
return Arc::new(String::from("event-kinds"));
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_ka83d57fe() -> Arc<String> { __nm_konst(578856972605605138u64, "k_strata_substrate_product_read_event_kind_3a0b46d4_ka83d57fe", k_strata_substrate_product_read_event_kind_3a0b46d4_ka83d57fe__nm_init) }

pub fn k_strata_substrate_product_read_settings_09aeb754(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_f89c4f6b {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<String>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_53ab3231>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
let mut t_10: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingId>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<String> { k_strata_substrate_product_read_settings_09aeb754_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<String>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_53ab3231 { k_strata_kernel_json_de_types_SettingDef_01548733(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_53ab3231>) };
t_4 = k_strata_substrate_product_read_settings_09aeb754_k9f65aa91();
t_5 = k_strata_substrate_product_read_settings_09aeb754_kda071563();
t_10 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_settings_09aeb754_l_6(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingId { k_strata_substrate_product_read_settings_09aeb754_l_11(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingId>) };
return k_strata_substrate_product_parse_list_1bbbc158_u(t_0, t_2, t_3, a0, t_4, t_5, t_10, t_12);
}

fn k_strata_substrate_product_read_settings_09aeb754_k9f65aa91__nm_init() -> Arc<String> {
return Arc::new(String::from("settings"));
}

pub fn k_strata_substrate_product_read_settings_09aeb754_k9f65aa91() -> Arc<String> { __nm_konst(15407946068878960708u64, "k_strata_substrate_product_read_settings_09aeb754_k9f65aa91", k_strata_substrate_product_read_settings_09aeb754_k9f65aa91__nm_init) }

fn k_strata_substrate_product_read_settings_09aeb754_kd0113136__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_read_settings_09aeb754_kd0113136() -> Tstrata_types_Result_6525f067 { __nm_konst(309913328342744256u64, "k_strata_substrate_product_read_settings_09aeb754_kd0113136", k_strata_substrate_product_read_settings_09aeb754_kd0113136__nm_init) }

fn k_strata_substrate_product_read_settings_09aeb754_kda071563__nm_init() -> Arc<String> {
return Arc::new(String::from("id"));
}

pub fn k_strata_substrate_product_read_settings_09aeb754_kda071563() -> Arc<String> { __nm_konst(15778602223682312734u64, "k_strata_substrate_product_read_settings_09aeb754_kda071563", k_strata_substrate_product_read_settings_09aeb754_kda071563__nm_init) }

pub fn k_strata_substrate_product_read_settings_09aeb754_l_1(mut a0: Tstrata_types_SettingId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_settings_09aeb754_l_11(mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_settings_09aeb754_l_6(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_settings_09aeb754_l_7(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_settings_09aeb754_l_7(mut cp_9: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_8: Tstrata_types_Result_6525f067;
t_8 = k_strata_substrate_product_read_settings_09aeb754_kd0113136();
return Tstd_Tuple2_df67bd7f { f_0: t_8, f_1: cp_9 };
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5(mut a0: Tstrata_types_Json) -> Tstrata_types_Json {
let mut r_50: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_50 = k_strata_substrate_product_snake_keys_3a8f97f5_k1f82271f();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
v_1 = __f0;
r_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(v_1)) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
let mut t_5: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Json>;
let mut t_6: Arc<Vec<Tstrata_types_Json>>;
let mut t_7: u64;
let mut t_8: u64;
v_3 = __f0;
t_5 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Json { k_strata_substrate_product_snake_keys_3a8f97f5_l_4(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Json>) };
t_6 = Arc::new(Vec::<Tstrata_types_Json>::new());
t_7 = 0u64;
t_8 = (v_3.len() as u64);
'l_L_9: loop {
__nm_tick("strata.substrate.product.snake_keys");
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
{ let __v = (&*(t_5.clone()))(v_3[__nm_ix(t_7)].clone()); __nm_push("strata.substrate.product.snake_keys", &mut t_6, __v); }
t_7 = (t_7).wrapping_add(1u64);
}
r_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_6)) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_10: Tstd_Map_3e2222ea;
let mut t_11: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_12: Tstd_Map_3e2222ea;
let mut t_13: Tstd_Map_3e2222ea;
let mut t_15: u64;
let mut t_16: u64;
v_10 = __f0;
t_11 = k_std_map_entries_cdcfb600(v_10);
t_12 = k_std_map_empty_0cbb3f3c();
t_13 = t_12;
t_15 = 0u64;
t_16 = (t_11.len() as u64);
'l_L_17: loop {
__nm_tick("strata.substrate.product.snake_keys");
let mut t_14: Tstd_Tuple2_10f8778a;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Arc<Vec<u32>>;
let mut t_25: Arc<dyn Fn(u32) -> Big>;
let mut t_26: Arc<Vec<Big>>;
let mut t_27: u64;
let mut t_28: u64;
let mut t_30: Arc<String>;
let mut r_49: Tstrata_types_Json;
if ((((t_15) >= (t_16)) as u8)) != 0 {
break 'l_L_17;
} else {
}
t_14 = t_11[__nm_ix(t_15)].clone();
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_std_str_chars_34ebed42(t_14.f_0.clone());
t_25 = { (Arc::new(move |_a0: u32| -> Big { k_strata_substrate_product_snake_keys_3a8f97f5_l_20(_a0) }) as Arc<dyn Fn(u32) -> Big>) };
t_26 = Arc::new(Vec::<Big>::new());
t_27 = 0u64;
t_28 = (t_19.len() as u64);
'l_L_29: loop {
__nm_tick("strata.substrate.product.snake_keys");
if ((((t_27) >= (t_28)) as u8)) != 0 {
break 'l_L_29;
} else {
}
{ let __v = (&*(t_25.clone()))(t_19[__nm_ix(t_27)].clone()); __nm_push("strata.substrate.product.snake_keys", &mut t_26, __v); }
t_27 = (t_27).wrapping_add(1u64);
}
t_30 = k_std_unicode_encode_7dd1ca56(t_26);
{ let __nm_s = t_14.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_35: Tstd_Map_3e2222ea;
let mut t_36: Arc<String>;
let mut t_37: u8;
let mut r_48: Tstrata_types_Json;
v_35 = __f0.clone();
t_36 = k_strata_substrate_product_snake_keys_3a8f97f5_k933329ae();
t_37 = __nm_seq(&*{t_14.f_0}, &*{t_36});
if (t_37) != 0 {
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_39: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_42: Arc<dyn Fn(Tstd_Tuple2_10f8778a) -> Tstd_Tuple2_10f8778a>;
let mut t_43: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_44: u64;
let mut t_45: u64;
let mut t_47: Tstd_Map_3e2222ea;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_std_map_entries_cdcfb600(v_35);
t_42 = { (Arc::new(move |_a0: Tstd_Tuple2_10f8778a| -> Tstd_Tuple2_10f8778a { k_strata_substrate_product_snake_keys_3a8f97f5_l_40(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_10f8778a) -> Tstd_Tuple2_10f8778a>) };
t_43 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
t_44 = 0u64;
t_45 = (t_39.len() as u64);
'l_L_46: loop {
__nm_tick("strata.substrate.product.snake_keys");
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
{ let __v = (&*(t_42.clone()))(t_39[__nm_ix(t_44)].clone()); __nm_push("strata.substrate.product.snake_keys", &mut t_43, __v); }
t_44 = (t_44).wrapping_add(1u64);
}
t_47 = k_std_map_of_entries_4c8f995d_u(t_38, t_43);
r_48 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_47)) };
} else {
r_48 = k_strata_substrate_product_snake_keys_3a8f97f5(t_14.f_1);
}
r_49 = r_48;
}
_ => {
r_49 = k_strata_substrate_product_snake_keys_3a8f97f5(t_14.f_1);
}
}
}
t_13 = k_std_map_insert_a965dc39_u(t_18, t_13, t_30, r_49);
t_15 = (t_15).wrapping_add(1u64);
}
r_50 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_50;
}

fn k_strata_substrate_product_snake_keys_3a8f97f5_k1f82271f__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) };
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_k1f82271f() -> Tstrata_types_Json { __nm_konst(1992823488409998583u64, "k_strata_substrate_product_snake_keys_3a8f97f5_k1f82271f", k_strata_substrate_product_snake_keys_3a8f97f5_k1f82271f__nm_init) }

fn k_strata_substrate_product_snake_keys_3a8f97f5_k933329ae__nm_init() -> Arc<String> {
return Arc::new(String::from("body"));
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_k933329ae() -> Arc<String> { __nm_konst(16718927572164192099u64, "k_strata_substrate_product_snake_keys_3a8f97f5_k933329ae", k_strata_substrate_product_snake_keys_3a8f97f5_k933329ae__nm_init) }

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_l_20(mut a0: u32) -> Big {
let mut t_21: Big;
let mut t_22: Big;
let mut t_23: u8;
let mut r_24: Big;
t_21 = k_std_char_code_b1b749bb(a0);
t_22 = Big::S(45i64);
t_23 = __nm_beq(t_21, t_22);
if (t_23) != 0 {
r_24 = Big::S(95i64);
} else {
r_24 = k_std_char_code_b1b749bb(a0);
}
return r_24;
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_l_4(mut a0: Tstrata_types_Json) -> Tstrata_types_Json {
return k_strata_substrate_product_snake_keys_3a8f97f5(a0);
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_l_40(mut a0: Tstd_Tuple2_10f8778a) -> Tstd_Tuple2_10f8778a {
let mut t_41: Tstrata_types_Json;
t_41 = k_strata_substrate_product_snake_keys_3a8f97f5(a0.f_1);
return Tstd_Tuple2_10f8778a { f_0: a0.f_0, f_1: t_41 };
}

pub fn k_strata_substrate_product_text_to_ast_6607c626_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_20: Tstd_Tuple2_df67bd7f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
let mut r_15: Tstd_Tuple2_df67bd7f;
v_5 = __f0.clone();
t_6 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(v_5);
{ let __nm_s = t_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut v_7: Tstrata_types_Expr;
let mut t_8: Tstrata_types_Result_6525f067;
let mut t_9: Tstrata_types_Json;
v_7 = __f0;
t_8 = k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395();
t_9 = k_strata_kernel_json_types_Expr_91450e05(v_7);
r_15 = Tstd_Tuple2_df67bd7f { f_0: t_8, f_1: t_9 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Arc<String>;
let mut t_14: Tstrata_types_Result_6525f067;
v_10 = __f0;
t_11 = k_strata_substrate_product_text_to_ast_6607c626_u_k21b1faa9();
t_12 = __nm_cat(a1, &*{t_11});
t_13 = __nm_cat(t_12, &*{v_10});
t_14 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_13)) };
r_15 = Tstd_Tuple2_df67bd7f { f_0: t_14, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_20 = r_15;
}
_ => {
let mut t_0: Tstrata_types_Result_6525f067;
t_0 = k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395();
r_20 = Tstd_Tuple2_df67bd7f { f_0: t_0, f_1: a0 };
}
}
}
return r_20;
}

fn k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395() -> Tstrata_types_Result_6525f067 { __nm_konst(12665311521933958387u64, "k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395", k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395__nm_init) }

fn k_strata_substrate_product_text_to_ast_6607c626_u_k21b1faa9__nm_init() -> Arc<String> {
return Arc::new(String::from(": "));
}

pub fn k_strata_substrate_product_text_to_ast_6607c626_u_k21b1faa9() -> Arc<String> { __nm_konst(13178577015777224055u64, "k_strata_substrate_product_text_to_ast_6607c626_u_k21b1faa9", k_strata_substrate_product_text_to_ast_6607c626_u_k21b1faa9__nm_init) }

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u(mut a0: Tstrata_substrate_ui_Manifest, mut a1: Arc<String>) -> Tstd_Option_db508fe3 {
let mut t_0: Tstd_Option_db508fe3;
let mut t_1: Tstd_Option_db508fe3;
let mut t_3: u64;
let mut t_4: u64;
t_0 = k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u_kb93426f6();
t_1 = t_0;
t_3 = 0u64;
t_4 = (a0.f_2.len() as u64);
'l_L_5: loop {
__nm_tick("strata.substrate.ui.Manifest.screen_of_view");
let mut t_2: Tstrata_substrate_ui_ManifestEntry;
let mut r_13: Tstd_Option_db508fe3;
if ((((t_3) >= (t_4)) as u8)) != 0 {
break 'l_L_5;
} else {
}
t_2 = a0.f_2[__nm_ix(t_3)].clone();
{ let __nm_s = t_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_db508fe3::C0 => {
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut r_9: u8;
let mut t_10: u8;
let mut r_11: Tstd_Option_db508fe3;
t_6 = k_strata_substrate_ui_SCREEN_PART_c8bc6f79(0u8);
t_7 = __nm_seq(&*{t_2.f_0.clone()}, &*{t_6});
{ let __nm_s = t_2.f_4.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = 0u8;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_8: Arc<String>;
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
let mut r_3: u8;
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_91649729::C0 => {
r_3 = 1u8;
}
__nm_Tstd_Option_91649729::C1(__f0) => {
let mut v_0: Tstrata_substrate_ui_Kept;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_2: Tstd_Set_284063f7;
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

pub fn k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut r_1: u8;
{ let __nm_s = a0.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0c3d9270::C0 => {
r_1 = 1u8;
}
__nm_Tstd_Option_0c3d9270::C1(__f0) => {
let mut v_0: Tstrata_substrate_ui_Viewer;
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

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_UiOutcome) -> Tstrata_types_UiOutcome {
let mut r_5: Tstd_Option_ac72a09a;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = k_strata_substrate_ui_Narrow_outcome_497c8a17_u_ka057c35b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_0: Arc<String>;
let mut t_2: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_3: u8;
let mut r_4: Tstd_Option_ac72a09a;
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

pub fn k_strata_substrate_ui_Viewer_may_query_73c92737_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_QueryId) -> u8 {
let mut t_0: Tstrata_types_TenantSchema;
let mut t_1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_2: Tstd_Option_deb6976a;
let mut r_4: u8;
t_0 = a0.f_0.f_5.clone();
t_1 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_2 = k_std_map_get_44a7418e_u(t_1, t_0.f_8, a1);
{ let __nm_s = t_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_4 = 0u8;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_3: Tstrata_types_QueryDef;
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

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_ObjectTypeId) -> u8 {
let mut x_5: Arc<dyn Fn(Tstrata_types_Principal) -> u8>;
let mut t_6: u8;
let mut r_10: u8;
x_5 = { let __c0 = a0.f_0; let __c1 = a1; (Arc::new(move |_a0: Tstrata_types_Principal| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_l_0(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_Principal) -> u8>) };
t_6 = (&*(x_5.clone()))(a0.f_1);
if (t_6) != 0 {
let mut r_9: u8;
{ let __nm_s = a0.f_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_1e1b3699::C0 => {
r_9 = 1u8;
}
__nm_Tstd_Option_1e1b3699::C1(__f0) => {
let mut v_7: Tstrata_types_PrincipalId;
let mut t_8: Tstrata_types_Principal;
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
let mut t_2: Tstrata_types_Action;
let mut t_4: Tstrata_types_Resource;
t_2 = k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_kf78156e3();
t_4 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_3)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_1, a0, t_2, t_4);
}

pub fn k_strata_substrate_ui_Viewer_may_read_fiel_dc0ee5c4_u(mut a0: Tstrata_substrate_ui_Viewer, mut a1: Tstrata_types_FieldDef) -> u8 {
let mut r_26: u8;
{ let __nm_s = a1.f_6;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28e54c83::C0 => {
r_26 = 1u8;
}
__nm_Tstd_Option_28e54c83::C1(__f0) => {
let mut v_0: Tstrata_types_Expr;
let mut x_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: u8;
let mut t_4: Arc<String>;
let mut t_5: u8;
let mut t_6: Arc<String>;
let mut t_7: u8;
let mut t_8: Arc<String>;
let mut t_9: u8;
let mut t_10: u8;
let mut t_11: u8;
let mut t_12: u8;
let mut r_25: u8;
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
let mut x_13: Tstd_Set_a4e5261e;
let mut t_14: Tstd_Option_f8e46209;
let mut t_15: Tstd_Option_f8e46209;
let mut t_16: Tstd_Option_f8e46209;
let mut t_17: Tstd_Map_7ba94ddd;
let mut t_18: Tstrata_types_Timestamp;
let mut t_19: Tstd_Option_af2ab5ca;
let mut x_20: Tstrata_kernel_expr_Env;
let mut t_21: Tstrata_types_Result_f9bc265d;
let mut r_24: u8;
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
let mut v_22: u8;
v_22 = __f0;
r_24 = v_22;
}
__nm_Tstrata_types_Result_f9bc265d::C1(__f0) => {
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
let mut r_23: Tstd_Option_48120f70;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C2(__f0) => {
let mut v_5: Tstrata_types_UiAction;
let mut t_8: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_10: u8;
let mut r_19: Tstd_Option_48120f70;
v_5 = __f0;
t_8 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_action_of_ec483613_l_7(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_10 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_6.clone(), t_8, cp_9);
if (t_10) != 0 {
let mut x_11: Tstrata_types_UiOutcome;
let mut x_12: Tstrata_types_UiAction;
let mut t_14: Arc<String>;
let mut x_15: Tstrata_types_Json;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstrata_types_Json;
let mut t_18: Tstd_Tuple2_10f8778a;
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
_ => {
r_23 = k_strata_substrate_ui_action_of_ec483613_k54a83129();
}
}
}
return r_23;
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_7(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_1;
}

fn k_strata_substrate_ui_build_35c397a2_u_k1455df4f__nm_init() -> Arc<String> {
return Arc::new(String::from("sections"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k1455df4f() -> Arc<String> { __nm_konst(8271668336616467445u64, "k_strata_substrate_ui_build_35c397a2_u_k1455df4f", k_strata_substrate_ui_build_35c397a2_u_k1455df4f__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k215e9e78__nm_init() -> Arc<String> {
return Arc::new(String::from("actions"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k215e9e78() -> Arc<String> { __nm_konst(10973690784504364594u64, "k_strata_substrate_ui_build_35c397a2_u_k215e9e78", k_strata_substrate_ui_build_35c397a2_u_k215e9e78__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k8f6d12da__nm_init() -> Arc<String> {
return Arc::new(String::from("screen"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k8f6d12da() -> Arc<String> { __nm_konst(5022639966587877587u64, "k_strata_substrate_ui_build_35c397a2_u_k8f6d12da", k_strata_substrate_ui_build_35c397a2_u_k8f6d12da__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_k93f5dec3__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(Arc::new(String::from("screen")))) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k93f5dec3() -> Tstrata_types_Json { __nm_konst(13821426060048197908u64, "k_strata_substrate_ui_build_35c397a2_u_k93f5dec3", k_strata_substrate_ui_build_35c397a2_u_k93f5dec3__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kc56f3f08__nm_init() -> Tstd_Tuple2_2187883f {
let mut t_0: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut t_1: Tstd_Map_3e2222ea;
t_0 = Arc::new(Vec::<Tstrata_substrate_ui_ManifestEntry>::new());
t_1 = k_std_map_empty_0cbb3f3c();
return Tstd_Tuple2_2187883f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kc56f3f08() -> Tstd_Tuple2_2187883f { __nm_konst(5102281353423806028u64, "k_strata_substrate_ui_build_35c397a2_u_kc56f3f08", k_strata_substrate_ui_build_35c397a2_u_kc56f3f08__nm_init) }

fn k_strata_substrate_ui_build_35c397a2_u_kce58da7c__nm_init() -> Arc<String> {
return Arc::new(String::from("live"));
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kce58da7c() -> Arc<String> { __nm_konst(8600330683995377096u64, "k_strata_substrate_ui_build_35c397a2_u_kce58da7c", k_strata_substrate_ui_build_35c397a2_u_kce58da7c__nm_init) }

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

pub fn k_strata_substrate_ui_build_35c397a2_u_l_28(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2;
}

fn k_strata_substrate_ui_definition_40f6d044_k4dafa6f0__nm_init() -> Tstrata_substrate_ui_Narrow {
let mut t_0: Tstd_Option_0c3d9270;
let mut t_1: Tstd_Option_91649729;
t_0 = Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) };
t_1 = Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) };
return Tstrata_substrate_ui_Narrow { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_ui_definition_40f6d044_k4dafa6f0() -> Tstrata_substrate_ui_Narrow { __nm_konst(15663191508360518136u64, "k_strata_substrate_ui_definition_40f6d044_k4dafa6f0", k_strata_substrate_ui_definition_40f6d044_k4dafa6f0__nm_init) }

pub fn k_strata_substrate_ui_fingerprinted_53114fbd(mut a0: Tstd_Map_3e2222ea) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Json;
let mut x_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Arc<String>;
let mut t_4: Tstrata_types_Json;
let mut t_5: Tstd_Map_3e2222ea;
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
let mut r_23: Tstd_Option_48120f70;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C1(__f0) => {
let mut v_4: Tstrata_types_UiForm;
let mut t_7: Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>;
let mut t_9: u8;
let mut r_18: Tstd_Option_48120f70;
v_4 = __f0;
t_7 = { (Arc::new(move |_a0: Tstrata_substrate_ui_Kept| -> Tstd_Set_284063f7 { k_strata_substrate_ui_form_of_5b4182b5_l_6(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7>) };
t_9 = k_strata_substrate_ui_Narrow_keeps_f24e0c2a_u(cp_5.clone(), t_7, cp_8);
if (t_9) != 0 {
let mut x_10: Tstrata_types_UiOutcome;
let mut x_11: Tstrata_types_UiForm;
let mut t_13: Arc<String>;
let mut x_14: Tstrata_types_Json;
let mut t_15: Tstrata_types_Json;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Tuple2_10f8778a;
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
_ => {
r_23 = k_strata_substrate_ui_form_of_5b4182b5_ke9eee902();
}
}
}
return r_23;
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_6(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_0;
}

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
let mut r_11: Tstd_Option_48120f70;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_UiElement::C3(__f0) => {
let mut v_6: Tstrata_types_UiLiveBinding;
let mut t_7: Tstrata_types_Json;
let mut t_8: Tstd_Tuple2_10f8778a;
v_6 = __f0;
t_7 = k_strata_kernel_json_types_UiLiveBinding_0cc94f30(v_6.clone());
t_8 = Tstd_Tuple2_10f8778a { f_0: v_6.f_0, f_1: t_7 };
r_11 = Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C1(t_8)) };
}
_ => {
r_11 = k_strata_substrate_ui_live_of_50d8820a_kef62eaae();
}
}
}
return r_11;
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
let mut t_18: Arc<String>;
let mut r_20: Tstrata_types_Json;
let mut t_21: Tstd_Map_3e2222ea;
let mut t_22: Arc<String>;
let mut t_23: Tstrata_types_Json;
let mut t_24: Tstd_Map_3e2222ea;
let mut t_25: Arc<String>;
let mut r_27: Tstd_Option_ac72a09a;
let mut r_29: Tstrata_types_Json;
let mut t_30: Tstd_Map_3e2222ea;
let mut t_31: Arc<String>;
let mut r_33: Tstd_Option_ac72a09a;
let mut r_35: Tstrata_types_Json;
let mut t_36: Tstd_Map_3e2222ea;
t_0 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_44a7418e_u(t_0, a0.f_8.clone(), a1.clone());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_4 = k_strata_substrate_ui_lookup_shape_562970b8_u_k93ff860d();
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
r_8 = k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f();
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
r_11 = k_strata_substrate_ui_lookup_shape_562970b8_u_k268be42f();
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
t_18 = k_strata_substrate_ui_lookup_shape_562970b8_u_k50ddf2eb();
{ let __nm_s = x_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_20 = k_strata_substrate_ui_lookup_shape_562970b8_u_k8bca3661();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_19: Arc<String>;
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
let mut v_26: Tstrata_types_FieldId;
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
let mut v_28: Arc<String>;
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
let mut v_32: Tstrata_types_FieldId;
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
let mut v_34: Arc<String>;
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
let mut x_0: Tstd_Option_15e9a4e0;
let mut t_1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut x_2: Tstd_Option_c840c1c2;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<String>;
let mut t_6: Tstrata_types_Json;
let mut x_7: Tstd_Map_3e2222ea;
let mut r_17: Tstd_Option_e67dac91;
let mut r_22: Tstd_Map_3e2222ea;
let mut x_23: Tstd_Map_3e2222ea;
let mut t_24: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_25: Arc<String>;
let mut r_75: Arc<Vec<Tstrata_types_Json>>;
let mut t_76: Tstrata_types_Json;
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
let mut v_8: Tstrata_types_ObjectTypeDef;
let mut x_9: Tstd_Option_e67dac91;
let mut r_16: Tstd_Option_e67dac91;
v_8 = __f0.clone();
x_9 = k_strata_substrate_project_title_field_ec951105_u(v_8.clone(), x_0.clone());
{ let __nm_s = x_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_e67dac91::C0 => {
r_16 = k_strata_substrate_ui_object_shape_e5001e25_u_kb1c45e34();
}
__nm_Tstd_Option_e67dac91::C1(__f0) => {
let mut v_10: Tstrata_types_FieldId;
let mut t_11: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
let mut t_12: Tstd_Option_0e9265c3;
let mut r_14: u8;
let mut r_15: Tstd_Option_e67dac91;
v_10 = __f0;
t_11 = { (Arc::new(move |_a0: Tstrata_types_FieldId| -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering> { k_strata_types_FieldId_cmp_4d61d8d6(_a0) }) as Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>) };
t_12 = k_std_map_get_57f6cd71_u(t_11, v_8.f_2, v_10.clone());
{ let __nm_s = t_12;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_0e9265c3::C0 => {
r_14 = 1u8;
}
__nm_Tstd_Option_0e9265c3::C1(__f0) => {
let mut v_13: Tstrata_types_FieldDef;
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
let mut v_18: Tstrata_types_FieldId;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_Json;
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
let mut v_26: Tstrata_types_ObjectTypeDef;
let mut t_29: Arc<dyn Fn(Tstrata_types_FieldDef) -> u8>;
let mut t_30: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_31: Arc<Vec<Tstrata_types_FieldDef>>;
let mut t_70: Arc<dyn Fn(Tstrata_types_FieldDef) -> Tstrata_types_Json>;
let mut t_71: Arc<Vec<Tstrata_types_Json>>;
let mut t_72: u64;
let mut t_73: u64;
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
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Map_3e2222ea;
let mut t_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Tstrata_types_Json;
let mut x_38: Tstd_Map_3e2222ea;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Arc<String>;
let mut t_42: Arc<String>;
let mut t_43: Tstrata_types_Json;
let mut x_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Arc<String>;
let mut t_47: Tstrata_types_Json;
let mut x_48: Tstd_Map_3e2222ea;
let mut r_52: Tstd_Option_502d9016;
let mut r_69: Tstd_Map_3e2222ea;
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
let mut v_50: Tstrata_types_UiPresentation;
let mut t_51: Arc<dyn Fn(Tstrata_types_FieldId) -> Arc<dyn Fn(Tstrata_types_FieldId) -> Tstd_Ordering>>;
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
let mut v_53: Tstrata_types_UiFieldDisplay;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Arc<String>;
let mut t_56: Tstrata_types_Json;
let mut x_57: Tstd_Map_3e2222ea;
let mut r_68: Tstd_Map_3e2222ea;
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
let mut v_58: Tstd_Map_f7883c28;
let mut t_59: Big;
let mut t_60: Big;
let mut t_61: u8;
let mut r_67: Tstd_Map_3e2222ea;
v_58 = __f0;
t_59 = Big::S(0i64);
t_60 = k_std_map_size_a78ed819(v_58.clone());
t_61 = __nm_blt(t_59, t_60);
if (t_61) != 0 {
let mut t_62: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_63: Arc<String>;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_65: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_66: Tstrata_types_Json;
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
t_12 = __nm_seq(&*{v_11.f_0}, &*{a1.clone()});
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
let mut t_2: Arc<String>;
let mut t_3: Tstrata_types_Json;
let mut x_4: Tstd_Map_3e2222ea;
let mut r_42: Tstrata_types_Json;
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
let mut v_5: Tstd_Map_4319e4a8;
let mut t_6: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_7: Tstrata_types_TenantOperationId;
let mut t_8: Tstd_Option_113152d7;
let mut r_41: Tstrata_types_Json;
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
let mut v_9: Tstrata_types_TenantOperationDef;
let mut t_26: Arc<dyn Fn(Tstrata_types_TenantOperationInput) -> Tstrata_types_Json>;
let mut t_27: Arc<Vec<Tstrata_types_Json>>;
let mut t_28: u64;
let mut t_29: u64;
let mut x_31: Arc<Vec<Tstrata_types_Json>>;
let mut t_32: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_33: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_34: Tstd_Map_3e2222ea;
let mut t_35: Arc<String>;
let mut t_36: Tstrata_types_Json;
let mut t_37: Tstd_Map_3e2222ea;
let mut t_38: Arc<String>;
let mut t_39: Tstrata_types_Json;
let mut x_40: Tstd_Map_3e2222ea;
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
let mut t_11: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstd_Map_3e2222ea;
let mut t_15: Arc<String>;
let mut t_16: Tstrata_types_Json;
let mut t_17: Tstd_Map_3e2222ea;
let mut t_18: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Tstrata_types_Json;
let mut t_22: Tstd_Map_3e2222ea;
let mut t_23: Arc<String>;
let mut t_24: Tstrata_types_Json;
let mut t_25: Tstd_Map_3e2222ea;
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

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u(mut a0: Tstrata_types_TenantSchema, mut a1: Tstrata_types_ViewId, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut t_0: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_7596ef2f;
let mut r_97: Tstd_Map_3e2222ea;
t_0 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_da988c1c_u(t_0, a0.f_9.clone(), a1);
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_7596ef2f::C0 => {
r_97 = k_std_map_empty_0cbb3f3c();
}
__nm_Tstd_Option_7596ef2f::C1(__f0) => {
let mut v_2: Tstrata_types_ViewDef;
v_2 = __f0;
r_97 = k_strata_substrate_ui_section_shapes_4580cc46_u_o0(v_2, a2, a0);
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

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_o0(mut v_2: Tstrata_types_ViewDef, mut a2: Tstrata_substrate_ui_Narrow, mut a0: Tstrata_types_TenantSchema) -> Tstd_Map_3e2222ea {
let mut t_3: Arc<Vec<Tstd_Tuple2_12d38a66>>;
let mut t_4: Tstd_Map_3e2222ea;
let mut t_5: Tstd_Map_3e2222ea;
let mut t_7: u64;
let mut t_8: u64;
let mut r_97: Tstd_Map_3e2222ea;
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
let mut r_96: Tstd_Map_3e2222ea;
if ((((t_7) >= (t_8)) as u8)) != 0 {
break 'l_L_9;
} else {
}
t_6 = t_3[__nm_ix(t_7)].clone();
t_10 = t_6.f_1.f_0.clone();
t_11 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_10);
if (t_11) != 0 {
r_96 = k_strata_substrate_ui_section_shapes_4580cc46_u_o1(t_6, a0.clone(), t_5, a2.clone());
} else {
r_96 = t_5;
}
t_5 = r_96;
t_7 = (t_7).wrapping_add(1u64);
}
r_97 = t_5;
return r_97;
}

pub fn k_strata_substrate_ui_section_shapes_4580cc46_u_o1(mut t_6: Tstd_Tuple2_12d38a66, mut a0: Tstrata_types_TenantSchema, mut t_5: Tstd_Map_3e2222ea, mut a2: Tstrata_substrate_ui_Narrow) -> Tstd_Map_3e2222ea {
let mut t_12: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_13: Tstrata_types_QueryId;
let mut t_14: Tstd_Option_deb6976a;
let mut r_95: Tstd_Map_3e2222ea;
let mut r_96: Tstd_Map_3e2222ea;
t_12 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_13 = t_6.f_1.f_0.clone();
t_14 = k_std_map_get_44a7418e_u(t_12, a0.f_8.clone(), t_13);
{ let __nm_s = t_14;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_deb6976a::C0 => {
r_95 = t_5;
}
__nm_Tstd_Option_deb6976a::C1(__f0) => {
let mut v_15: Tstrata_types_QueryDef;
let mut x_16: Tstd_Map_3e2222ea;
let mut t_17: Tstd_Option_b8b0810d;
let mut r_25: Tstd_Map_3e2222ea;
let mut x_26: Tstd_Map_3e2222ea;
let mut r_31: Tstd_Map_3e2222ea;
let mut x_32: Tstd_Map_3e2222ea;
let mut t_33: Tstd_Option_cc8dbedf;
let mut r_56: Tstd_Map_3e2222ea;
let mut x_57: Tstd_Map_3e2222ea;
let mut t_58: Tstd_Option_6e9b9f74;
let mut r_81: Tstd_Map_3e2222ea;
let mut x_82: Tstd_Map_3e2222ea;
let mut x_83: Tstrata_types_Json;
let mut t_84: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_85: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_86: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_87: Tstd_Map_3e2222ea;
let mut t_88: Arc<String>;
let mut t_89: u8;
let mut t_90: Tstrata_types_Json;
let mut t_91: Tstd_Map_3e2222ea;
let mut t_92: Arc<String>;
let mut t_93: Tstd_Map_3e2222ea;
let mut t_94: Tstrata_types_Json;
v_15 = __f0;
x_16 = k_strata_substrate_ui_object_shape_e5001e25_u(a0.clone(), v_15.f_1, a2.clone());
t_17 = t_6.f_1.f_5.clone();
{ let __nm_s = t_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_b8b0810d::C0 => {
r_25 = x_16;
}
__nm_Tstd_Option_b8b0810d::C1(__f0) => {
let mut v_18: Tstrata_types_AggregateId;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_types_Json;
let mut t_23: Tstd_Map_3e2222ea;
let mut t_24: Arc<String>;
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
let mut t_28: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_29: Arc<String>;
let mut t_30: Tstrata_types_Json;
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
let mut v_34: Tstd_Map_cca7c101;
let mut t_35: Big;
let mut t_36: Big;
let mut t_37: u8;
let mut r_55: Tstd_Map_3e2222ea;
v_34 = __f0;
t_35 = k_std_map_size_b10a8f13(v_34.clone());
t_36 = Big::S(0i64);
t_37 = __nm_beq(t_35, t_36);
if (t_37) != 0 {
r_55 = x_32;
} else {
let mut t_38: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_39: Arc<String>;
let mut t_40: Arc<Vec<Tstd_Tuple2_5e3756a3>>;
let mut t_41: Tstd_Map_3e2222ea;
let mut t_42: Tstd_Map_3e2222ea;
let mut t_44: u64;
let mut t_45: u64;
let mut t_54: Tstrata_types_Json;
t_38 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_39 = k_strata_substrate_ui_section_shapes_4580cc46_u_k668ea351();
t_40 = k_std_map_entries_9d6fd27b(v_34);
t_41 = k_std_map_empty_0cbb3f3c();
t_42 = t_41;
t_44 = 0u64;
t_45 = (t_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.substrate.ui.section_shapes");
let mut t_43: Tstd_Tuple2_5e3756a3;
let mut t_47: Tstrata_types_QueryId;
let mut t_48: u8;
let mut r_53: Tstd_Map_3e2222ea;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = t_40[__nm_ix(t_44)].clone();
t_47 = t_43.f_1.f_0.clone();
t_48 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_47);
if (t_48) != 0 {
let mut t_49: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_50: Tstrata_types_QueryId;
let mut t_51: Tstrata_types_AggregateId;
let mut t_52: Tstrata_types_Json;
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
let mut v_59: Tstd_Map_55f0dfeb;
let mut t_60: Big;
let mut t_61: Big;
let mut t_62: u8;
let mut r_80: Tstd_Map_3e2222ea;
v_59 = __f0;
t_60 = k_std_map_size_5c380548(v_59.clone());
t_61 = Big::S(0i64);
t_62 = __nm_beq(t_60, t_61);
if (t_62) != 0 {
r_80 = x_57;
} else {
let mut t_63: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_64: Arc<String>;
let mut t_65: Arc<Vec<Tstd_Tuple2_00fe6f7c>>;
let mut t_66: Tstd_Map_3e2222ea;
let mut t_67: Tstd_Map_3e2222ea;
let mut t_69: u64;
let mut t_70: u64;
let mut t_79: Tstrata_types_Json;
t_63 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_64 = k_strata_substrate_ui_section_shapes_4580cc46_u_kead13cd6();
t_65 = k_std_map_entries_45c2102e(v_59);
t_66 = k_std_map_empty_0cbb3f3c();
t_67 = t_66;
t_69 = 0u64;
t_70 = (t_65.len() as u64);
'l_L_71: loop {
__nm_tick("strata.substrate.ui.section_shapes");
let mut t_68: Tstd_Tuple2_00fe6f7c;
let mut t_72: Tstrata_types_QueryId;
let mut t_73: u8;
let mut r_78: Tstd_Map_3e2222ea;
if ((((t_69) >= (t_70)) as u8)) != 0 {
break 'l_L_71;
} else {
}
t_68 = t_65[__nm_ix(t_69)].clone();
t_72 = t_68.f_1.f_0.clone();
t_73 = k_strata_substrate_ui_Narrow_may_query_b9f9e072_u(a2.clone(), t_72);
if (t_73) != 0 {
let mut t_74: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_75: Tstrata_types_QueryId;
let mut t_76: Tstrata_types_AggregateId;
let mut t_77: Tstrata_types_Json;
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
return r_96;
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
r_5 = k_strata_substrate_ui_text_of_b355fb82_k42c15874();
}
}
}
return r_5;
}

fn k_strata_substrate_ui_text_of_b355fb82_k42c15874__nm_init() -> Tstd_Option_ac72a09a {
return Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) };
}

pub fn k_strata_substrate_ui_text_of_b355fb82_k42c15874() -> Tstd_Option_ac72a09a { __nm_konst(16034291494758406948u64, "k_strata_substrate_ui_text_of_b355fb82_k42c15874", k_strata_substrate_ui_text_of_b355fb82_k42c15874__nm_init) }

pub fn k_strata_substrate_ui_type_name_b2d3f04f_u(mut a0: Tstrata_types_FieldType, mut a1: Tstrata_substrate_ui_Narrow) -> Arc<String> {
let mut r_15: Arc<String>;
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
let mut v_0: Tstrata_types_ObjectTypeId;
let mut t_2: u8;
let mut r_6: Arc<String>;
v_0 = __f0;
t_2 = k_strata_substrate_ui_Narrow_may_read_79ce8ebc_u(a1, v_0.clone());
if (t_2) != 0 {
let mut t_3: Arc<String>;
let mut t_4: Arc<String>;
let mut t_5: Arc<String>;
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
let mut v_7: Tstrata_types_FieldType;
let mut t_8: Arc<String>;
let mut t_9: Arc<String>;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_7 = __f0;
t_8 = k_strata_substrate_ui_type_name_b2d3f04f_u_k70fff0e5();
t_9 = k_strata_substrate_ui_type_name_b2d3f04f_u(v_7, a1);
t_10 = __nm_cat(t_8, &*{t_9});
t_11 = k_strata_substrate_ui_type_name_b2d3f04f_u_k9bcd9760();
r_15 = __nm_cat(t_10, &*{t_11});
}
__nm_Tstrata_types_FieldType::C6(__f0, __f1, __f2) => {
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
let mut r_8: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_8 = k_strata_substrate_ui_with_shape_67235d9d_u_k582dad3e();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
v_1 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(v_1)) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_2)) };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0;
r_8 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(v_3)) };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_4: Tstd_Map_3e2222ea;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_6: Arc<String>;
let mut t_7: Tstd_Map_3e2222ea;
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

