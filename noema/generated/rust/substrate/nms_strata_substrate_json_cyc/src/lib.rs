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
use nms_strata_kernel_segments::*;
use nms_strata_kernel_settings::*;
use nms_strata_kernel_state::*;
use nms_strata_kernel_types::*;
use nms_strata_kernel_ui::*;
use nms_strata_substrate_bundle::*;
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
pub fn __nm_zero() -> Self { __nm_c0d5c8910c10c79fb() }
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
pub fn __nm_zero() -> Self { __nm_c0e5e25a44e392996() }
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
pub fn __nm_zero() -> Self { __nm_ca703a342d7d11f44() }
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
pub fn __nm_zero() -> Self { __nm_c483666fb1a47e597() }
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
pub fn __nm_zero() -> Self { __nm_cee5d46d7317ce86b() }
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
pub fn __nm_zero() -> Self { __nm_cbff9f4644b5a3a1b() }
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

pub fn k_std_array_filter_5daa710c_u_k97954dab() -> Arc<Vec<Tstrata_substrate_product_OwnedEntity>> { __NM_KS.with(|k| __nm_kget(&k.k_std_array_filter_5daa710c_u_k97954dab, k_std_array_filter_5daa710c_u_k97954dab__nm_init)) }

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
__nm_fail("std.array.merge", &*{"array: out of bounds"});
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
__nm_fail("std.array.merge", &*{"array: out of bounds"});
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
__nm_fail("std.array.merge", &*{"array: out of bounds"});
} else {
}
t_24 = a2[__nm_ix(((__nm_btos(x_12.clone())) as u64))].clone();
t_25 = (&*(a0.clone()))(t_24);
t_26 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_6.f_0.clone(), Big::S(0i64))) | (__nm_ble(t_26, t_6.f_0.clone())))) != 0 {
__nm_fail("std.array.merge", &*{"array: out of bounds"});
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
__nm_fail("std.array.merge", &*{"array: out of bounds"});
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
__nm_fail("std.array.merge", &*{"array: out of bounds"});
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

pub fn k_std_array_merge_d23d3c2f_u_k20954ebe() -> Tstd_Tuple2_8e050a9b { __NM_KS.with(|k| __nm_kget(&k.k_std_array_merge_d23d3c2f_u_k20954ebe, k_std_array_merge_d23d3c2f_u_k20954ebe__nm_init)) }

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
__nm_fail("std.array.sort", &*{"division by zero"});
} else {
}
x_4 = __nm_bediv(x_0.clone(), t_3);
t_5 = Big::S(0i64);
t_6 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(t_5.clone(), Big::S(0i64))) | (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_6.clone(), t_5.clone())) | (__nm_blt(__nm_bsub(t_6.clone(), t_5.clone()), x_4.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*{"array: out of bounds"});
} else {
}
t_7 = __nm_arr_slice("std.array.sort", a1.clone(), ((__nm_btos(t_5)) as u64), ((__nm_btos(x_4.clone())) as u64));
t_8 = k_std_array_sort_c01fad24_u(a0.clone(), t_7);
t_9 = __nm_bsub(x_0, x_4.clone());
t_10 = __nm_bofu((((a1.len() as u64)) as u128));
if (((__nm_blt(x_4.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), Big::S(0i64))) | (((__nm_blt(t_10.clone(), x_4.clone())) | (__nm_blt(__nm_bsub(t_10.clone(), x_4.clone()), t_9.clone())))))))) != 0 {
__nm_fail("std.array.sort", &*{"array: out of bounds"});
} else {
}
t_11 = __nm_arr_slice("std.array.sort", a1, ((__nm_btos(x_4)) as u64), ((__nm_btos(t_9)) as u64));
t_12 = k_std_array_sort_c01fad24_u(a0.clone(), t_11);
r_13 = k_std_array_merge_d23d3c2f_u(a0, t_8, t_12);
}
return r_13;
}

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

pub fn k_strata_kernel_json_de_invalid_3608cc0f_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstrata_types_Result_8357a778 {
let mut t_0: Arc<String>;
let mut t_1: Arc<String>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
t_0 = k_strata_kernel_json_de_unexpected_c6831017(a0);
t_1 = __nm_cat(__nm_t24f44a60b4bdddb5(), &*{t_0});
t_2 = __nm_cat(t_1, &*{", expected "});
t_3 = __nm_cat(t_2, &*{a1});
return Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(t_3)) };
}

pub fn k_strata_kernel_json_str_array_24b5415f_u(mut a0: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>, mut a1: Arc<Vec<Tstrata_substrate_product_OwnedEntity>>) -> Arc<String> {
let mut t_0: Arc<Vec<Arc<String>>>;
let mut t_1: u64;
let mut t_2: u64;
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
return k_strata_kernel_json_str_join_b483ab00_u(t_0, __nm_t1cbe2c3134e0ac8e(), __nm_tb6de26b1bbd9d889());
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_318929c7 {
let mut t_0: Tstrata_types_Result_bf59562b;
let mut r_4: Tstrata_types_Result_318929c7;
let mut r_68: Tstrata_types_Result_318929c7;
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
r_68 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(v_5)) };
}
__nm_Tstrata_types_Result_318929c7::C1(__f0) => {
let mut r_64: Tstrata_types_Result_318929c7;
let mut r_67: Tstrata_types_Result_318929c7;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_16: Tstd_Option_6287af5a;
let mut x_17: Tstd_Option_6287af5a;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Tstd_Option_3ee93bd4;
let mut r_24: Tstd_Option_583c48b4;
let mut x_25: Tstd_Option_583c48b4;
let mut x_26: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_32: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_33: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_39: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_40: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_41: Tstd_Option_28373926;
let mut t_42: Tstd_Option_28373926;
let mut t_44: u64;
let mut t_45: u64;
let mut r_63: Tstrata_types_Result_318929c7;
v_11 = __f0;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_t4fedd35a5b9918c4());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_16 = __nm_c2664c713c57c4b46();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_14: Tstrata_types_Json;
let mut t_15: Tstrata_types_Result_b458f903;
v_14 = __f0;
t_15 = k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(v_14);
r_16 = Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C1(t_15)) };
}
_ => {
__nm_trap();
}
}
}
x_17 = r_16;
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_std_map_get_a108ffd7_u(t_18, v_11, __nm_t4eb20921f33ca459());
{ let __nm_s = t_19;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_24 = __nm_c65ad18ab9f336134();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_20: Tstrata_types_Json;
let mut t_21: Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>;
let mut t_22: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>;
let mut t_23: Tstrata_types_Result_2a77e3f6;
v_20 = __f0;
t_21 = { (Arc::new(move |_a0: Tstrata_types_ObjectAction| -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering> { k_strata_types_ObjectAction_cmp_198a5e85(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectAction) -> Arc<dyn Fn(Tstrata_types_ObjectAction) -> Tstd_Ordering>>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_3ca6d467 { k_strata_kernel_json_de_types_ObjectAction_cda21969(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_3ca6d467>) };
t_23 = k_strata_kernel_json_de_set_303c93ac_u(t_21, t_22, v_20);
r_24 = Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C1(t_23)) };
}
_ => {
__nm_trap();
}
}
}
x_25 = r_24;
x_26 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d();
{ let __nm_s = x_17.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6287af5a::C0 => {
r_32 = x_26;
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_27: Tstrata_types_Result_b458f903;
let mut r_31: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_27 = __f0.clone();
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
r_31 = x_26;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_29: Arc<String>;
let mut t_30: Tstd_Tuple2_c93ae201;
v_29 = __f0;
t_30 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4fedd35a5b9918c4(), f_1: v_29 };
r_31 = { let mut __t = x_26; let __v = t_30; __nm_push("strata.substrate.json.de.bundle.PermissionSpec", &mut __t, __v); __t };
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
x_33 = r_32;
{ let __nm_s = x_25.clone();
match &*__nm_s.v {
__nm_Tstd_Option_583c48b4::C0 => {
r_39 = x_33;
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_34: Tstrata_types_Result_2a77e3f6;
let mut r_38: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_34 = __f0.clone();
{ let __nm_s = v_34;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
r_38 = x_33;
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_36: Arc<String>;
let mut t_37: Tstd_Tuple2_c93ae201;
v_36 = __f0;
t_37 = Tstd_Tuple2_c93ae201 { f_0: __nm_t4eb20921f33ca459(), f_1: v_36 };
r_38 = { let mut __t = x_33; let __v = t_37; __nm_push("strata.substrate.json.de.bundle.PermissionSpec", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
r_39 = r_38;
}
_ => {
__nm_trap();
}
}
}
x_40 = r_39;
t_41 = __nm_c144fb41293019ffb();
t_42 = t_41;
t_44 = 0u64;
t_45 = (x_40.len() as u64);
'l_L_46: loop {
__nm_tick("strata.substrate.json.de.bundle.PermissionSpec");
let mut t_43: Tstd_Tuple2_c93ae201;
let mut r_50: Tstd_Option_28373926;
if ((((t_44) >= (t_45)) as u8)) != 0 {
break 'l_L_46;
} else {
}
t_43 = x_40[__nm_ix(t_44)].clone();
{ let __nm_s = t_42.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_50 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_43)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_47: Tstd_Tuple2_c93ae201;
let mut t_48: u8;
let mut r_49: Tstd_Option_28373926;
v_47 = __f0.clone();
t_48 = __nm_slt(&*{t_43.f_0.clone()}, &*{v_47.f_0});
if (t_48) != 0 {
r_49 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_43)) };
} else {
r_49 = t_42;
}
r_50 = r_49;
}
_ => {
__nm_trap();
}
}
}
t_42 = r_50;
t_44 = (t_44).wrapping_add(1u64);
}
{ let __nm_s = t_42;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_52: Tstrata_types_Result_b458f903;
let mut r_61: Tstrata_types_Result_318929c7;
{ let __nm_s = x_17;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6287af5a::C0 => {
r_52 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534();
}
__nm_Tstd_Option_6287af5a::C1(__f0) => {
let mut v_51: Tstrata_types_Result_b458f903;
v_51 = __f0;
r_52 = v_51;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_52;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b458f903::C0(__f0) => {
let mut v_53: Tstrata_types_ObjectTypeId;
let mut r_55: Tstrata_types_Result_2a77e3f6;
let mut r_59: Tstrata_types_Result_318929c7;
v_53 = __f0;
{ let __nm_s = x_25;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_583c48b4::C0 => {
r_55 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442();
}
__nm_Tstd_Option_583c48b4::C1(__f0) => {
let mut v_54: Tstrata_types_Result_2a77e3f6;
v_54 = __f0;
r_55 = v_54;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_2a77e3f6::C0(__f0) => {
let mut v_56: Tstd_Set_ce3f58bf;
let mut t_57: Tstrata_substrate_bundle_PermissionSpec;
v_56 = __f0;
t_57 = Tstrata_substrate_bundle_PermissionSpec { v: Arc::new(__nm_Tstrata_substrate_bundle_PermissionSpec::C1(v_53, v_56)) };
r_59 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(t_57)) };
}
__nm_Tstrata_types_Result_2a77e3f6::C1(__f0) => {
let mut v_58: Arc<String>;
v_58 = __f0;
r_59 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_58)) };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_59;
}
__nm_Tstrata_types_Result_b458f903::C1(__f0) => {
let mut v_60: Arc<String>;
v_60 = __f0;
r_61 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_60)) };
}
_ => {
__nm_trap();
}
}
}
r_63 = r_61;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_62: Tstd_Tuple2_c93ae201;
v_62 = __f0;
r_63 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(v_62.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_63;
}
_ => {
r_64 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e();
}
}
}
{ let __nm_s = r_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_318929c7::C0(__f0) => {
let mut v_65: Tstrata_substrate_bundle_PermissionSpec;
v_65 = __f0;
r_67 = Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C0(v_65)) };
}
__nm_Tstrata_types_Result_318929c7::C1(__f0) => {
r_67 = k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231();
}
_ => {
__nm_trap();
}
}
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
return r_68;
}

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442__nm_init() -> Tstrata_types_Result_2a77e3f6 {
return Tstrata_types_Result_2a77e3f6 { v: Arc::new(__nm_Tstrata_types_Result_2a77e3f6::C1(__nm_t99445b6fcd402a7e())) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442() -> Tstrata_types_Result_2a77e3f6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442, k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442__nm_init)) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231__nm_init() -> Tstrata_types_Result_318929c7 {
return Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(__nm_t9ddbd027c1af55ea())) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231() -> Tstrata_types_Result_318929c7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231, k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231__nm_init)) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534__nm_init() -> Tstrata_types_Result_b458f903 {
return Tstrata_types_Result_b458f903 { v: Arc::new(__nm_Tstrata_types_Result_b458f903::C1(__nm_t759c8cc1ed64c3c2())) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534() -> Tstrata_types_Result_b458f903 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534, k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534__nm_init)) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e__nm_init() -> Tstrata_types_Result_318929c7 {
return Tstrata_types_Result_318929c7 { v: Arc::new(__nm_Tstrata_types_Result_318929c7::C1(__nm_t3776096e9733584b())) };
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e() -> Tstrata_types_Result_318929c7 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e, k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e__nm_init)) }

fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d, k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d__nm_init)) }

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954(mut a0: Tstrata_types_Json) -> Tstrata_types_Result_8357a778 {
let mut r_100: Tstrata_types_Result_8357a778;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_3: Arc<Vec<Tstrata_types_Json>>;
v_3 = __f0.clone();
r_100 = k_strata_substrate_json_de_product_Platfor_b8bb0954_o0(v_3);
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
v_33 = __f0.clone();
r_100 = k_strata_substrate_json_de_product_Platfor_b8bb0954_o1(v_33);
}
_ => {
r_100 = k_strata_kernel_json_de_invalid_3608cc0f_u(a0, __nm_t4e3e7c215d40a943());
}
}
}
return r_100;
}

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_t18cd4d7f0a27030e())) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc, k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc__nm_init)) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4__nm_init() -> Tstrata_types_Result_bf59562b {
return Tstrata_types_Result_bf59562b { v: Arc::new(__nm_Tstrata_types_Result_bf59562b::C1(__nm_tce3bd338827d5214())) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4() -> Tstrata_types_Result_bf59562b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4, k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4__nm_init)) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd__nm_init() -> Arc<Vec<Tstd_Tuple2_c93ae201>> {
return Arc::new(Vec::<Tstd_Tuple2_c93ae201>::new());
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd() -> Arc<Vec<Tstd_Tuple2_c93ae201>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd, k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd__nm_init)) }

fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f__nm_init() -> Tstrata_types_Result_d2fe202b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = __nm_ce976b50b3a22bcf2();
return Tstrata_types_Result_d2fe202b { v: Arc::new(__nm_Tstrata_types_Result_d2fe202b::C0(t_0)) };
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f() -> Tstrata_types_Result_d2fe202b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f, k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f__nm_init)) }

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_o0(mut v_3: Arc<Vec<Tstrata_types_Json>>) -> Tstrata_types_Result_8357a778 {
let mut x_4: Big;
let mut t_5: Big;
let mut t_6: u8;
let mut r_10: Tstrata_types_Result_bf59562b;
let mut x_11: Tstrata_types_Result_bf59562b;
let mut r_32: Tstrata_types_Result_8357a778;
let mut r_100: Tstrata_types_Result_8357a778;
x_4 = __nm_bofu((((v_3.len() as u64)) as u128));
t_5 = Big::S(0i64);
t_6 = __nm_blt(t_5, x_4.clone());
if (t_6) != 0 {
let mut t_7: Big;
let mut t_8: Big;
let mut t_9: Tstrata_types_Json;
t_7 = Big::S(0i64);
t_8 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_7.clone(), Big::S(0i64))) | (__nm_ble(t_8, t_7.clone())))) != 0 {
__nm_fail("strata.substrate.json.de.product.PlatformRange", &*{"array: out of bounds"});
} else {
}
t_9 = v_3[__nm_ix(((__nm_btos(t_7)) as u64))].clone();
r_10 = k_strata_kernel_json_de_str_172dcb3a(t_9);
} else {
r_10 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4();
}
x_11 = r_10;
{ let __nm_s = x_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_12: Arc<String>;
let mut t_13: Big;
let mut t_14: u8;
let mut r_19: Tstrata_types_Result_d2fe202b;
let mut x_20: Tstrata_types_Result_d2fe202b;
let mut r_30: Tstrata_types_Result_8357a778;
v_12 = __f0;
t_13 = Big::S(1i64);
t_14 = __nm_blt(t_13, x_4.clone());
if (t_14) != 0 {
let mut t_15: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_16: Big;
let mut t_17: Big;
let mut t_18: Tstrata_types_Json;
t_15 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_16 = Big::S(1i64);
t_17 = __nm_bofu((((v_3.len() as u64)) as u128));
if (((__nm_blt(t_16.clone(), Big::S(0i64))) | (__nm_ble(t_17, t_16.clone())))) != 0 {
__nm_fail("strata.substrate.json.de.product.PlatformRange", &*{"array: out of bounds"});
} else {
}
t_18 = {v_3}[__nm_ix(((__nm_btos(t_16)) as u64))].clone();
r_19 = k_strata_kernel_json_de_option_67999e6b_u(t_15, t_18);
} else {
r_19 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f();
}
x_20 = r_19;
{ let __nm_s = x_20;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_21: Tstd_Option_ac72a09a;
let mut t_22: Big;
let mut t_23: u8;
let mut r_28: Tstrata_types_Result_8357a778;
v_21 = __f0;
t_22 = Big::S(2i64);
t_23 = __nm_blt(t_22, x_4.clone());
if (t_23) != 0 {
let mut t_24: Arc<String>;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
t_24 = __nm_bdec(x_4);
t_25 = __nm_cat(__nm_t48d9220caae0810f(), &*{t_24});
t_26 = __nm_cat(t_25, &*{", expected fewer elements in array"});
r_28 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(t_26)) };
} else {
let mut t_27: Tstrata_substrate_product_PlatformRange;
t_27 = Tstrata_substrate_product_PlatformRange { f_0: v_12, f_1: v_21 };
r_28 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C0(t_27)) };
}
r_30 = r_28;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_29: Arc<String>;
v_29 = __f0;
r_30 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_32;
return r_100;
}

pub fn k_strata_substrate_json_de_product_Platfor_b8bb0954_o1(mut v_33: Tstd_Map_3e2222ea) -> Tstrata_types_Result_8357a778 {
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Tstd_Option_3ee93bd4;
let mut r_38: Tstd_Option_f2e77094;
let mut x_39: Tstd_Option_f2e77094;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_45: Tstd_Option_6afa7963;
let mut x_46: Tstd_Option_6afa7963;
let mut x_47: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_53: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_54: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut r_60: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut x_61: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_62: Arc<Vec<Arc<String>>>;
let mut t_63: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_65: u64;
let mut t_66: u64;
let mut x_76: Arc<Vec<Tstd_Tuple2_c93ae201>>;
let mut t_77: Tstd_Option_28373926;
let mut t_78: Tstd_Option_28373926;
let mut t_80: u64;
let mut t_81: u64;
let mut r_99: Tstrata_types_Result_8357a778;
let mut r_100: Tstrata_types_Result_8357a778;
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_map_get_a108ffd7_u(t_34, v_33.clone(), __nm_tfacfe76ae66cb6ac());
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_38 = __nm_c148df0f59dc6190c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_36: Tstrata_types_Json;
let mut t_37: Tstrata_types_Result_bf59562b;
v_36 = __f0;
t_37 = k_strata_kernel_json_de_str_172dcb3a(v_36);
r_38 = Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C1(t_37)) };
}
_ => {
__nm_trap();
}
}
}
x_39 = r_38;
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_a108ffd7_u(t_40, v_33.clone(), __nm_te89a4cde241e6844());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_45 = __nm_c250640f99e7ba8ed();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_42: Tstrata_types_Json;
let mut t_43: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_44: Tstrata_types_Result_d2fe202b;
v_42 = __f0;
t_43 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_44 = k_strata_kernel_json_de_option_67999e6b_u(t_43, v_42);
r_45 = Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C1(t_44)) };
}
_ => {
__nm_trap();
}
}
}
x_46 = r_45;
x_47 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd();
{ let __nm_s = x_39.clone();
match &*__nm_s.v {
__nm_Tstd_Option_f2e77094::C0 => {
r_53 = x_47;
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_48: Tstrata_types_Result_bf59562b;
let mut r_52: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_48 = __f0.clone();
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
r_52 = x_47;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_50: Arc<String>;
let mut t_51: Tstd_Tuple2_c93ae201;
v_50 = __f0;
t_51 = Tstd_Tuple2_c93ae201 { f_0: __nm_tfacfe76ae66cb6ac(), f_1: v_50 };
r_52 = { let mut __t = x_47; let __v = t_51; __nm_push("strata.substrate.json.de.product.PlatformRange", &mut __t, __v); __t };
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
x_54 = r_53;
{ let __nm_s = x_46.clone();
match &*__nm_s.v {
__nm_Tstd_Option_6afa7963::C0 => {
r_60 = x_54;
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_55: Tstrata_types_Result_d2fe202b;
let mut r_59: Arc<Vec<Tstd_Tuple2_c93ae201>>;
v_55 = __f0.clone();
{ let __nm_s = v_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
r_59 = x_54;
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_57: Arc<String>;
let mut t_58: Tstd_Tuple2_c93ae201;
v_57 = __f0;
t_58 = Tstd_Tuple2_c93ae201 { f_0: __nm_te89a4cde241e6844(), f_1: v_57 };
r_59 = { let mut __t = x_54; let __v = t_58; __nm_push("strata.substrate.json.de.product.PlatformRange", &mut __t, __v); __t };
}
_ => {
__nm_trap();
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
x_61 = r_60;
t_62 = k_std_map_keys_8a6066dc(v_33);
t_63 = x_61;
t_65 = 0u64;
t_66 = (t_62.len() as u64);
'l_L_67: loop {
__nm_tick("strata.substrate.json.de.product.PlatformRange");
let mut t_64: Arc<String>;
let mut t_68: u8;
let mut r_71: u8;
let mut r_75: Arc<Vec<Tstd_Tuple2_c93ae201>>;
if ((((t_65) >= (t_66)) as u8)) != 0 {
break 'l_L_67;
} else {
}
t_64 = t_62[__nm_ix(t_65)].clone();
t_68 = __nm_seq(&*{t_64.clone()}, &*{"below"});
if (t_68) != 0 {
r_71 = 1u8;
} else {
let mut t_69: u8;
let mut r_70: u8;
t_69 = __nm_seq(&*{t_64.clone()}, &*{"min"});
if (t_69) != 0 {
r_70 = 1u8;
} else {
r_70 = 0u8;
}
r_71 = r_70;
}
if (r_71) != 0 {
r_75 = t_63;
} else {
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Tuple2_c93ae201;
t_72 = __nm_cat(__nm_t0767624864fd268a(), &*{t_64.clone()});
t_73 = __nm_cat(t_72, &*{"`, expected `min` or `below`"});
t_74 = Tstd_Tuple2_c93ae201 { f_0: t_64, f_1: t_73 };
r_75 = { let mut __t = t_63; let __v = t_74; __nm_push("strata.substrate.json.de.product.PlatformRange", &mut __t, __v); __t };
}
t_63 = r_75;
t_65 = (t_65).wrapping_add(1u64);
}
x_76 = t_63;
t_77 = __nm_c144fb41293019ffb();
t_78 = t_77;
t_80 = 0u64;
t_81 = (x_76.len() as u64);
'l_L_82: loop {
__nm_tick("strata.substrate.json.de.product.PlatformRange");
let mut t_79: Tstd_Tuple2_c93ae201;
let mut r_86: Tstd_Option_28373926;
if ((((t_80) >= (t_81)) as u8)) != 0 {
break 'l_L_82;
} else {
}
t_79 = x_76[__nm_ix(t_80)].clone();
{ let __nm_s = t_78.clone();
match &*__nm_s.v {
__nm_Tstd_Option_28373926::C0 => {
r_86 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_79)) };
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_83: Tstd_Tuple2_c93ae201;
let mut t_84: u8;
let mut r_85: Tstd_Option_28373926;
v_83 = __f0.clone();
t_84 = __nm_slt(&*{t_79.f_0.clone()}, &*{v_83.f_0});
if (t_84) != 0 {
r_85 = Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C1(t_79)) };
} else {
r_85 = t_78;
}
r_86 = r_85;
}
_ => {
__nm_trap();
}
}
}
t_78 = r_86;
t_80 = (t_80).wrapping_add(1u64);
}
{ let __nm_s = t_78;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_28373926::C0 => {
let mut r_88: Tstrata_types_Result_bf59562b;
let mut r_97: Tstrata_types_Result_8357a778;
{ let __nm_s = x_39;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_f2e77094::C0 => {
r_88 = k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc();
}
__nm_Tstd_Option_f2e77094::C1(__f0) => {
let mut v_87: Tstrata_types_Result_bf59562b;
v_87 = __f0;
r_88 = v_87;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_88;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bf59562b::C0(__f0) => {
let mut v_89: Arc<String>;
let mut r_91: Tstrata_types_Result_d2fe202b;
let mut r_95: Tstrata_types_Result_8357a778;
v_89 = __f0;
{ let __nm_s = x_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_6afa7963::C0 => {
r_91 = k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f();
}
__nm_Tstd_Option_6afa7963::C1(__f0) => {
let mut v_90: Tstrata_types_Result_d2fe202b;
v_90 = __f0;
r_91 = v_90;
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_91;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d2fe202b::C0(__f0) => {
let mut v_92: Tstd_Option_ac72a09a;
let mut t_93: Tstrata_substrate_product_PlatformRange;
v_92 = __f0;
t_93 = Tstrata_substrate_product_PlatformRange { f_0: v_89, f_1: v_92 };
r_95 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C0(t_93)) };
}
__nm_Tstrata_types_Result_d2fe202b::C1(__f0) => {
let mut v_94: Arc<String>;
v_94 = __f0;
r_95 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_94)) };
}
_ => {
__nm_trap();
}
}
}
r_97 = r_95;
}
__nm_Tstrata_types_Result_bf59562b::C1(__f0) => {
let mut v_96: Arc<String>;
v_96 = __f0;
r_97 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_96)) };
}
_ => {
__nm_trap();
}
}
}
r_99 = r_97;
}
__nm_Tstd_Option_28373926::C1(__f0) => {
let mut v_98: Tstd_Tuple2_c93ae201;
v_98 = __f0;
r_99 = Tstrata_types_Result_8357a778 { v: Arc::new(__nm_Tstrata_types_Result_8357a778::C1(v_98.f_1)) };
}
_ => {
__nm_trap();
}
}
}
r_100 = r_99;
return r_100;
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174(mut a0: Tstrata_substrate_product_InstalledRecord) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut x_8: Arc<Vec<Arc<String>>>;
let mut r_12: Arc<Vec<Arc<String>>>;
let mut x_13: Arc<Vec<Arc<String>>>;
let mut t_14: Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>;
let mut t_15: Arc<String>;
let mut t_16: Arc<String>;
let mut x_17: Arc<Vec<Arc<String>>>;
let mut r_22: Arc<Vec<Arc<String>>>;
let mut x_23: Arc<Vec<Arc<String>>>;
x_0 = k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_633b9aef_u(t_1, a0.f_0);
t_3 = __nm_cat(__nm_t1ac4171565cc4e30(), &*{t_2});
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_633b9aef_u(t_5, a0.f_1);
t_7 = __nm_cat(__nm_tb85598ec2d5aab49(), &*{t_6});
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
{ let __nm_s = a0.f_2;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_85a400cc::C0 => {
r_12 = x_8;
}
__nm_Tstd_Option_85a400cc::C1(__f0) => {
let mut v_9: Tstrata_substrate_product_PlatformRange;
let mut t_10: Arc<String>;
let mut t_11: Arc<String>;
v_9 = __f0;
t_10 = k_strata_substrate_json_str_product_Platfo_8e2a1526(v_9);
t_11 = __nm_cat(__nm_t3cac52fb2fecd92e(), &*{t_10});
r_12 = { let mut __t = x_8; let __v = t_11; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_13 = r_12;
t_14 = { (Arc::new(move |_a0: Tstrata_substrate_product_OwnedEntity| -> Arc<String> { k_strata_substrate_json_str_product_OwnedE_54eb1dbb(_a0) }) as Arc<dyn Fn(Tstrata_substrate_product_OwnedEntity) -> Arc<String>>) };
t_15 = k_strata_kernel_json_str_array_24b5415f_u(t_14, a0.f_3);
t_16 = __nm_cat(__nm_t13a33da385fae705(), &*{t_15});
x_17 = { let mut __t = x_13; let __v = t_16; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
{ let __nm_s = a0.f_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_dc91a3d8::C0 => {
r_22 = x_17;
}
__nm_Tstd_Option_dc91a3d8::C1(__f0) => {
let mut v_18: u64;
let mut t_19: Arc<dyn Fn(u64) -> Tstrata_types_Json>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
v_18 = __f0;
t_19 = { (Arc::new(move |_a0: u64| -> Tstrata_types_Json { k_strata_kernel_json_u64_08c95e84(_a0) }) as Arc<dyn Fn(u64) -> Tstrata_types_Json>) };
t_20 = k_strata_kernel_json_str_via_557ae7ec_u(t_19, v_18);
t_21 = __nm_cat(__nm_t890a516885a0e93e(), &*{t_20});
r_22 = { let mut __t = x_17; let __v = t_21; __nm_push("strata.substrate.json.str.product.InstalledRecord", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_23 = r_22;
return k_strata_kernel_json_str_join_b483ab00_u(x_23, __nm_td7e78ef9a5a89079(), __nm_t26b4f4068c15591b());
}

fn k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639, k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639__nm_init)) }

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb(mut a0: Tstrata_substrate_product_OwnedEntity) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Arc<Vec<Arc<String>>>;
let mut t_5: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut x_8: Arc<Vec<Arc<String>>>;
x_0 = k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_633b9aef_u(t_1, a0.f_0);
t_3 = __nm_cat(__nm_ta55b9302ec071120(), &*{t_2});
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.substrate.json.str.product.OwnedEntity", &mut __t, __v); __t };
t_5 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_6 = k_strata_kernel_json_str_via_633b9aef_u(t_5, a0.f_1);
t_7 = __nm_cat(__nm_t5183519a1d341112(), &*{t_6});
x_8 = { let mut __t = x_4; let __v = t_7; __nm_push("strata.substrate.json.str.product.OwnedEntity", &mut __t, __v); __t };
return k_strata_kernel_json_str_join_b483ab00_u(x_8, __nm_td7e78ef9a5a89079(), __nm_t26b4f4068c15591b());
}

fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22, k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22__nm_init)) }

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526(mut a0: Tstrata_substrate_product_PlatformRange) -> Arc<String> {
let mut x_0: Arc<Vec<Arc<String>>>;
let mut t_1: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_2: Arc<String>;
let mut t_3: Arc<String>;
let mut x_4: Arc<Vec<Arc<String>>>;
let mut r_9: Arc<Vec<Arc<String>>>;
let mut x_10: Arc<Vec<Arc<String>>>;
x_0 = k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c();
t_1 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_2 = k_strata_kernel_json_str_via_633b9aef_u(t_1, a0.f_0);
t_3 = __nm_cat(__nm_t6efef83df1a96d20(), &*{t_2});
x_4 = { let mut __t = x_0; let __v = t_3; __nm_push("strata.substrate.json.str.product.PlatformRange", &mut __t, __v); __t };
{ let __nm_s = a0.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_9 = x_4;
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
v_5 = __f0;
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Json { k_strata_kernel_json_str_a5e0b490(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Json>) };
t_7 = k_strata_kernel_json_str_via_633b9aef_u(t_6, v_5);
t_8 = __nm_cat(__nm_t08ec6cc90f8a25a5(), &*{t_7});
r_9 = { let mut __t = x_4; let __v = t_8; __nm_push("strata.substrate.json.str.product.PlatformRange", &mut __t, __v); __t };
}
_ => {
__nm_trap();
}
}
}
x_10 = r_9;
return k_strata_kernel_json_str_join_b483ab00_u(x_10, __nm_td7e78ef9a5a89079(), __nm_t26b4f4068c15591b());
}

fn k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c, k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c__nm_init)) }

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
t_1 = { let mut __t = t_0; let __v = __nm_tc80f08ba1a7ceb71(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_tfa0d368552a7035f(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_t32680c0c293add69(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = __nm_t571dc4b7f47c2daa(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_5 = { let mut __t = t_4; let __v = __nm_t7d4242f5ec06be8f(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_6 = { let mut __t = t_5; let __v = __nm_td92c31757fc1b7eb(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_7 = { let mut __t = t_6; let __v = __nm_t03fc49745f60d1d2(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_8 = { let mut __t = t_7; let __v = __nm_tbe2cec0c4ad55f29(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_9 = { let mut __t = t_8; let __v = __nm_t13f978d51ead2246(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_10 = { let mut __t = t_9; let __v = __nm_tc2dd4539a8ad3e25(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_11 = { let mut __t = t_10; let __v = __nm_t9a89104ceb460bf6(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_12 = { let mut __t = t_11; let __v = __nm_t944418a083a6034f(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_13 = { let mut __t = t_12; let __v = __nm_ta3495f9154a02a09(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_14 = { let mut __t = t_13; let __v = __nm_t17d085916a0e1980(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_15 = { let mut __t = t_14; let __v = __nm_t420eae9aaa1705f3(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_16 = { let mut __t = t_15; let __v = __nm_t0606f5559c571b23(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_17 = { let mut __t = t_16; let __v = __nm_t46c782e85833834c(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_18 = { let mut __t = t_17; let __v = __nm_tfbaf8c2581e5e449(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_19 = { let mut __t = t_18; let __v = __nm_t0c7176dfdb9ddc61(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_20 = { let mut __t = t_19; let __v = __nm_t065b5a90b3b5ea28(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_21 = { let mut __t = t_20; let __v = __nm_t13bd0a601f49e7f4(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
t_22 = { let mut __t = t_21; let __v = __nm_t14dac6a405901262(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
return { let mut __t = t_22; let __v = __nm_tab263ab6d1cbb196(); __nm_push("strata.substrate.product.BUILT_SECTIONS", &mut __t, __v); __t };
}

pub fn k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164, k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164__nm_init)) }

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
t_1 = { let mut __t = t_0; let __v = __nm_tb3567205c278791d(); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
t_2 = { let mut __t = t_1; let __v = __nm_tc56859000121560c(); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
t_3 = { let mut __t = t_2; let __v = __nm_tfa4936d23c093dc8(); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
t_4 = { let mut __t = t_3; let __v = __nm_t34cf85d360ae5d95(); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
return { let mut __t = t_4; let __v = __nm_t7ce1aca9817d26ca(); __nm_push("strata.substrate.product.BUNDLE_MEMBERS", &mut __t, __v); __t };
}

pub fn k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63, k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63__nm_init)) }

pub fn k_strata_substrate_product_BundleError_inv_c219b889(mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_0: Tstrata_substrate_product_BundleErrorKind;
t_0 = __nm_cbff9f4644b5a3a1b();
return Tstrata_substrate_product_BundleError { f_0: t_0, f_1: a0 };
}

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
r_24 = __nm_cee5d46d7317ce86b();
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
r_7 = __nm_c0e5e25a44e392996();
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
r_22 = __nm_c80391f55008301ea();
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
r_26 = __nm_cee5d46d7317ce86b();
}
_ => {
__nm_trap();
}
}
}
return r_26;
}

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
r_15 = __nm_t3776096e9733584b();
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

pub fn k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e() -> Arc<Vec<Tstrata_substrate_product_InstalledRecord>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e, k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e__nm_init)) }

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08(mut a0: Tstrata_substrate_product_InstalledRecord) -> Tstrata_types_Result_d7f4570e {
let mut t_0: Tstrata_types_Result_815ecb07;
let mut t_1: Tstrata_types_Result_815ecb07;
let mut t_3: u64;
let mut t_4: u64;
let mut r_32: Tstrata_types_Result_d7f4570e;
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
let mut r_30: Tstrata_types_Result_d7f4570e;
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
r_19 = __nm_c1b586e014aedd430();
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
r_22 = __nm_cffe6c06d97d8f81a();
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
r_30 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C0(t_23)) };
}
__nm_Tstrata_types_Result_5f6c40d2::C1(__f0) => {
let mut v_24: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_25: Arc<String>;
let mut t_26: Arc<String>;
let mut t_27: Arc<String>;
let mut t_28: Arc<String>;
let mut t_29: Arc<String>;
v_24 = __f0;
t_25 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_26 = __nm_cat(__nm_tdda4e01519e87e79(), &*{t_25});
t_27 = __nm_cat(t_26, &*{": "});
t_28 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_24);
t_29 = __nm_cat(t_27, &*{t_28});
r_30 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C1(t_29)) };
}
_ => {
__nm_trap();
}
}
}
r_32 = r_30;
}
__nm_Tstrata_types_Result_815ecb07::C1(__f0) => {
let mut v_31: Arc<String>;
v_31 = __f0;
r_32 = Tstrata_types_Result_d7f4570e { v: Arc::new(__nm_Tstrata_types_Result_d7f4570e::C1(v_31)) };
}
_ => {
__nm_trap();
}
}
}
return r_32;
}

fn k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa__nm_init() -> Tstrata_types_Result_815ecb07 {
let mut t_0: Arc<Vec<Tstrata_types_EntityRef>>;
t_0 = Arc::new(Vec::<Tstrata_types_EntityRef>::new());
return Tstrata_types_Result_815ecb07 { v: Arc::new(__nm_Tstrata_types_Result_815ecb07::C0(t_0)) };
}

pub fn k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa() -> Tstrata_types_Result_815ecb07 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa, k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa__nm_init)) }

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_0: u8;
let mut r_85: Tstrata_types_Result_fbb5621c;
t_0 = __nm_seq(&*{a0.f_0.clone()}, &*{"object"});
if (t_0) != 0 {
let mut t_1: Tstrata_types_EntityKind;
let mut t_2: Tstrata_types_EntityRef;
t_1 = __nm_cec7ff1a8d9ae5790();
t_2 = Tstrata_types_EntityRef { f_0: t_1, f_1: a0.f_1 };
r_85 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_2)) };
} else {
r_85 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o0(a0);
}
return r_85;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o0(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_3: u8;
let mut r_84: Tstrata_types_Result_fbb5621c;
let mut r_85: Tstrata_types_Result_fbb5621c;
t_3 = __nm_seq(&*{a0.f_0.clone()}, &*{"role"});
if (t_3) != 0 {
let mut t_4: Tstrata_types_EntityKind;
let mut t_5: Tstrata_types_EntityRef;
t_4 = __nm_cd44806a75e8356a1();
t_5 = Tstrata_types_EntityRef { f_0: t_4, f_1: a0.f_1 };
r_84 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_5)) };
} else {
r_84 = k_strata_substrate_product_OwnedEntity_ent_eacc170a_o1(a0);
}
r_85 = r_84;
return r_85;
}

pub fn k_strata_substrate_product_OwnedEntity_ent_eacc170a_o1(mut a0: Tstrata_substrate_product_OwnedEntity) -> Tstrata_types_Result_fbb5621c {
let mut t_6: u8;
let mut r_83: Tstrata_types_Result_fbb5621c;
let mut r_84: Tstrata_types_Result_fbb5621c;
t_6 = __nm_seq(&*{a0.f_0.clone()}, &*{"capability"});
if (t_6) != 0 {
let mut t_7: Tstrata_types_EntityKind;
let mut t_8: Tstrata_types_EntityRef;
t_7 = __nm_c60da956a0efc82e4();
t_8 = Tstrata_types_EntityRef { f_0: t_7, f_1: a0.f_1 };
r_83 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_8)) };
} else {
let mut t_9: u8;
let mut r_82: Tstrata_types_Result_fbb5621c;
t_9 = __nm_seq(&*{a0.f_0.clone()}, &*{"policy"});
if (t_9) != 0 {
let mut t_10: Tstrata_types_EntityKind;
let mut t_11: Tstrata_types_EntityRef;
t_10 = __nm_c34ead392977cd968();
t_11 = Tstrata_types_EntityRef { f_0: t_10, f_1: a0.f_1 };
r_82 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_11)) };
} else {
let mut t_12: u8;
let mut r_81: Tstrata_types_Result_fbb5621c;
t_12 = __nm_seq(&*{a0.f_0.clone()}, &*{"workflow"});
if (t_12) != 0 {
let mut t_13: Tstrata_types_EntityKind;
let mut t_14: Tstrata_types_EntityRef;
t_13 = __nm_c7044886b9af99aef();
t_14 = Tstrata_types_EntityRef { f_0: t_13, f_1: a0.f_1 };
r_81 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_14)) };
} else {
let mut t_15: u8;
let mut r_80: Tstrata_types_Result_fbb5621c;
t_15 = __nm_seq(&*{a0.f_0.clone()}, &*{"query"});
if (t_15) != 0 {
let mut t_16: Tstrata_types_EntityKind;
let mut t_17: Tstrata_types_EntityRef;
t_16 = __nm_c7dc352d990dca6fd();
t_17 = Tstrata_types_EntityRef { f_0: t_16, f_1: a0.f_1 };
r_80 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_17)) };
} else {
let mut t_18: u8;
let mut r_79: Tstrata_types_Result_fbb5621c;
t_18 = __nm_seq(&*{a0.f_0.clone()}, &*{"view"});
if (t_18) != 0 {
let mut t_19: Tstrata_types_EntityKind;
let mut t_20: Tstrata_types_EntityRef;
t_19 = __nm_ccd866dc036cb2e1d();
t_20 = Tstrata_types_EntityRef { f_0: t_19, f_1: a0.f_1 };
r_79 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_20)) };
} else {
let mut t_21: u8;
let mut r_78: Tstrata_types_Result_fbb5621c;
t_21 = __nm_seq(&*{a0.f_0.clone()}, &*{"segment"});
if (t_21) != 0 {
let mut t_22: Tstrata_types_EntityKind;
let mut t_23: Tstrata_types_EntityRef;
t_22 = __nm_c397f335f1a7a551e();
t_23 = Tstrata_types_EntityRef { f_0: t_22, f_1: a0.f_1 };
r_78 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_23)) };
} else {
let mut t_24: u8;
let mut r_77: Tstrata_types_Result_fbb5621c;
t_24 = __nm_seq(&*{a0.f_0.clone()}, &*{"setting"});
if (t_24) != 0 {
let mut t_25: Tstrata_types_EntityKind;
let mut t_26: Tstrata_types_EntityRef;
t_25 = __nm_c2e9adcd428e6089b();
t_26 = Tstrata_types_EntityRef { f_0: t_25, f_1: a0.f_1 };
r_77 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_26)) };
} else {
let mut t_27: u8;
let mut r_76: Tstrata_types_Result_fbb5621c;
t_27 = __nm_seq(&*{a0.f_0.clone()}, &*{"ledger-unit"});
if (t_27) != 0 {
let mut t_28: Tstrata_types_EntityKind;
let mut t_29: Tstrata_types_EntityRef;
t_28 = __nm_c9d6c4659507f6044();
t_29 = Tstrata_types_EntityRef { f_0: t_28, f_1: a0.f_1 };
r_76 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_29)) };
} else {
let mut t_30: u8;
let mut r_75: Tstrata_types_Result_fbb5621c;
t_30 = __nm_seq(&*{a0.f_0.clone()}, &*{"ledger-pool"});
if (t_30) != 0 {
let mut t_31: Tstrata_types_EntityKind;
let mut t_32: Tstrata_types_EntityRef;
t_31 = __nm_cdfb4a3cb4c6e7ac1();
t_32 = Tstrata_types_EntityRef { f_0: t_31, f_1: a0.f_1 };
r_75 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_32)) };
} else {
let mut t_33: u8;
let mut r_74: Tstrata_types_Result_fbb5621c;
t_33 = __nm_seq(&*{a0.f_0.clone()}, &*{"ledger-limit"});
if (t_33) != 0 {
let mut t_34: Tstrata_types_EntityKind;
let mut t_35: Tstrata_types_EntityRef;
t_34 = __nm_cfda856dc71d0f431();
t_35 = Tstrata_types_EntityRef { f_0: t_34, f_1: a0.f_1 };
r_74 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_35)) };
} else {
let mut t_36: u8;
let mut r_73: Tstrata_types_Result_fbb5621c;
t_36 = __nm_seq(&*{a0.f_0.clone()}, &*{"mail-template"});
if (t_36) != 0 {
let mut t_37: Tstrata_types_EntityKind;
let mut t_38: Tstrata_types_EntityRef;
t_37 = __nm_caaeb858ea7b6a696();
t_38 = Tstrata_types_EntityRef { f_0: t_37, f_1: a0.f_1 };
r_73 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_38)) };
} else {
let mut t_39: u8;
let mut r_72: Tstrata_types_Result_fbb5621c;
t_39 = __nm_seq(&*{a0.f_0.clone()}, &*{"notice-template"});
if (t_39) != 0 {
let mut t_40: Tstrata_types_EntityKind;
let mut t_41: Tstrata_types_EntityRef;
t_40 = __nm_c59bf7628cedb6ed0();
t_41 = Tstrata_types_EntityRef { f_0: t_40, f_1: a0.f_1 };
r_72 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_41)) };
} else {
let mut t_42: u8;
let mut r_71: Tstrata_types_Result_fbb5621c;
t_42 = __nm_seq(&*{a0.f_0.clone()}, &*{"token"});
if (t_42) != 0 {
let mut t_43: Tstrata_types_EntityKind;
let mut t_44: Tstrata_types_EntityRef;
t_43 = __nm_cd3cb96dd71011a2a();
t_44 = Tstrata_types_EntityRef { f_0: t_43, f_1: a0.f_1 };
r_71 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_44)) };
} else {
let mut t_45: u8;
let mut r_70: Tstrata_types_Result_fbb5621c;
t_45 = __nm_seq(&*{a0.f_0.clone()}, &*{"trigger"});
if (t_45) != 0 {
let mut t_46: Tstrata_types_EntityKind;
let mut t_47: Tstrata_types_EntityRef;
t_46 = __nm_cfc67136ca0b3421b();
t_47 = Tstrata_types_EntityRef { f_0: t_46, f_1: a0.f_1 };
r_70 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_47)) };
} else {
let mut t_48: u8;
let mut r_69: Tstrata_types_Result_fbb5621c;
t_48 = __nm_seq(&*{a0.f_0.clone()}, &*{"automation"});
if (t_48) != 0 {
let mut t_49: Tstrata_types_EntityKind;
let mut t_50: Tstrata_types_EntityRef;
t_49 = __nm_c1b7b0a112be7b460();
t_50 = Tstrata_types_EntityRef { f_0: t_49, f_1: a0.f_1 };
r_69 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_50)) };
} else {
let mut t_51: u8;
let mut r_68: Tstrata_types_Result_fbb5621c;
t_51 = __nm_seq(&*{a0.f_0.clone()}, &*{"operation"});
if (t_51) != 0 {
let mut t_52: Tstrata_types_EntityKind;
let mut t_53: Tstrata_types_EntityRef;
t_52 = __nm_c887a2637f52247d8();
t_53 = Tstrata_types_EntityRef { f_0: t_52, f_1: a0.f_1 };
r_68 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_53)) };
} else {
let mut t_54: u8;
let mut r_67: Tstrata_types_Result_fbb5621c;
t_54 = __nm_seq(&*{a0.f_0.clone()}, &*{"ui-element"});
if (t_54) != 0 {
let mut t_55: Tstrata_types_EntityKind;
let mut t_56: Tstrata_types_EntityRef;
t_55 = __nm_c9ab3405b037f5aee();
t_56 = Tstrata_types_EntityRef { f_0: t_55, f_1: a0.f_1 };
r_67 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_56)) };
} else {
let mut t_57: u8;
let mut r_66: Tstrata_types_Result_fbb5621c;
t_57 = __nm_seq(&*{a0.f_0.clone()}, &*{"hold-rule"});
if (t_57) != 0 {
let mut t_58: Tstrata_types_EntityKind;
let mut t_59: Tstrata_types_EntityRef;
t_58 = __nm_ca54f9460455cb027();
t_59 = Tstrata_types_EntityRef { f_0: t_58, f_1: a0.f_1 };
r_66 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_59)) };
} else {
let mut t_60: u8;
let mut r_65: Tstrata_types_Result_fbb5621c;
t_60 = __nm_seq(&*{a0.f_0.clone()}, &*{"separation"});
if (t_60) != 0 {
let mut t_61: Tstrata_types_EntityKind;
let mut t_62: Tstrata_types_EntityRef;
t_61 = __nm_c46d2489927bca85c();
t_62 = Tstrata_types_EntityRef { f_0: t_61, f_1: a0.f_1 };
r_65 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C0(t_62)) };
} else {
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
t_63 = k_strata_kernel_debug_str_366768f8(a0.f_0);
t_64 = __nm_cat(t_63, &*{" is not a kind of entity"});
r_65 = Tstrata_types_Result_fbb5621c { v: Arc::new(__nm_Tstrata_types_Result_fbb5621c::C1(t_64)) };
}
r_66 = r_65;
}
r_67 = r_66;
}
r_68 = r_67;
}
r_69 = r_68;
}
r_70 = r_69;
}
r_71 = r_70;
}
r_72 = r_71;
}
r_73 = r_72;
}
r_74 = r_73;
}
r_75 = r_74;
}
r_76 = r_75;
}
r_77 = r_76;
}
r_78 = r_77;
}
r_79 = r_78;
}
r_80 = r_79;
}
r_81 = r_80;
}
r_82 = r_81;
}
r_83 = r_82;
}
r_84 = r_83;
return r_84;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488(mut a0: Arc<String>) -> Tstrata_types_Result_060ccec5 {
let mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_3: Tstrata_types_Result_9fb7268b;
let mut r_411: Tstrata_types_Result_060ccec5;
x_2 = { (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_ProductBundle_f_3efa7488_l_0(_a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_3 = k_strata_kernel_json_from_str_23ac16b2(a0);
{ let __nm_s = t_3;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9fb7268b::C0(__f0) => {
let mut v_4: Tstrata_types_Json;
v_4 = __f0;
r_411 = k_strata_substrate_product_ProductBundle_f_3efa7488_o0(v_4, x_2);
}
__nm_Tstrata_types_Result_9fb7268b::C1(__f0) => {
let mut v_409: Arc<String>;
let mut t_410: Tstrata_substrate_product_BundleError;
v_409 = __f0;
t_410 = (&*(x_2))(v_409);
r_411 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_410)) };
}
_ => {
__nm_trap();
}
}
}
return r_411;
}

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9__nm_init() -> Tstrata_types_Result_eac5af0b {
let mut t_0: Tstd_Option_ac72a09a;
t_0 = __nm_ce976b50b3a22bcf2();
return Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C0(t_0)) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9() -> Tstrata_types_Result_eac5af0b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9, k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9__nm_init)) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7, k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7__nm_init)) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c__nm_init() -> Tstrata_types_Result_48c63e4b {
let mut t_0: Tstd_Option_85a400cc;
t_0 = __nm_c0e5e25a44e392996();
return Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C0(t_0)) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c() -> Tstrata_types_Result_48c63e4b { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c, k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c__nm_init)) }

fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3__nm_init() -> Arc<Vec<Tstrata_substrate_product_Unbuilt>> {
return Arc::new(Vec::<Tstrata_substrate_product_Unbuilt>::new());
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3() -> Arc<Vec<Tstrata_substrate_product_Unbuilt>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3, k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3__nm_init)) }

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_0(mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_1: Arc<String>;
t_1 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_1);
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_15(mut cp_17: Tstd_Map_3e2222ea, mut cp_19: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut a0: Arc<String>) -> Tstrata_types_Result_9304903a {
let mut t_16: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_18: Tstd_Option_3ee93bd4;
let mut r_43: Tstrata_types_Result_9304903a;
t_16 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_18 = k_std_map_get_a108ffd7_u(t_16, cp_17, a0.clone());
{ let __nm_s = t_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_20: Arc<String>;
let mut t_21: Tstrata_substrate_product_BundleError;
t_20 = __nm_cat(a0, &*{" must be a non-empty string"});
t_21 = (&*(cp_19))(t_20);
r_43 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C1(t_21)) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_22: Tstrata_types_Json;
let mut r_42: Tstrata_types_Result_9304903a;
v_22 = __f0;
{ let __nm_s = v_22;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_31: Arc<String>;
let mut t_32: u8;
let mut r_35: Tstrata_types_Result_9304903a;
v_31 = __f0;
t_32 = __nm_seq(&*{v_31.clone()}, &*{""});
if (t_32) != 0 {
let mut t_33: Arc<String>;
let mut t_34: Tstrata_substrate_product_BundleError;
t_33 = __nm_cat(a0, &*{" must be a non-empty string"});
t_34 = (&*(cp_19))(t_33);
r_35 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C1(t_34)) };
} else {
r_35 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C0(v_31)) };
}
r_42 = r_35;
}
_ => {
let mut t_23: Arc<String>;
let mut t_24: Tstrata_substrate_product_BundleError;
t_23 = __nm_cat(a0, &*{" must be a non-empty string"});
t_24 = (&*(cp_19))(t_23);
r_42 = Tstrata_types_Result_9304903a { v: Arc::new(__nm_Tstrata_types_Result_9304903a::C1(t_24)) };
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

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_156(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_157(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_157(mut cp_159: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_158: Tstrata_types_Result_6525f067;
t_158 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_158, f_1: cp_159 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_180(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_181(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_181(mut cp_183: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_182: Tstrata_types_Result_6525f067;
t_182 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_182, f_1: cp_183 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_194(mut a0: Tstrata_types_TemplateId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_197(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_198(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_198(mut cp_200: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_199: Tstrata_types_Result_6525f067;
t_199 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_199, f_1: cp_200 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_202(mut a0: Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_207(mut a0: Tstrata_types_TemplateId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_210(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_211(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_211(mut cp_213: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_212: Tstrata_types_Result_6525f067;
t_212 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_212, f_1: cp_213 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_215(mut a0: Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_220(mut a0: Arc<String>) -> Arc<String> {
return a0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_223(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_224(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_224(mut cp_226: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_225: Tstrata_types_Result_6525f067;
t_225 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_225, f_1: cp_226 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_228(mut a0: Tstrata_types_TokenDecl) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_235(mut a0: Tstrata_types_HoldRuleId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_239(mut a0: Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_244(mut a0: Tstrata_types_SeparationId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_247(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_248(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_248(mut cp_250: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_249: Tstrata_types_Result_6525f067;
t_249 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_249, f_1: cp_250 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_252(mut a0: Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId {
return a0.f_0;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_273(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_274(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_274(mut cp_275: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_309: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_275.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_285: Tstd_Map_3e2222ea;
let mut t_286: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_287: Tstd_Option_3ee93bd4;
let mut r_308: Tstd_Tuple2_df67bd7f;
v_285 = __f0.clone();
t_286 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_287 = k_std_map_get_a108ffd7_u(t_286, v_285, __nm_t7377f77db2032719());
{ let __nm_s = t_287;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_288: Tstrata_types_Result_6525f067;
t_288 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_308 = Tstd_Tuple2_df67bd7f { f_0: t_288, f_1: cp_275 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_289: Tstrata_types_Json;
let mut r_307: Tstd_Tuple2_df67bd7f;
v_289 = __f0;
{ let __nm_s = v_289;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_295: Arc<String>;
let mut t_296: Tstrata_types_Result_51e0da99;
let mut r_302: Tstd_Tuple2_df67bd7f;
v_295 = __f0;
t_296 = k_strata_kernel_model_core_tenant_rule_lan_54a29b73(v_295);
{ let __nm_s = t_296;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_51e0da99::C0(__f0) => {
let mut t_298: Tstrata_types_Result_6525f067;
t_298 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_302 = Tstd_Tuple2_df67bd7f { f_0: t_298, f_1: cp_275 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_299: Arc<String>;
let mut t_300: Arc<String>;
let mut t_301: Tstrata_types_Result_6525f067;
v_299 = __f0;
t_300 = __nm_cat(__nm_t6a587334aaa6e9f6(), &*{v_299});
t_301 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_300)) };
r_302 = Tstd_Tuple2_df67bd7f { f_0: t_301, f_1: cp_275 };
}
_ => {
__nm_trap();
}
}
}
r_307 = r_302;
}
_ => {
let mut t_290: Tstrata_types_Result_6525f067;
t_290 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_307 = Tstd_Tuple2_df67bd7f { f_0: t_290, f_1: cp_275 };
}
}
}
r_308 = r_307;
}
_ => {
__nm_trap();
}
}
}
r_309 = r_308;
}
_ => {
let mut t_276: Tstrata_types_Result_6525f067;
t_276 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
r_309 = Tstd_Tuple2_df67bd7f { f_0: t_276, f_1: cp_275 };
}
}
}
return r_309;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_318(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_ProductBundle_f_3efa7488_l_319(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_l_319(mut cp_321: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_320: Tstrata_types_Result_6525f067;
t_320 = k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7();
return Tstd_Tuple2_df67bd7f { f_0: t_320, f_1: cp_321 };
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o0(mut v_4: Tstrata_types_Json, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut r_408: Tstrata_types_Result_060ccec5;
let mut r_411: Tstrata_types_Result_060ccec5;
{ let __nm_s = v_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_14: Tstd_Map_3e2222ea;
v_14 = __f0;
r_408 = k_strata_substrate_product_ProductBundle_f_3efa7488_o1(v_14, x_2);
}
_ => {
let mut t_5: Tstrata_substrate_product_BundleError;
t_5 = (&*(x_2))(__nm_t25af556c88c046c3());
r_408 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_5)) };
}
}
}
r_411 = r_408;
return r_411;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o1(mut v_14: Tstd_Map_3e2222ea, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut x_44: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>;
let mut t_45: Arc<Vec<Arc<String>>>;
let mut t_46: Tstd_Option_ac72a09a;
let mut t_47: Tstd_Option_ac72a09a;
let mut t_49: u64;
let mut t_50: u64;
let mut r_407: Tstrata_types_Result_060ccec5;
let mut r_408: Tstrata_types_Result_060ccec5;
x_44 = { let __c0 = v_14.clone(); let __c1 = x_2.clone(); (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_9304903a { k_strata_substrate_product_ProductBundle_f_3efa7488_l_15(__c0.clone(), __c1.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>) };
t_45 = k_std_map_keys_8a6066dc(v_14.clone());
t_46 = __nm_ce976b50b3a22bcf2();
t_47 = t_46;
t_49 = 0u64;
t_50 = (t_45.len() as u64);
'l_L_51: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_48: Arc<String>;
let mut r_61: Tstd_Option_ac72a09a;
if ((((t_49) >= (t_50)) as u8)) != 0 {
break 'l_L_51;
} else {
}
t_48 = t_45[__nm_ix(t_49)].clone();
{ let __nm_s = t_47.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_61 = k_strata_substrate_product_ProductBundle_f_3efa7488_o2(t_48, t_47);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_61 = t_47;
}
_ => {
__nm_trap();
}
}
}
t_47 = r_61;
t_49 = (t_49).wrapping_add(1u64);
}
{ let __nm_s = t_47;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_407 = k_strata_substrate_product_ProductBundle_f_3efa7488_o3(x_44, v_14, x_2);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_388: Arc<String>;
v_388 = __f0;
r_407 = k_strata_substrate_product_ProductBundle_f_3efa7488_o22(v_388, x_2);
}
_ => {
__nm_trap();
}
}
}
r_408 = r_407;
return r_408;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o10(mut v_119: Tstrata_types_Json, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut r_378: Tstrata_types_Result_060ccec5;
let mut r_379: Tstrata_types_Result_060ccec5;
{ let __nm_s = v_119;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_129: Tstd_Map_3e2222ea;
v_129 = __f0;
r_378 = k_strata_substrate_product_ProductBundle_f_3efa7488_o11(v_129, v_63, v_65, v_94, v_113, x_2);
}
_ => {
let mut t_120: Tstrata_substrate_product_BundleError;
t_120 = (&*(x_2))(__nm_t85f01e661e521fdb());
r_378 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_120)) };
}
}
}
r_379 = r_378;
return r_379;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o11(mut v_129: Tstd_Map_3e2222ea, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_130: Arc<Vec<Arc<String>>>;
let mut t_131: Tstd_Option_ac72a09a;
let mut t_132: Tstd_Option_ac72a09a;
let mut t_134: u64;
let mut t_135: u64;
let mut r_377: Tstrata_types_Result_060ccec5;
let mut r_378: Tstrata_types_Result_060ccec5;
t_130 = k_std_map_keys_8a6066dc(v_129.clone());
t_131 = __nm_ce976b50b3a22bcf2();
t_132 = t_131;
t_134 = 0u64;
t_135 = (t_130.len() as u64);
'l_L_136: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_133: Arc<String>;
let mut r_146: Tstd_Option_ac72a09a;
if ((((t_134) >= (t_135)) as u8)) != 0 {
break 'l_L_136;
} else {
}
t_133 = t_130[__nm_ix(t_134)].clone();
{ let __nm_s = t_132.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_146 = k_strata_substrate_product_ProductBundle_f_3efa7488_o12(t_133, t_132);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
r_146 = t_132;
}
_ => {
__nm_trap();
}
}
}
t_132 = r_146;
t_134 = (t_134).wrapping_add(1u64);
}
{ let __nm_s = t_132;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_377 = k_strata_substrate_product_ProductBundle_f_3efa7488_o13(v_129, v_63, v_65, v_94, v_113, x_2);
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_372: Arc<String>;
let mut t_373: Arc<String>;
let mut t_374: Arc<String>;
let mut t_375: Arc<String>;
let mut t_376: Tstrata_substrate_product_BundleError;
v_372 = __f0;
t_373 = k_strata_kernel_debug_str_366768f8(v_372);
t_374 = __nm_cat(__nm_t4f96131b72f4ed6b(), &*{t_373});
t_375 = __nm_cat(t_374, &*{", which is not a section of a bundle"});
t_376 = (&*(x_2))(t_375);
r_377 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_376)) };
}
_ => {
__nm_trap();
}
}
}
r_378 = r_377;
return r_378;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o12(mut t_133: Arc<String>, mut t_132: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_137: Arc<Vec<Arc<String>>>;
let mut t_138: u8;
let mut t_140: u64;
let mut t_141: u64;
let mut r_144: Tstd_Option_ac72a09a;
let mut r_146: Tstd_Option_ac72a09a;
t_137 = k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89(0u8);
t_138 = 0u8;
t_140 = 0u64;
t_141 = (t_137.len() as u64);
'l_L_142: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_139: Arc<String>;
let mut t_143: u8;
if ((((t_140) >= (t_141)) as u8)) != 0 {
break 'l_L_142;
} else {
}
t_139 = t_137[__nm_ix(t_140)].clone();
t_143 = __nm_seq(&*{t_139}, &*{t_133.clone()});
t_138 = ((t_138) | (t_143));
t_140 = (t_140).wrapping_add(1u64);
}
if (t_138) != 0 {
r_144 = t_132;
} else {
r_144 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_133)) };
}
r_146 = r_144;
return r_146;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o13(mut v_129: Tstd_Map_3e2222ea, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_147: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b458f903>;
let mut t_148: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>;
let mut t_149: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>;
let mut t_150: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_151: Tstd_Tuple2_9db3c99f;
let mut r_371: Tstrata_types_Result_060ccec5;
let mut r_377: Tstrata_types_Result_060ccec5;
t_147 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b458f903 { k_strata_kernel_json_de_types_ObjectTypeId_8f337c83(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b458f903>) };
t_148 = { (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering> { k_strata_types_ObjectTypeId_cmp_311ec8bc(_a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>) };
t_149 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_e536e12a { k_strata_kernel_json_de_types_ObjectTypeDe_ec30cca2(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>) };
t_150 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__6b3d4d6b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_151 = k_strata_substrate_product_parse_map_ae7dd33d_u(t_147, t_148, t_149, v_129, __nm_tc80f08ba1a7ceb71(), t_150);
{ let __nm_s = t_151.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6816c1b3::C0(__f0) => {
let mut v_152: Tstd_Map_8000f1a8;
v_152 = __f0.clone();
r_371 = k_strata_substrate_product_ProductBundle_f_3efa7488_o14(t_151, v_63, v_65, v_94, v_113, v_152, x_2);
}
__nm_Tstrata_types_Result_6816c1b3::C1(__f0) => {
let mut v_370: Tstrata_substrate_product_BundleError;
v_370 = __f0.clone();
r_371 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_370)) };
}
_ => {
__nm_trap();
}
}
}
r_377 = r_371;
return r_377;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o14(mut t_151: Tstd_Tuple2_9db3c99f, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_153: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>;
let mut t_154: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_155: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>;
let mut t_160: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_161: Tstd_Tuple2_33874c05;
let mut r_369: Tstrata_types_Result_060ccec5;
let mut r_371: Tstrata_types_Result_060ccec5;
t_153 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_165047e6 { k_strata_kernel_json_de_types_RoleId_69fd356f(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>) };
t_154 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_155 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_02d8adfa { k_strata_kernel_json_de_types_RoleDef_278fae36(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>) };
t_160 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_156(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_161 = k_strata_substrate_product_parse_map_00411a99_u(t_153, t_154, t_155, t_151.f_1, __nm_tfa0d368552a7035f(), t_160);
{ let __nm_s = t_161.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_64a2a18d::C0(__f0) => {
let mut v_162: Tstd_Map_d57eb5a3;
v_162 = __f0.clone();
r_369 = k_strata_substrate_product_ProductBundle_f_3efa7488_o15(t_161, v_162, v_63, v_65, v_94, v_113, v_152, x_2);
}
__nm_Tstrata_types_Result_64a2a18d::C1(__f0) => {
let mut v_368: Tstrata_substrate_product_BundleError;
v_368 = __f0.clone();
r_369 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_368)) };
}
_ => {
__nm_trap();
}
}
}
r_371 = r_369;
return r_371;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o15(mut t_161: Tstd_Tuple2_33874c05, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_163: Tstd_Tuple2_93285e6e;
let mut r_367: Tstrata_types_Result_060ccec5;
let mut r_369: Tstrata_types_Result_060ccec5;
t_163 = k_strata_substrate_product_parse_role_perm_4996b9de(t_161.f_1);
{ let __nm_s = t_163.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_d629980e::C0(__f0) => {
let mut v_164: Tstd_Map_31574068;
v_164 = __f0.clone();
r_367 = k_strata_substrate_product_ProductBundle_f_3efa7488_o16(t_163, v_164, v_162, v_63, v_65, v_94, v_113, v_152, x_2);
}
__nm_Tstrata_types_Result_d629980e::C1(__f0) => {
let mut v_366: Tstrata_substrate_product_BundleError;
v_366 = __f0.clone();
r_367 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_366)) };
}
_ => {
__nm_trap();
}
}
}
r_369 = r_367;
return r_369;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o16(mut t_163: Tstd_Tuple2_93285e6e, mut v_164: Tstd_Map_31574068, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_165: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5d158359>;
let mut t_166: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>;
let mut t_167: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>;
let mut t_168: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_169: Tstd_Tuple2_6c0f117f;
let mut r_365: Tstrata_types_Result_060ccec5;
let mut r_367: Tstrata_types_Result_060ccec5;
t_165 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5d158359 { k_strata_kernel_json_de_types_PolicyId_b286ac58(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5d158359>) };
t_166 = { (Arc::new(move |_a0: Tstrata_types_PolicyId| -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering> { k_strata_types_PolicyId_cmp_5090e73e(_a0) }) as Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>) };
t_167 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cb6346e9 { k_strata_kernel_json_de_types_PolicyDef_e5ff0bfd(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>) };
t_168 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__ad0ccc06(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_169 = k_strata_substrate_product_parse_map_7a6d4389_u(t_165, t_166, t_167, t_163.f_1, __nm_t571dc4b7f47c2daa(), t_168);
{ let __nm_s = t_169.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8686fe9c::C0(__f0) => {
let mut v_170: Tstd_Map_c09b7cca;
v_170 = __f0.clone();
r_365 = k_strata_substrate_product_ProductBundle_f_3efa7488_o17(t_169, v_164, v_162, v_63, v_65, v_94, v_113, v_152, v_170, x_2);
}
__nm_Tstrata_types_Result_8686fe9c::C1(__f0) => {
let mut v_364: Tstrata_substrate_product_BundleError;
v_364 = __f0.clone();
r_365 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_364)) };
}
_ => {
__nm_trap();
}
}
}
r_367 = r_365;
return r_367;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o17(mut t_169: Tstd_Tuple2_6c0f117f, mut v_164: Tstd_Map_31574068, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut v_170: Tstd_Map_c09b7cca, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_171: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1a60211b>;
let mut t_172: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>;
let mut t_173: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>;
let mut t_174: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_175: Tstd_Tuple2_f348a204;
let mut r_363: Tstrata_types_Result_060ccec5;
let mut r_365: Tstrata_types_Result_060ccec5;
t_171 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_1a60211b { k_strata_kernel_json_de_types_QueryId_d198f5ba(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1a60211b>) };
t_172 = { (Arc::new(move |_a0: Tstrata_types_QueryId| -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering> { k_strata_types_QueryId_cmp_af888ddf(_a0) }) as Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>) };
t_173 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ff7d1914 { k_strata_kernel_json_de_types_QueryDef_263b3b8e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>) };
t_174 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__a0398e8e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_175 = k_strata_substrate_product_parse_map_b93eaa0e_u(t_171, t_172, t_173, t_169.f_1, __nm_t7d4242f5ec06be8f(), t_174);
{ let __nm_s = t_175.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_fa2f71ab::C0(__f0) => {
let mut v_176: Tstd_Map_83000ed9;
v_176 = __f0.clone();
r_363 = k_strata_substrate_product_ProductBundle_f_3efa7488_o18(t_175, v_164, v_162, v_63, v_65, v_94, v_113, v_152, v_170, v_176, x_2);
}
__nm_Tstrata_types_Result_fa2f71ab::C1(__f0) => {
let mut v_362: Tstrata_substrate_product_BundleError;
v_362 = __f0.clone();
r_363 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_362)) };
}
_ => {
__nm_trap();
}
}
}
r_365 = r_363;
return r_365;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o18(mut t_175: Tstd_Tuple2_f348a204, mut v_164: Tstd_Map_31574068, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut v_170: Tstd_Map_c09b7cca, mut v_176: Tstd_Map_83000ed9, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_177: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8e211b41>;
let mut t_178: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>;
let mut t_179: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>;
let mut t_184: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_185: Tstd_Tuple2_0b505f21;
let mut r_361: Tstrata_types_Result_060ccec5;
let mut r_363: Tstrata_types_Result_060ccec5;
t_177 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_8e211b41 { k_strata_kernel_json_de_types_ViewId_13e3fb26(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8e211b41>) };
t_178 = { (Arc::new(move |_a0: Tstrata_types_ViewId| -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering> { k_strata_types_ViewId_cmp_1ee8baad(_a0) }) as Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>) };
t_179 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_cc5ebdc6 { k_strata_kernel_json_de_types_ViewDef_57ac0040(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>) };
t_184 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_180(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_185 = k_strata_substrate_product_parse_map_1fe2ec6a_u(t_177, t_178, t_179, t_175.f_1, __nm_td92c31757fc1b7eb(), t_184);
{ let __nm_s = t_185.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1af50578::C0(__f0) => {
let mut v_186: Tstd_Map_2cf67cf9;
v_186 = __f0.clone();
r_361 = k_strata_substrate_product_ProductBundle_f_3efa7488_o19(t_185, v_164, v_162, v_63, v_65, v_94, v_113, v_152, v_170, v_176, v_186, x_2);
}
__nm_Tstrata_types_Result_1af50578::C1(__f0) => {
let mut v_360: Tstrata_substrate_product_BundleError;
v_360 = __f0.clone();
r_361 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_360)) };
}
_ => {
__nm_trap();
}
}
}
r_363 = r_361;
return r_363;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o19(mut t_185: Tstd_Tuple2_0b505f21, mut v_164: Tstd_Map_31574068, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut v_170: Tstd_Map_c09b7cca, mut v_176: Tstd_Map_83000ed9, mut v_186: Tstd_Map_2cf67cf9, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_187: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>;
let mut t_188: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_189: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>;
let mut t_190: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_191: Tstd_Tuple2_8b11824a;
let mut r_359: Tstrata_types_Result_060ccec5;
let mut r_361: Tstrata_types_Result_060ccec5;
t_187 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_d86628b4 { k_strata_kernel_json_de_types_WorkflowId_4cd8060c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>) };
t_188 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_189 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6d293c10 { k_strata_kernel_json_de_types_WorkflowDef_60dd6810(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>) };
t_190 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__5201220b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_191 = k_strata_substrate_product_parse_map_12b0c934_u(t_187, t_188, t_189, t_185.f_1, __nm_t03fc49745f60d1d2(), t_190);
{ let __nm_s = t_191.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_689205c2::C0(__f0) => {
let mut v_192: Tstd_Map_c971934e;
v_192 = __f0.clone();
r_359 = k_strata_substrate_product_ProductBundle_f_3efa7488_o20(t_191, v_164, v_162, v_63, v_65, v_94, v_113, v_152, v_170, v_176, v_186, v_192, x_2);
}
__nm_Tstrata_types_Result_689205c2::C1(__f0) => {
let mut v_358: Tstrata_substrate_product_BundleError;
v_358 = __f0.clone();
r_359 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_358)) };
}
_ => {
__nm_trap();
}
}
}
r_361 = r_359;
return r_361;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o2(mut t_48: Arc<String>, mut t_47: Tstd_Option_ac72a09a) -> Tstd_Option_ac72a09a {
let mut t_52: Arc<Vec<Arc<String>>>;
let mut t_53: u8;
let mut t_55: u64;
let mut t_56: u64;
let mut r_59: Tstd_Option_ac72a09a;
let mut r_61: Tstd_Option_ac72a09a;
t_52 = k_strata_substrate_product_BUNDLE_MEMBERS_62efc325(0u8);
t_53 = 0u8;
t_55 = 0u64;
t_56 = (t_52.len() as u64);
'l_L_57: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_54: Arc<String>;
let mut t_58: u8;
if ((((t_55) >= (t_56)) as u8)) != 0 {
break 'l_L_57;
} else {
}
t_54 = t_52[__nm_ix(t_55)].clone();
t_58 = __nm_seq(&*{t_54}, &*{t_48.clone()});
t_53 = ((t_53) | (t_58));
t_55 = (t_55).wrapping_add(1u64);
}
if (t_53) != 0 {
r_59 = t_47;
} else {
r_59 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_48)) };
}
r_61 = r_59;
return r_61;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o20(mut t_191: Tstd_Tuple2_8b11824a, mut v_164: Tstd_Map_31574068, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut v_170: Tstd_Map_c09b7cca, mut v_176: Tstd_Map_83000ed9, mut v_186: Tstd_Map_2cf67cf9, mut v_192: Tstd_Map_c971934e, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_193: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut t_195: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>;
let mut t_196: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9>;
let mut t_201: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_203: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId>;
let mut t_204: Tstd_Tuple2_53688c0a;
let mut r_357: Tstrata_types_Result_060ccec5;
let mut r_359: Tstrata_types_Result_060ccec5;
t_193 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_195 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_194(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>) };
t_196 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_acf0c4f9 { k_strata_kernel_json_de_types_MailTemplate_015826c3(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9>) };
t_201 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_197(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_203 = { (Arc::new(move |_a0: Tstrata_types_MailTemplateDecl| -> Tstrata_types_TemplateId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_202(_a0) }) as Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId>) };
t_204 = k_strata_substrate_product_parse_list_9134bfda_u(t_193, t_195, t_196, t_191.f_1, __nm_tbe2cec0c4ad55f29(), __nm_t203d5e90d9698135(), t_201, t_203);
{ let __nm_s = t_204.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ba13e324::C0(__f0) => {
let mut v_205: Tstd_Map_89c59361;
v_205 = __f0.clone();
r_357 = k_strata_substrate_product_ProductBundle_f_3efa7488_o21(t_204, v_164, v_162, v_63, v_65, v_94, v_113, v_152, v_170, v_176, v_186, v_192, v_205, x_2);
}
__nm_Tstrata_types_Result_ba13e324::C1(__f0) => {
let mut v_356: Tstrata_substrate_product_BundleError;
v_356 = __f0.clone();
r_357 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_356)) };
}
_ => {
__nm_trap();
}
}
}
r_359 = r_357;
return r_359;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o21(mut t_204: Tstd_Tuple2_53688c0a, mut v_164: Tstd_Map_31574068, mut v_162: Tstd_Map_d57eb5a3, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc, mut v_152: Tstd_Map_8000f1a8, mut v_170: Tstd_Map_c09b7cca, mut v_176: Tstd_Map_83000ed9, mut v_186: Tstd_Map_2cf67cf9, mut v_192: Tstd_Map_c971934e, mut v_205: Tstd_Map_89c59361, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_206: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>;
let mut t_208: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>;
let mut t_209: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b161a16>;
let mut t_214: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_216: Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId>;
let mut t_217: Tstd_Tuple2_daa077fa;
let mut r_355: Tstrata_types_Result_060ccec5;
let mut r_357: Tstrata_types_Result_060ccec5;
t_206 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering> { k_strata_types_TemplateId_cmp_c32069f7(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>) };
t_208 = { (Arc::new(move |_a0: Tstrata_types_TemplateId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_207(_a0) }) as Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>) };
t_209 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_6b161a16 { k_strata_kernel_json_de_types_NoticeTempla_429b04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6b161a16>) };
t_214 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_210(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_216 = { (Arc::new(move |_a0: Tstrata_types_NoticeTemplateDecl| -> Tstrata_types_TemplateId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_215(_a0) }) as Arc<dyn Fn(Tstrata_types_NoticeTemplateDecl) -> Tstrata_types_TemplateId>) };
t_217 = k_strata_substrate_product_parse_list_03a31595_u(t_206, t_208, t_209, t_204.f_1, __nm_t13f978d51ead2246(), __nm_t203d5e90d9698135(), t_214, t_216);
{ let __nm_s = t_217.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f397ee50::C0(__f0) => {
let mut v_218: Tstd_Map_6067714f;
let mut t_219: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_221: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_222: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_94a80fa1>;
let mut t_227: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_229: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Arc<String>>;
let mut t_230: Tstd_Tuple2_6e974609;
let mut r_353: Tstrata_types_Result_060ccec5;
v_218 = __f0;
t_219 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_221 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_220(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_222 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_94a80fa1 { k_strata_kernel_json_de_types_TokenDecl_e67da848(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_94a80fa1>) };
t_227 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_223(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_229 = { (Arc::new(move |_a0: Tstrata_types_TokenDecl| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_228(_a0) }) as Arc<dyn Fn(Tstrata_types_TokenDecl) -> Arc<String>>) };
t_230 = k_strata_substrate_product_parse_list_78c795db_u(t_219, t_221, t_222, t_217.f_1, __nm_tc2dd4539a8ad3e25(), __nm_tb3567205c278791d(), t_227, t_229);
{ let __nm_s = t_230.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_527b125c::C0(__f0) => {
let mut v_231: Tstd_Map_19a9c94d;
let mut t_232: Tstd_Tuple2_b3fa7ce5;
let mut r_351: Tstrata_types_Result_060ccec5;
v_231 = __f0;
t_232 = k_strata_substrate_product_read_definition_2514aace(t_230.f_1);
{ let __nm_s = t_232.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5ab8bf58::C0(__f0) => {
let mut v_233: Tstd_Tuple3_e1a1c51f;
let mut t_234: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>;
let mut t_236: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<String>>;
let mut t_237: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4b667a77>;
let mut t_238: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_240: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId>;
let mut t_241: Tstd_Tuple2_3e28698a;
let mut r_349: Tstrata_types_Result_060ccec5;
v_233 = __f0;
t_234 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering> { k_strata_types_HoldRuleId_cmp_8eca5ded(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>) };
t_236 = { (Arc::new(move |_a0: Tstrata_types_HoldRuleId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_235(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<String>>) };
t_237 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_4b667a77 { k_strata_kernel_json_de_types_HoldRule_24b0f16b(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4b667a77>) };
t_238 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__8f6a53bf(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_240 = { (Arc::new(move |_a0: Tstrata_types_HoldRule| -> Tstrata_types_HoldRuleId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_239(_a0) }) as Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId>) };
t_241 = k_strata_substrate_product_parse_list_8f85c32c_u(t_234, t_236, t_237, t_232.f_1, __nm_t17d085916a0e1980(), __nm_tfde4253a55b7c4de(), t_238, t_240);
{ let __nm_s = t_241.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3fcc7b6::C0(__f0) => {
let mut v_242: Tstd_Map_b34b1416;
let mut t_243: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>;
let mut t_245: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<String>>;
let mut t_246: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e>;
let mut t_251: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_253: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId>;
let mut t_254: Tstd_Tuple2_b488f046;
let mut r_347: Tstrata_types_Result_060ccec5;
v_242 = __f0;
t_243 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering> { k_strata_types_SeparationId_cmp_674b3f4b(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>) };
t_245 = { (Arc::new(move |_a0: Tstrata_types_SeparationId| -> Arc<String> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_244(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<String>>) };
t_246 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_b1c04f2e { k_strata_kernel_json_de_types_SeparationDe_7eddec05(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e>) };
t_251 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_247(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_253 = { (Arc::new(move |_a0: Tstrata_types_SeparationDef| -> Tstrata_types_SeparationId { k_strata_substrate_product_ProductBundle_f_3efa7488_l_252(_a0) }) as Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId>) };
t_254 = k_strata_substrate_product_parse_list_5a015007_u(t_243, t_245, t_246, t_241.f_1, __nm_t420eae9aaa1705f3(), __nm_tfde4253a55b7c4de(), t_251, t_253);
{ let __nm_s = t_254.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68f31d50::C0(__f0) => {
let mut v_255: Tstd_Map_f76c967d;
let mut t_256: Arc<Vec<Tstrata_types_RoleId>>;
let mut t_257: Tstd_Option_9106fc70;
let mut t_258: Tstd_Option_9106fc70;
let mut t_260: u64;
let mut t_261: u64;
let mut r_345: Tstrata_types_Result_060ccec5;
v_255 = __f0;
t_256 = k_std_map_keys_18de5494(v_164.clone());
t_257 = __nm_cc43cd3152c0146d5();
t_258 = t_257;
t_260 = 0u64;
t_261 = (t_256.len() as u64);
'l_L_262: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_259: Tstrata_types_RoleId;
let mut r_267: Tstd_Option_9106fc70;
if ((((t_260) >= (t_261)) as u8)) != 0 {
break 'l_L_262;
} else {
}
t_259 = t_256[__nm_ix(t_260)].clone();
{ let __nm_s = t_258.clone();
match &*__nm_s.v {
__nm_Tstd_Option_9106fc70::C0 => {
let mut t_263: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_264: u8;
let mut r_265: Tstd_Option_9106fc70;
t_263 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_264 = k_std_map_has_17017063_u(t_263, v_162.clone(), t_259.clone());
if (t_264) != 0 {
r_265 = t_258;
} else {
r_265 = Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C1(t_259)) };
}
r_267 = r_265;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
r_267 = t_258;
}
_ => {
__nm_trap();
}
}
}
t_258 = r_267;
t_260 = (t_260).wrapping_add(1u64);
}
{ let __nm_s = t_258;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_9106fc70::C0 => {
let mut t_268: Tstd_Tuple2_0c066ac6;
let mut r_340: Tstrata_types_Result_060ccec5;
t_268 = k_strata_substrate_product_read_declaratio_8a186d91(t_254.f_1);
{ let __nm_s = t_268.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a5070a23::C0(__f0) => {
let mut v_269: Tstd_Tuple5_1bae76c9;
let mut t_270: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5974e53d>;
let mut t_271: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>;
let mut t_272: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>;
let mut t_310: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_311: Tstd_Tuple2_befa5c50;
let mut r_338: Tstrata_types_Result_060ccec5;
v_269 = __f0;
t_270 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_5974e53d { k_strata_kernel_json_de_types_SegmentKey_bdeaaf31(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5974e53d>) };
t_271 = { (Arc::new(move |_a0: Tstrata_types_SegmentKey| -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering> { k_strata_types_SegmentKey_cmp_4d12b0cf(_a0) }) as Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>) };
t_272 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_7ab096cd { k_strata_kernel_json_de_types_SegmentDecl_c4cf56fc(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>) };
t_310 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_273(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_311 = k_strata_substrate_product_parse_map_68ffad28_u(t_270, t_271, t_272, t_268.f_1, __nm_t13bd0a601f49e7f4(), t_310);
{ let __nm_s = t_311.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_70bc78bf::C0(__f0) => {
let mut v_312: Tstd_Map_3b27ed69;
let mut t_313: Tstd_Tuple2_89598b3a;
let mut r_336: Tstrata_types_Result_060ccec5;
v_312 = __f0;
t_313 = k_strata_substrate_product_read_event_kind_3a0b46d4(t_311.f_1);
{ let __nm_s = t_313.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d57cd77e::C0(__f0) => {
let mut v_314: Tstd_Set_284063f7;
let mut t_315: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>;
let mut t_316: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_317: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>;
let mut t_322: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_323: Tstd_Tuple2_26b73618;
let mut r_334: Tstrata_types_Result_060ccec5;
v_314 = __f0;
t_315 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bf59562b { k_strata_kernel_json_de_str_172dcb3a(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>) };
t_316 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_317 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_27f18560 { k_strata_kernel_json_de_types_UiElement_fd3dc8e9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>) };
t_322 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_ProductBundle_f_3efa7488_l_318(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_323 = k_strata_substrate_product_parse_map_23b0cd18_u(t_315, t_316, t_317, t_313.f_1, __nm_tab263ab6d1cbb196(), t_322);
{ let __nm_s = t_323.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e95f812c::C0(__f0) => {
let mut v_324: Tstd_Map_074347ad;
let mut t_325: Big;
let mut t_326: Big;
let mut t_327: u8;
let mut r_331: Arc<Vec<Tstrata_substrate_product_Unbuilt>>;
let mut t_332: Tstrata_substrate_product_ProductBundle;
v_324 = __f0;
t_325 = k_std_set_size_09cafd70(v_314.clone());
t_326 = Big::S(0i64);
t_327 = __nm_beq(t_325, t_326);
if (t_327) != 0 {
r_331 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3();
} else {
let mut t_328: Arc<Vec<Tstrata_substrate_product_Unbuilt>>;
let mut t_329: Big;
let mut t_330: Tstrata_substrate_product_Unbuilt;
t_328 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3();
t_329 = k_std_set_size_09cafd70(v_314.clone());
t_330 = Tstrata_substrate_product_Unbuilt { f_0: __nm_t14dac6a405901262(), f_1: t_329 };
r_331 = { let mut __t = t_328; let __v = t_330; __nm_push("strata.substrate.product.ProductBundle.from_json", &mut __t, __v); __t };
}
t_332 = Tstrata_substrate_product_ProductBundle { f_0: v_63, f_1: v_65, f_2: v_94, f_3: v_113, f_4: v_152, f_5: v_162, f_6: v_164, f_7: v_170, f_8: v_176, f_9: v_186, f_10: v_192, f_11: v_205, f_12: v_218, f_13: v_231, f_14: v_233.f_0, f_15: v_233.f_1, f_16: v_233.f_2, f_17: v_242, f_18: v_255, f_19: v_269.f_0, f_20: v_269.f_1, f_21: v_269.f_2, f_22: v_269.f_3, f_23: v_269.f_4, f_24: v_312, f_25: v_314, f_26: v_324, f_27: r_331 };
r_334 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C0(t_332)) };
}
__nm_Tstrata_types_Result_e95f812c::C1(__f0) => {
let mut v_333: Tstrata_substrate_product_BundleError;
v_333 = __f0;
r_334 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_333)) };
}
_ => {
__nm_trap();
}
}
}
r_336 = r_334;
}
__nm_Tstrata_types_Result_d57cd77e::C1(__f0) => {
let mut v_335: Tstrata_substrate_product_BundleError;
v_335 = __f0;
r_336 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_335)) };
}
_ => {
__nm_trap();
}
}
}
r_338 = r_336;
}
__nm_Tstrata_types_Result_70bc78bf::C1(__f0) => {
let mut v_337: Tstrata_substrate_product_BundleError;
v_337 = __f0;
r_338 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_337)) };
}
_ => {
__nm_trap();
}
}
}
r_340 = r_338;
}
__nm_Tstrata_types_Result_a5070a23::C1(__f0) => {
let mut v_339: Tstrata_substrate_product_BundleError;
v_339 = __f0;
r_340 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_339)) };
}
_ => {
__nm_trap();
}
}
}
r_345 = r_340;
}
__nm_Tstd_Option_9106fc70::C1(__f0) => {
let mut v_341: Tstrata_types_RoleId;
let mut t_342: Arc<String>;
let mut t_343: Arc<String>;
let mut t_344: Tstrata_substrate_product_BundleError;
v_341 = __f0;
t_342 = __nm_cat(__nm_t0febacfb63d3d42c(), &*{v_341.f_0});
t_343 = __nm_cat(t_342, &*{", which the bundle does not declare in roles"});
t_344 = (&*(x_2))(t_343);
r_345 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_344)) };
}
_ => {
__nm_trap();
}
}
}
r_347 = r_345;
}
__nm_Tstrata_types_Result_68f31d50::C1(__f0) => {
let mut v_346: Tstrata_substrate_product_BundleError;
v_346 = __f0;
r_347 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_346)) };
}
_ => {
__nm_trap();
}
}
}
r_349 = r_347;
}
__nm_Tstrata_types_Result_a3fcc7b6::C1(__f0) => {
let mut v_348: Tstrata_substrate_product_BundleError;
v_348 = __f0;
r_349 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_348)) };
}
_ => {
__nm_trap();
}
}
}
r_351 = r_349;
}
__nm_Tstrata_types_Result_5ab8bf58::C1(__f0) => {
let mut v_350: Tstrata_substrate_product_BundleError;
v_350 = __f0;
r_351 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_350)) };
}
_ => {
__nm_trap();
}
}
}
r_353 = r_351;
}
__nm_Tstrata_types_Result_527b125c::C1(__f0) => {
let mut v_352: Tstrata_substrate_product_BundleError;
v_352 = __f0;
r_353 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_352)) };
}
_ => {
__nm_trap();
}
}
}
r_355 = r_353;
}
__nm_Tstrata_types_Result_f397ee50::C1(__f0) => {
let mut v_354: Tstrata_substrate_product_BundleError;
v_354 = __f0;
r_355 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_354)) };
}
_ => {
__nm_trap();
}
}
}
r_357 = r_355;
return r_357;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o22(mut v_388: Arc<String>, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_389: Arc<String>;
let mut t_390: Arc<String>;
let mut t_391: Arc<String>;
let mut t_392: Arc<Vec<Arc<String>>>;
let mut t_393: Tstd_Option_ac72a09a;
let mut t_394: Tstd_Option_ac72a09a;
let mut t_396: u64;
let mut t_397: u64;
let mut r_404: Arc<String>;
let mut t_405: Arc<String>;
let mut t_406: Tstrata_substrate_product_BundleError;
let mut r_407: Tstrata_types_Result_060ccec5;
t_389 = k_strata_kernel_debug_str_366768f8(v_388);
t_390 = __nm_cat(__nm_t06cf00bf266a3062(), &*{t_389});
t_391 = __nm_cat(t_390, &*{"; a bundle has "});
t_392 = k_strata_substrate_product_BUNDLE_MEMBERS_62efc325(0u8);
t_393 = __nm_ce976b50b3a22bcf2();
t_394 = t_393;
t_396 = 0u64;
t_397 = (t_392.len() as u64);
'l_L_398: loop {
__nm_tick("strata.substrate.product.ProductBundle.from_json");
let mut t_395: Arc<String>;
let mut r_402: Tstd_Option_ac72a09a;
if ((((t_396) >= (t_397)) as u8)) != 0 {
break 'l_L_398;
} else {
}
t_395 = t_392[__nm_ix(t_396)].clone();
{ let __nm_s = t_394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_402 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_395)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_399: Arc<String>;
let mut t_400: Arc<String>;
let mut t_401: Arc<String>;
v_399 = __f0;
t_400 = __nm_cat(v_399, &*{", "});
t_401 = __nm_cat(t_400, &*{t_395});
r_402 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(t_401)) };
}
_ => {
__nm_trap();
}
}
}
t_394 = r_402;
t_396 = (t_396).wrapping_add(1u64);
}
{ let __nm_s = t_394;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
r_404 = __nm_t3776096e9733584b();
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_403: Arc<String>;
v_403 = __f0;
r_404 = v_403;
}
_ => {
__nm_trap();
}
}
}
t_405 = __nm_cat(t_391, &*{r_404});
t_406 = (&*(x_2))(t_405);
r_407 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_406)) };
return r_407;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o3(mut x_44: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>, mut v_14: Tstd_Map_3e2222ea, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_060ccec5 {
let mut t_62: Tstrata_types_Result_9304903a;
let mut r_387: Tstrata_types_Result_060ccec5;
let mut r_407: Tstrata_types_Result_060ccec5;
t_62 = (&*(x_44.clone()))(__nm_tb3567205c278791d());
{ let __nm_s = t_62;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9304903a::C0(__f0) => {
let mut v_63: Arc<String>;
v_63 = __f0;
r_387 = k_strata_substrate_product_ProductBundle_f_3efa7488_o4(x_44, v_14, x_2, v_63);
}
__nm_Tstrata_types_Result_9304903a::C1(__f0) => {
let mut v_386: Tstrata_substrate_product_BundleError;
v_386 = __f0;
r_387 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_386)) };
}
_ => {
__nm_trap();
}
}
}
r_407 = r_387;
return r_407;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o4(mut x_44: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_9304903a>, mut v_14: Tstd_Map_3e2222ea, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_63: Arc<String>) -> Tstrata_types_Result_060ccec5 {
let mut t_64: Tstrata_types_Result_9304903a;
let mut r_385: Tstrata_types_Result_060ccec5;
let mut r_387: Tstrata_types_Result_060ccec5;
t_64 = (&*(x_44))(__nm_tc56859000121560c());
{ let __nm_s = t_64;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_9304903a::C0(__f0) => {
let mut v_65: Arc<String>;
v_65 = __f0;
r_385 = k_strata_substrate_product_ProductBundle_f_3efa7488_o5(v_14, x_2, v_63, v_65);
}
__nm_Tstrata_types_Result_9304903a::C1(__f0) => {
let mut v_384: Tstrata_substrate_product_BundleError;
v_384 = __f0;
r_385 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_384)) };
}
_ => {
__nm_trap();
}
}
}
r_387 = r_385;
return r_387;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o5(mut v_14: Tstd_Map_3e2222ea, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_63: Arc<String>, mut v_65: Arc<String>) -> Tstrata_types_Result_060ccec5 {
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Tstd_Option_3ee93bd4;
let mut r_93: Tstrata_types_Result_eac5af0b;
let mut r_383: Tstrata_types_Result_060ccec5;
let mut r_385: Tstrata_types_Result_060ccec5;
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = k_std_map_get_a108ffd7_u(t_66, v_14.clone(), __nm_tfa4936d23c093dc8());
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_93 = k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_68: Tstrata_types_Json;
v_68 = __f0;
r_93 = k_strata_substrate_product_ProductBundle_f_3efa7488_o6(v_68, x_2.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_eac5af0b::C0(__f0) => {
let mut v_94: Tstd_Option_ac72a09a;
v_94 = __f0;
r_383 = k_strata_substrate_product_ProductBundle_f_3efa7488_o7(v_14, x_2, v_63, v_65, v_94);
}
__nm_Tstrata_types_Result_eac5af0b::C1(__f0) => {
let mut v_382: Tstrata_substrate_product_BundleError;
v_382 = __f0;
r_383 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_382)) };
}
_ => {
__nm_trap();
}
}
}
r_385 = r_383;
return r_385;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o6(mut v_68: Tstrata_types_Json, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_eac5af0b {
let mut r_92: Tstrata_types_Result_eac5af0b;
let mut r_93: Tstrata_types_Result_eac5af0b;
{ let __nm_s = v_68.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C0 => {
r_92 = k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9();
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_77: Arc<String>;
let mut t_78: u8;
let mut r_83: Tstrata_types_Result_eac5af0b;
v_77 = __f0.clone();
t_78 = k_strata_substrate_product_is_product_id_c9d60a64(v_77.clone());
if (t_78) != 0 {
let mut t_79: Tstd_Option_ac72a09a;
t_79 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_77)) };
r_83 = Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C0(t_79)) };
} else {
let mut t_80: Arc<String>;
let mut t_81: Arc<String>;
let mut t_82: Tstrata_substrate_product_BundleError;
t_80 = k_strata_kernel_json_text_9f83c7e0(v_68);
t_81 = __nm_cat(__nm_t9147a4787588aac2(), &*{t_80});
t_82 = (&*(x_2))(t_81);
r_83 = Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C1(t_82)) };
}
r_92 = r_83;
}
_ => {
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
t_70 = k_strata_kernel_json_text_9f83c7e0(v_68);
t_71 = __nm_cat(__nm_t9147a4787588aac2(), &*{t_70});
t_72 = (&*(x_2))(t_71);
r_92 = Tstrata_types_Result_eac5af0b { v: Arc::new(__nm_Tstrata_types_Result_eac5af0b::C1(t_72)) };
}
}
}
r_93 = r_92;
return r_93;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o7(mut v_14: Tstd_Map_3e2222ea, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a) -> Tstrata_types_Result_060ccec5 {
let mut t_95: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_96: Tstd_Option_3ee93bd4;
let mut r_112: Tstrata_types_Result_48c63e4b;
let mut r_381: Tstrata_types_Result_060ccec5;
let mut r_383: Tstrata_types_Result_060ccec5;
t_95 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_96 = k_std_map_get_a108ffd7_u(t_95, v_14.clone(), __nm_t34cf85d360ae5d95());
{ let __nm_s = t_96;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_112 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_97: Tstrata_types_Json;
v_97 = __f0;
r_112 = k_strata_substrate_product_ProductBundle_f_3efa7488_o8(v_97, x_2.clone());
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_112;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_48c63e4b::C0(__f0) => {
let mut v_113: Tstd_Option_85a400cc;
v_113 = __f0;
r_381 = k_strata_substrate_product_ProductBundle_f_3efa7488_o9(v_14, x_2, v_63, v_65, v_94, v_113);
}
__nm_Tstrata_types_Result_48c63e4b::C1(__f0) => {
let mut v_380: Tstrata_substrate_product_BundleError;
v_380 = __f0;
r_381 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(v_380)) };
}
_ => {
__nm_trap();
}
}
}
r_383 = r_381;
return r_383;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o8(mut v_97: Tstrata_types_Json, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) -> Tstrata_types_Result_48c63e4b {
let mut t_98: Tstrata_types_Result_8357a778;
let mut r_104: Tstrata_types_Result_48c63e4b;
let mut x_105: Tstrata_types_Result_48c63e4b;
let mut r_111: Tstrata_types_Result_48c63e4b;
let mut r_112: Tstrata_types_Result_48c63e4b;
t_98 = k_strata_substrate_json_de_product_Platfor_b8bb0954(v_97.clone());
{ let __nm_s = t_98;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8357a778::C0(__f0) => {
let mut v_99: Tstrata_substrate_product_PlatformRange;
let mut t_100: Tstd_Option_85a400cc;
v_99 = __f0;
t_100 = Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C1(v_99)) };
r_104 = Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C0(t_100)) };
}
__nm_Tstrata_types_Result_8357a778::C1(__f0) => {
let mut v_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Tstrata_substrate_product_BundleError;
v_101 = __f0;
t_102 = __nm_cat(__nm_t8ec64cb51f29ad73(), &*{v_101});
t_103 = (&*(x_2))(t_102);
r_104 = Tstrata_types_Result_48c63e4b { v: Arc::new(__nm_Tstrata_types_Result_48c63e4b::C1(t_103)) };
}
_ => {
__nm_trap();
}
}
}
x_105 = r_104;
{ let __nm_s = v_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_111 = k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c();
}
_ => {
r_111 = x_105;
}
}
}
r_112 = r_111;
return r_112;
}

pub fn k_strata_substrate_product_ProductBundle_f_3efa7488_o9(mut v_14: Tstd_Map_3e2222ea, mut x_2: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>, mut v_63: Arc<String>, mut v_65: Arc<String>, mut v_94: Tstd_Option_ac72a09a, mut v_113: Tstd_Option_85a400cc) -> Tstrata_types_Result_060ccec5 {
let mut t_114: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_115: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_116: Tstd_Map_3e2222ea;
let mut t_117: Tstd_Option_3ee93bd4;
let mut r_379: Tstrata_types_Result_060ccec5;
let mut r_381: Tstrata_types_Result_060ccec5;
t_114 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_115 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_116 = k_std_map_remove_4051ab66_u(t_115, v_14, __nm_t34cf85d360ae5d95());
t_117 = k_std_map_get_a108ffd7_u(t_114, t_116, __nm_t7ce1aca9817d26ca());
{ let __nm_s = t_117;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_118: Tstrata_substrate_product_BundleError;
t_118 = (&*(x_2))(__nm_t85f01e661e521fdb());
r_379 = Tstrata_types_Result_060ccec5 { v: Arc::new(__nm_Tstrata_types_Result_060ccec5::C1(t_118)) };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_119: Tstrata_types_Json;
v_119 = __f0;
r_379 = k_strata_substrate_product_ProductBundle_f_3efa7488_o10(v_119, v_63, v_65, v_94, v_113, x_2);
}
_ => {
__nm_trap();
}
}
}
r_381 = r_379;
return r_381;
}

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

pub fn k_strata_substrate_product_SegmentChanges__e45e6091(mut a0: Tstrata_substrate_product_SegmentChanges) -> Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_TenantId| -> Tstrata_types_Result_71c52d90 { k_strata_substrate_product_SegmentChanges__e45e6091_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_TenantId) -> Tstrata_types_Result_71c52d90>) };
}

fn k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe__nm_init() -> Tstrata_types_Result_71c52d90 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Definition>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
return Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_0)) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe() -> Tstrata_types_Result_71c52d90 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe, k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe__nm_init)) }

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
let mut r_25: Tstrata_types_Result_71c52d90;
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
let mut r_23: Tstrata_types_Result_71c52d90;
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
r_23 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_16)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
let mut v_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Arc<String>;
let mut t_21: Arc<String>;
let mut t_22: Tstrata_substrate_product_BundleError;
v_17 = __f0;
t_18 = t_4.f_0.f_0;
t_19 = __nm_cat(__nm_t8df6b4a017f8604f(), &*{t_18});
t_20 = __nm_cat(t_19, &*{"\": "});
t_21 = __nm_cat(t_20, &*{v_17});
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
r_25 = t_3;
}
_ => {
__nm_trap();
}
}
}
t_3 = r_25;
t_5 = (t_5).wrapping_add(1u64);
}
return t_3;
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
let mut r_23: Tstrata_types_Result_71c52d90;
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
let mut r_21: Tstrata_types_Result_71c52d90;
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
r_21 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_14)) };
}
__nm_Tstrata_types_Result_c4b92de2::C1(__f0) => {
let mut v_15: Arc<String>;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Arc<String>;
let mut t_19: Arc<String>;
let mut t_20: Tstrata_substrate_product_BundleError;
v_15 = __f0;
t_16 = t_2.f_0.f_0;
t_17 = __nm_cat(__nm_t8df6b4a017f8604f(), &*{t_16});
t_18 = __nm_cat(t_17, &*{"\": "});
t_19 = __nm_cat(t_18, &*{v_15});
t_20 = k_strata_substrate_product_BundleError_inv_c219b889(t_19);
r_21 = Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C1(t_20)) };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_21;
}
__nm_Tstrata_types_Result_71c52d90::C1(__f0) => {
r_23 = t_1;
}
_ => {
__nm_trap();
}
}
}
t_1 = r_23;
t_3 = (t_3).wrapping_add(1u64);
}
return t_1;
}

fn k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64__nm_init() -> Tstrata_types_Result_71c52d90 {
let mut t_0: Arc<Vec<Tstrata_kernel_segments_Definition>>;
t_0 = Arc::new(Vec::<Tstrata_kernel_segments_Definition>::new());
return Tstrata_types_Result_71c52d90 { v: Arc::new(__nm_Tstrata_types_Result_71c52d90::C0(t_0)) };
}

pub fn k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64() -> Tstrata_types_Result_71c52d90 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64, k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__196b24e6_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop0", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop0", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop0", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop5");
let mut t_0: Big;
let mut t_1: u8;
let mut r_53: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut r_45: Tstd_Tuple2_fb7c312f;
let mut x_46: Tstd_Tuple2_fb7c312f;
let mut r_49: u8;
let mut r_52: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop5", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
{ let __nm_s = x_4.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_14: Tstd_Map_3e2222ea;
let mut t_15: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_16: Tstd_Option_3ee93bd4;
let mut r_44: Tstd_Tuple2_fb7c312f;
v_14 = __f0.clone();
t_15 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_16 = k_std_map_get_a108ffd7_u(t_15, v_14.clone(), __nm_tfb4ab9dc95bbb5e5());
{ let __nm_s = t_16;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_17: Tstrata_types_Result_6525f067;
t_17 = k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851();
r_44 = Tstd_Tuple2_fb7c312f { f_0: t_17, f_1: x_2 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_18: Tstrata_types_Json;
let mut t_19: Arc<String>;
let mut r_35: Arc<String>;
let mut t_36: Arc<String>;
let mut t_37: Arc<String>;
let mut t_38: Tstd_Tuple2_df67bd7f;
let mut t_39: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_40: Tstd_Map_3e2222ea;
let mut t_41: Tstrata_types_Json;
let mut t_42: Big;
let mut t_43: Arc<Vec<Tstrata_types_Json>>;
v_18 = __f0;
t_19 = __nm_cat(a0.clone(), &*{"."});
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_24: Tstd_Map_3e2222ea;
let mut t_25: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_26: Tstd_Option_3ee93bd4;
let mut r_34: Arc<String>;
v_24 = __f0;
t_25 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_26 = k_std_map_get_a108ffd7_u(t_25, v_24, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_34 = __nm_bdec(a1.clone());
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_27: Tstrata_types_Json;
let mut r_33: Arc<String>;
v_27 = __f0;
{ let __nm_s = v_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_30: Arc<String>;
v_30 = __f0;
r_33 = v_30;
}
_ => {
r_33 = __nm_bdec(a1.clone());
}
}
}
r_34 = r_33;
}
_ => {
__nm_trap();
}
}
}
r_35 = r_34;
}
_ => {
r_35 = __nm_bdec(a1.clone());
}
}
}
t_36 = __nm_cat(t_19, &*{r_35});
t_37 = __nm_cat(t_36, &*{".expr"});
t_38 = k_strata_substrate_product_text_to_ast_6607c626_u(v_18, t_37);
t_39 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_40 = k_std_map_insert_a965dc39_u(t_39, v_14, __nm_tfb4ab9dc95bbb5e5(), t_38.f_1);
t_41 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_40)) };
t_42 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_42, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop5", &*{"array: out of bounds"});
} else {
}
t_43 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_41; __nm_set("strata.substrate.product.expressions_of_operation/loop5", &mut __t, __i, __v); __t };
r_44 = Tstd_Tuple2_fb7c312f { f_0: t_38.f_0, f_1: t_43 };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_44;
}
_ => {
let mut t_5: Tstrata_types_Result_6525f067;
t_5 = k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851();
r_45 = Tstd_Tuple2_fb7c312f { f_0: t_5, f_1: x_2 };
}
}
}
x_46 = r_45;
{ let __nm_s = x_46.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_49 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_49 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_49) != 0 {
let mut t_50: Big;
let mut t_51: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_50 = Big::S(1i64);
t_51 = __nm_badd(a1, t_50);
tcp_a0 = a0;
tcp_a1 = t_51;
tcp_a2 = x_46;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_52 = x_46;
}
r_53 = r_52;
} else {
r_53 = a2;
}
return r_53;
}
}

fn k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851, k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__5201220b(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__5201220b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__5201220b_kbb047e32__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kbb047e32() -> Tstd_Tuple2_47456d24 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__5201220b_kbb047e32, k_strata_substrate_product_expressions_of__5201220b_kbb047e32__nm_init)) }

fn k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4__nm_init() -> Tstd_Tuple2_fb7c312f {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
return Tstd_Tuple2_fb7c312f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4() -> Tstd_Tuple2_fb7c312f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4, k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4__nm_init)) }

fn k_strata_substrate_product_expressions_of__5201220b_kea9d5a24__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__5201220b_kea9d5a24() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__5201220b_kea9d5a24, k_strata_substrate_product_expressions_of__5201220b_kea9d5a24__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_145: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_145 = k_strata_substrate_product_expressions_of__5201220b_l_0_o0(v_11, a0);
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_145 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_145;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o0(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_143: Tstd_Tuple2_32dfedd4;
let mut t_144: Tstrata_types_Json;
let mut r_145: Tstd_Tuple2_df67bd7f;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_tb3a16a0627226fb4());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
t_14 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_143 = Tstd_Tuple2_32dfedd4 { f_0: t_14, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
v_15 = __f0;
r_143 = k_strata_substrate_product_expressions_of__5201220b_l_0_o1(v_15, a0, v_11);
}
_ => {
__nm_trap();
}
}
}
t_144 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_143.f_1)) };
r_145 = Tstd_Tuple2_df67bd7f { f_0: r_143.f_0, f_1: t_144 };
return r_145;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o1(mut v_15: Tstrata_types_Json, mut a0: Arc<String>, mut v_11: Tstd_Map_3e2222ea) -> Tstd_Tuple2_32dfedd4 {
let mut r_140: Tstd_Tuple2_df67bd7f;
let mut t_141: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_142: Tstd_Map_3e2222ea;
let mut r_143: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_15.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_23: Arc<Vec<Tstrata_types_Json>>;
v_23 = __f0.clone();
r_140 = k_strata_substrate_product_expressions_of__5201220b_l_0_o2(v_23, a0);
}
_ => {
let mut t_16: Tstrata_types_Result_6525f067;
t_16 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_140 = Tstd_Tuple2_df67bd7f { f_0: t_16, f_1: v_15 };
}
}
}
t_141 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_142 = k_std_map_insert_a965dc39_u(t_141, v_11, __nm_tb3a16a0627226fb4(), r_140.f_1);
r_143 = Tstd_Tuple2_32dfedd4 { f_0: r_140.f_0, f_1: t_142 };
return r_143;
}

pub fn k_strata_substrate_product_expressions_of__5201220b_l_0_o2(mut v_23: Arc<Vec<Tstrata_types_Json>>, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_24: Big;
let mut t_25: Big;
let mut t_26: Arc<Vec<Big>>;
let mut t_27: Tstd_Tuple2_fb7c312f;
let mut t_28: Tstd_Tuple2_fb7c312f;
let mut t_30: u64;
let mut t_31: u64;
let mut t_137: Tstrata_types_Json;
let mut r_140: Tstd_Tuple2_df67bd7f;
t_24 = Big::S(0i64);
t_25 = __nm_bofu((((v_23.len() as u64)) as u128));
t_26 = k_std_array_range_b5e8a0dd_u(t_24, t_25);
t_27 = k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.expressions_of_workflow");
let mut t_29: Big;
let mut r_136: Tstd_Tuple2_fb7c312f;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_34: Big;
let mut t_35: Tstrata_types_Json;
let mut r_129: Tstd_Tuple2_df67bd7f;
let mut t_130: Arc<Vec<Tstrata_types_Json>>;
t_34 = __nm_bofu((((v_23.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_34, t_29.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_workflow", &*{"array: out of bounds"});
} else {
}
t_35 = v_23[__nm_ix(((__nm_btos(t_29.clone())) as u64))].clone();
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_55: Tstd_Map_3e2222ea;
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_3ee93bd4;
let mut r_65: Arc<String>;
let mut x_66: Arc<String>;
let mut t_67: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_68: Tstd_Option_3ee93bd4;
let mut r_77: Tstd_Tuple2_32dfedd4;
let mut r_127: Tstd_Tuple2_32dfedd4;
let mut t_128: Tstrata_types_Json;
v_55 = __f0;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_a108ffd7_u(t_56, v_55.clone(), __nm_tb3567205c278791d());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_65 = __nm_t24f52ad7c7006428();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_58: Tstrata_types_Json;
let mut r_64: Arc<String>;
v_58 = __f0;
{ let __nm_s = v_58;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_61: Arc<String>;
v_61 = __f0;
r_64 = v_61;
}
_ => {
r_64 = __nm_t24f52ad7c7006428();
}
}
}
r_65 = r_64;
}
_ => {
__nm_trap();
}
}
}
x_66 = r_65;
t_67 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_68 = k_std_map_get_a108ffd7_u(t_67, v_55.clone(), __nm_t2e74f616d93a1ef3());
{ let __nm_s = t_68;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_69: Tstrata_types_Result_6525f067;
t_69 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_77 = Tstd_Tuple2_32dfedd4 { f_0: t_69, f_1: v_55 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_70: Tstrata_types_Json;
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Arc<String>;
let mut t_74: Tstd_Tuple2_df67bd7f;
let mut t_75: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_76: Tstd_Map_3e2222ea;
v_70 = __f0;
t_71 = __nm_cat(a0.clone(), &*{"."});
t_72 = __nm_cat(t_71, &*{x_66.clone()});
t_73 = __nm_cat(t_72, &*{".guard"});
t_74 = k_strata_substrate_product_text_to_ast_6607c626_u(v_70, t_73);
t_75 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_76 = k_std_map_insert_a965dc39_u(t_75, v_55, __nm_t2e74f616d93a1ef3(), t_74.f_1);
r_77 = Tstd_Tuple2_32dfedd4 { f_0: t_74.f_0, f_1: t_76 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_77.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_79: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_80: Tstd_Option_3ee93bd4;
let mut r_119: Tstd_Tuple2_32dfedd4;
let mut r_124: Tstd_Tuple2_32dfedd4;
t_79 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_80 = k_std_map_get_a108ffd7_u(t_79, r_77.f_1.clone(), __nm_t47786195a864e097());
{ let __nm_s = t_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_81: Tstrata_types_Result_6525f067;
t_81 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_119 = Tstd_Tuple2_32dfedd4 { f_0: t_81, f_1: r_77.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut r_116: Tstd_Tuple2_df67bd7f;
let mut t_117: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_118: Tstd_Map_3e2222ea;
v_82 = __f0;
{ let __nm_s = v_82.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_92: Tstd_Map_3e2222ea;
let mut t_93: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_94: Tstd_Tuple2_47456d24;
let mut t_95: Tstd_Tuple2_47456d24;
let mut t_97: u64;
let mut t_98: u64;
let mut t_112: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_113: Tstd_Map_3e2222ea;
let mut t_114: Tstd_Tuple2_32dfedd4;
let mut t_115: Tstrata_types_Json;
v_92 = __f0.clone();
t_93 = k_std_map_entries_cdcfb600(v_92);
t_94 = k_strata_substrate_product_expressions_of__5201220b_kbb047e32();
t_95 = t_94;
t_97 = 0u64;
t_98 = (t_93.len() as u64);
'l_L_99: loop {
__nm_tick("strata.substrate.product.expressions_of_workflow");
let mut t_96: Tstd_Tuple2_10f8778a;
let mut r_111: Tstd_Tuple2_47456d24;
if ((((t_97) >= (t_98)) as u8)) != 0 {
break 'l_L_99;
} else {
}
t_96 = t_93[__nm_ix(t_97)].clone();
{ let __nm_s = t_95.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_101: Arc<String>;
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Arc<String>;
let mut t_105: Tstd_Tuple2_df67bd7f;
let mut t_106: Tstd_Tuple2_10f8778a;
let mut t_107: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_101 = __nm_cat(a0.clone(), &*{"."});
t_102 = __nm_cat(t_101, &*{x_66.clone()});
t_103 = __nm_cat(t_102, &*{".set."});
t_104 = __nm_cat(t_103, &*{t_96.f_0.clone()});
t_105 = k_strata_substrate_product_text_to_ast_6607c626_u(t_96.f_1, t_104);
t_106 = Tstd_Tuple2_10f8778a { f_0: t_96.f_0, f_1: t_105.f_1 };
t_107 = { let mut __t = t_95.f_1; let __v = t_106; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_111 = Tstd_Tuple2_47456d24 { f_0: t_105.f_0, f_1: t_107 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_108: Arc<String>;
let mut t_109: Tstrata_types_Result_6525f067;
let mut t_110: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_108 = __f0;
t_109 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_108)) };
t_110 = { let mut __t = t_95.f_1; let __v = t_96; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_111 = Tstd_Tuple2_47456d24 { f_0: t_109, f_1: t_110 };
}
_ => {
__nm_trap();
}
}
}
t_95 = r_111;
t_97 = (t_97).wrapping_add(1u64);
}
t_112 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_113 = k_std_map_of_entries_4c8f995d_u(t_112, t_95.f_1);
t_114 = Tstd_Tuple2_32dfedd4 { f_0: t_95.f_0, f_1: t_113 };
t_115 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_114.f_1)) };
r_116 = Tstd_Tuple2_df67bd7f { f_0: t_114.f_0, f_1: t_115 };
}
_ => {
let mut t_83: Tstrata_types_Result_6525f067;
t_83 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_116 = Tstd_Tuple2_df67bd7f { f_0: t_83, f_1: v_82 };
}
}
}
t_117 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_118 = k_std_map_insert_a965dc39_u(t_117, r_77.f_1, __nm_t47786195a864e097(), r_116.f_1);
r_119 = Tstd_Tuple2_32dfedd4 { f_0: r_116.f_0, f_1: t_118 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_119.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_121: Tstrata_types_Result_6525f067;
t_121 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
r_124 = Tstd_Tuple2_32dfedd4 { f_0: t_121, f_1: r_119.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_122: Arc<String>;
let mut t_123: Tstrata_types_Result_6525f067;
v_122 = __f0;
t_123 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_122)) };
r_124 = Tstd_Tuple2_32dfedd4 { f_0: t_123, f_1: r_119.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_127 = r_124;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_125: Arc<String>;
let mut t_126: Tstrata_types_Result_6525f067;
v_125 = __f0;
t_126 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_125)) };
r_127 = Tstd_Tuple2_32dfedd4 { f_0: t_126, f_1: r_77.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_128 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_127.f_1)) };
r_129 = Tstd_Tuple2_df67bd7f { f_0: r_127.f_0, f_1: t_128 };
}
_ => {
let mut t_36: Tstrata_types_Result_6525f067;
let mut t_37: Big;
let mut t_38: Tstrata_types_Json;
t_36 = k_strata_substrate_product_expressions_of__5201220b_kea9d5a24();
t_37 = __nm_bofu((((v_23.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_37, t_29.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_workflow", &*{"array: out of bounds"});
} else {
}
t_38 = v_23[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
r_129 = Tstd_Tuple2_df67bd7f { f_0: t_36, f_1: t_38 };
}
}
}
t_130 = { let mut __t = t_28.f_1; let __v = r_129.f_1; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_136 = Tstd_Tuple2_fb7c312f { f_0: r_129.f_0, f_1: t_130 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_131: Arc<String>;
let mut t_132: Tstrata_types_Result_6525f067;
let mut t_133: Big;
let mut t_134: Tstrata_types_Json;
let mut t_135: Arc<Vec<Tstrata_types_Json>>;
v_131 = __f0;
t_132 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_131)) };
t_133 = __nm_bofu((((v_23.len() as u64)) as u128));
if (((__nm_blt(t_29.clone(), Big::S(0i64))) | (__nm_ble(t_133, t_29.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_workflow", &*{"array: out of bounds"});
} else {
}
t_134 = v_23[__nm_ix(((__nm_btos(t_29)) as u64))].clone();
t_135 = { let mut __t = t_28.f_1; let __v = t_134; __nm_push("strata.substrate.product.expressions_of_workflow", &mut __t, __v); __t };
r_136 = Tstd_Tuple2_fb7c312f { f_0: t_132, f_1: t_135 };
}
_ => {
__nm_trap();
}
}
}
t_28 = r_136;
t_30 = (t_30).wrapping_add(1u64);
}
t_137 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_28.f_1)) };
r_140 = Tstd_Tuple2_df67bd7f { f_0: t_28.f_0, f_1: t_137 };
return r_140;
}

pub fn k_strata_substrate_product_expressions_of__58ce6f37_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop3");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop3", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop3", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop3", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__61a3ed00_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop2");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop2", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop2", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop2", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__66733446_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop7");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop7", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop7", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop7", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__6b3d4d6b_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004, k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004__nm_init)) }

fn k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15() -> Tstd_Tuple2_47456d24 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15, k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_160: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_160 = k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o0(v_11, a0);
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_160 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_160;
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o0(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_90: Tstd_Tuple2_32dfedd4;
let mut r_158: Tstd_Tuple2_32dfedd4;
let mut t_159: Tstrata_types_Json;
let mut r_160: Tstd_Tuple2_df67bd7f;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
t_14 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_90 = Tstd_Tuple2_32dfedd4 { f_0: t_14, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
v_15 = __f0;
r_90 = k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o1(v_15, a0.clone(), v_11);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_90.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_158 = k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o2(r_90, a0);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_156: Arc<String>;
let mut t_157: Tstrata_types_Result_6525f067;
v_156 = __f0.clone();
t_157 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_156)) };
r_158 = Tstd_Tuple2_32dfedd4 { f_0: t_157, f_1: r_90.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_159 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_158.f_1)) };
r_160 = Tstd_Tuple2_df67bd7f { f_0: r_158.f_0, f_1: t_159 };
return r_160;
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o1(mut v_15: Tstrata_types_Json, mut a0: Arc<String>, mut v_11: Tstd_Map_3e2222ea) -> Tstd_Tuple2_32dfedd4 {
let mut r_87: Tstd_Tuple2_df67bd7f;
let mut t_88: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_89: Tstd_Map_3e2222ea;
let mut r_90: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_15.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstd_Tuple2_47456d24;
let mut t_28: Tstd_Tuple2_47456d24;
let mut t_30: u64;
let mut t_31: u64;
let mut t_83: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_84: Tstd_Map_3e2222ea;
let mut t_85: Tstd_Tuple2_32dfedd4;
let mut t_86: Tstrata_types_Json;
v_25 = __f0.clone();
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.expressions_of_object");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_82: Tstd_Tuple2_47456d24;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_76: Tstd_Tuple2_df67bd7f;
let mut t_77: Tstd_Tuple2_10f8778a;
let mut t_78: Arc<Vec<Tstd_Tuple2_10f8778a>>;
{ let __nm_s = t_29.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_43: Tstd_Map_3e2222ea;
let mut t_44: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_45: Tstd_Option_3ee93bd4;
let mut r_54: Tstd_Tuple2_32dfedd4;
let mut r_74: Tstd_Tuple2_32dfedd4;
let mut t_75: Tstrata_types_Json;
v_43 = __f0.clone();
t_44 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_45 = k_std_map_get_a108ffd7_u(t_44, v_43.clone(), __nm_ta47c8abb316740f1());
{ let __nm_s = t_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_46: Tstrata_types_Result_6525f067;
t_46 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_54 = Tstd_Tuple2_32dfedd4 { f_0: t_46, f_1: v_43 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_47: Tstrata_types_Json;
let mut t_48: Arc<String>;
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Tstd_Tuple2_df67bd7f;
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Tstd_Map_3e2222ea;
v_47 = __f0;
t_48 = __nm_cat(a0.clone(), &*{"."});
t_49 = __nm_cat(t_48, &*{t_29.f_0.clone()});
t_50 = __nm_cat(t_49, &*{".default"});
t_51 = k_strata_substrate_product_text_to_ast_6607c626_u(v_47, t_50);
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_std_map_insert_a965dc39_u(t_52, v_43, __nm_ta47c8abb316740f1(), t_51.f_1);
r_54 = Tstd_Tuple2_32dfedd4 { f_0: t_51.f_0, f_1: t_53 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_54.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_56: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_57: Tstd_Option_3ee93bd4;
let mut r_66: Tstd_Tuple2_32dfedd4;
let mut r_71: Tstd_Tuple2_32dfedd4;
t_56 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_57 = k_std_map_get_a108ffd7_u(t_56, r_54.f_1.clone(), __nm_t2a76eab95a78aef3());
{ let __nm_s = t_57;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_58: Tstrata_types_Result_6525f067;
t_58 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_66 = Tstd_Tuple2_32dfedd4 { f_0: t_58, f_1: r_54.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_59: Tstrata_types_Json;
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Tstd_Tuple2_df67bd7f;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_65: Tstd_Map_3e2222ea;
v_59 = __f0;
t_60 = __nm_cat(a0.clone(), &*{"."});
t_61 = __nm_cat(t_60, &*{t_29.f_0.clone()});
t_62 = __nm_cat(t_61, &*{".read"});
t_63 = k_strata_substrate_product_text_to_ast_6607c626_u(v_59, t_62);
t_64 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_65 = k_std_map_insert_a965dc39_u(t_64, r_54.f_1, __nm_t2a76eab95a78aef3(), t_63.f_1);
r_66 = Tstd_Tuple2_32dfedd4 { f_0: t_63.f_0, f_1: t_65 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_66.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_68: Tstrata_types_Result_6525f067;
t_68 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_71 = Tstd_Tuple2_32dfedd4 { f_0: t_68, f_1: r_66.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Tstrata_types_Result_6525f067;
v_69 = __f0;
t_70 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_69)) };
r_71 = Tstd_Tuple2_32dfedd4 { f_0: t_70, f_1: r_66.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_74 = r_71;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_72: Arc<String>;
let mut t_73: Tstrata_types_Result_6525f067;
v_72 = __f0;
t_73 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_72)) };
r_74 = Tstd_Tuple2_32dfedd4 { f_0: t_73, f_1: r_54.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_75 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_74.f_1)) };
r_76 = Tstd_Tuple2_df67bd7f { f_0: r_74.f_0, f_1: t_75 };
}
_ => {
let mut t_34: Tstrata_types_Result_6525f067;
t_34 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_76 = Tstd_Tuple2_df67bd7f { f_0: t_34, f_1: t_29.f_1 };
}
}
}
t_77 = Tstd_Tuple2_10f8778a { f_0: t_29.f_0, f_1: r_76.f_1 };
t_78 = { let mut __t = t_28.f_1; let __v = t_77; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_82 = Tstd_Tuple2_47456d24 { f_0: r_76.f_0, f_1: t_78 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_79: Arc<String>;
let mut t_80: Tstrata_types_Result_6525f067;
let mut t_81: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_79 = __f0;
t_80 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_79)) };
t_81 = { let mut __t = t_28.f_1; let __v = t_29; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_82 = Tstd_Tuple2_47456d24 { f_0: t_80, f_1: t_81 };
}
_ => {
__nm_trap();
}
}
}
t_28 = r_82;
t_30 = (t_30).wrapping_add(1u64);
}
t_83 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_84 = k_std_map_of_entries_4c8f995d_u(t_83, t_28.f_1);
t_85 = Tstd_Tuple2_32dfedd4 { f_0: t_28.f_0, f_1: t_84 };
t_86 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_85.f_1)) };
r_87 = Tstd_Tuple2_df67bd7f { f_0: t_85.f_0, f_1: t_86 };
}
_ => {
let mut t_16: Tstrata_types_Result_6525f067;
t_16 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_87 = Tstd_Tuple2_df67bd7f { f_0: t_16, f_1: v_15 };
}
}
}
t_88 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_89 = k_std_map_insert_a965dc39_u(t_88, v_11, __nm_tfb57c70901b14bad(), r_87.f_1);
r_90 = Tstd_Tuple2_32dfedd4 { f_0: r_87.f_0, f_1: t_89 };
return r_90;
}

pub fn k_strata_substrate_product_expressions_of__6b3d4d6b_l_0_o2(mut r_90: Tstd_Tuple2_32dfedd4, mut a0: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_92: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_93: Tstd_Option_3ee93bd4;
let mut r_150: Tstd_Tuple2_32dfedd4;
let mut r_155: Tstd_Tuple2_32dfedd4;
let mut r_158: Tstd_Tuple2_32dfedd4;
t_92 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_93 = k_std_map_get_a108ffd7_u(t_92, r_90.f_1.clone(), __nm_tb76ab85461c70eb3());
{ let __nm_s = t_93;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_94: Tstrata_types_Result_6525f067;
t_94 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_150 = Tstd_Tuple2_32dfedd4 { f_0: t_94, f_1: r_90.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_95: Tstrata_types_Json;
let mut r_147: Tstd_Tuple2_df67bd7f;
let mut t_148: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_149: Tstd_Map_3e2222ea;
v_95 = __f0;
{ let __nm_s = v_95.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_105: Tstd_Map_3e2222ea;
let mut t_106: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_107: Tstd_Tuple2_47456d24;
let mut t_108: Tstd_Tuple2_47456d24;
let mut t_110: u64;
let mut t_111: u64;
let mut t_143: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_144: Tstd_Map_3e2222ea;
let mut t_145: Tstd_Tuple2_32dfedd4;
let mut t_146: Tstrata_types_Json;
v_105 = __f0.clone();
t_106 = k_std_map_entries_cdcfb600(v_105);
t_107 = k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15();
t_108 = t_107;
t_110 = 0u64;
t_111 = (t_106.len() as u64);
'l_L_112: loop {
__nm_tick("strata.substrate.product.expressions_of_object");
let mut t_109: Tstd_Tuple2_10f8778a;
let mut r_142: Tstd_Tuple2_47456d24;
if ((((t_110) >= (t_111)) as u8)) != 0 {
break 'l_L_112;
} else {
}
t_109 = t_106[__nm_ix(t_110)].clone();
{ let __nm_s = t_108.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_136: Tstd_Tuple2_df67bd7f;
let mut t_137: Tstd_Tuple2_10f8778a;
let mut t_138: Arc<Vec<Tstd_Tuple2_10f8778a>>;
{ let __nm_s = t_109.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_123: Tstd_Map_3e2222ea;
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Tstd_Option_3ee93bd4;
let mut r_134: Tstd_Tuple2_32dfedd4;
let mut t_135: Tstrata_types_Json;
v_123 = __f0.clone();
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_std_map_get_a108ffd7_u(t_124, v_123.clone(), __nm_tfb4ab9dc95bbb5e5());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_126: Tstrata_types_Result_6525f067;
t_126 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_134 = Tstd_Tuple2_32dfedd4 { f_0: t_126, f_1: v_123 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_127: Tstrata_types_Json;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Tstd_Tuple2_df67bd7f;
let mut t_132: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_133: Tstd_Map_3e2222ea;
v_127 = __f0;
t_128 = __nm_cat(a0.clone(), &*{"."});
t_129 = __nm_cat(t_128, &*{t_109.f_0.clone()});
t_130 = __nm_cat(t_129, &*{".expr"});
t_131 = k_strata_substrate_product_text_to_ast_6607c626_u(v_127, t_130);
t_132 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_133 = k_std_map_insert_a965dc39_u(t_132, v_123, __nm_tfb4ab9dc95bbb5e5(), t_131.f_1);
r_134 = Tstd_Tuple2_32dfedd4 { f_0: t_131.f_0, f_1: t_133 };
}
_ => {
__nm_trap();
}
}
}
t_135 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_134.f_1)) };
r_136 = Tstd_Tuple2_df67bd7f { f_0: r_134.f_0, f_1: t_135 };
}
_ => {
let mut t_114: Tstrata_types_Result_6525f067;
t_114 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_136 = Tstd_Tuple2_df67bd7f { f_0: t_114, f_1: t_109.f_1 };
}
}
}
t_137 = Tstd_Tuple2_10f8778a { f_0: t_109.f_0, f_1: r_136.f_1 };
t_138 = { let mut __t = t_108.f_1; let __v = t_137; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_142 = Tstd_Tuple2_47456d24 { f_0: r_136.f_0, f_1: t_138 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_139: Arc<String>;
let mut t_140: Tstrata_types_Result_6525f067;
let mut t_141: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_139 = __f0;
t_140 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_139)) };
t_141 = { let mut __t = t_108.f_1; let __v = t_109; __nm_push("strata.substrate.product.expressions_of_object", &mut __t, __v); __t };
r_142 = Tstd_Tuple2_47456d24 { f_0: t_140, f_1: t_141 };
}
_ => {
__nm_trap();
}
}
}
t_108 = r_142;
t_110 = (t_110).wrapping_add(1u64);
}
t_143 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_144 = k_std_map_of_entries_4c8f995d_u(t_143, t_108.f_1);
t_145 = Tstd_Tuple2_32dfedd4 { f_0: t_108.f_0, f_1: t_144 };
t_146 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_145.f_1)) };
r_147 = Tstd_Tuple2_df67bd7f { f_0: t_145.f_0, f_1: t_146 };
}
_ => {
let mut t_96: Tstrata_types_Result_6525f067;
t_96 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_147 = Tstd_Tuple2_df67bd7f { f_0: t_96, f_1: v_95 };
}
}
}
t_148 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_149 = k_std_map_insert_a965dc39_u(t_148, r_90.f_1, __nm_tb76ab85461c70eb3(), r_147.f_1);
r_150 = Tstd_Tuple2_32dfedd4 { f_0: r_147.f_0, f_1: t_149 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_150.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_152: Tstrata_types_Result_6525f067;
t_152 = k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004();
r_155 = Tstd_Tuple2_32dfedd4 { f_0: t_152, f_1: r_150.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_153: Arc<String>;
let mut t_154: Tstrata_types_Result_6525f067;
v_153 = __f0;
t_154 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_153)) };
r_155 = Tstd_Tuple2_32dfedd4 { f_0: t_154, f_1: r_150.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_158 = r_155;
return r_158;
}

pub fn k_strata_substrate_product_expressions_of__8ceff3a7_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop6");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop6", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop6", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop6", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__8f6a53bf(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__8f6a53bf_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea, k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__8f6a53bf_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_23: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_22: Tstd_Tuple2_df67bd7f;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_t92ae99dd4913747e());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
let mut t_15: Tstrata_types_Json;
t_14 = k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea();
t_15 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_22 = Tstd_Tuple2_df67bd7f { f_0: t_14, f_1: t_15 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_16: Tstrata_types_Json;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Tuple2_df67bd7f;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3e2222ea;
let mut t_21: Tstrata_types_Json;
v_16 = __f0;
t_17 = __nm_cat(a0, &*{".when"});
t_18 = k_strata_substrate_product_text_to_ast_6607c626_u(v_16, t_17);
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_a965dc39_u(t_19, v_11, __nm_t92ae99dd4913747e(), t_18.f_1);
t_21 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_20)) };
r_22 = Tstd_Tuple2_df67bd7f { f_0: t_18.f_0, f_1: t_21 };
}
_ => {
__nm_trap();
}
}
}
r_23 = r_22;
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea();
r_23 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_23;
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

pub fn k_strata_substrate_product_expressions_of__9e906497_k016b0910() -> Tstd_Tuple2_47456d24 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__9e906497_k016b0910, k_strata_substrate_product_expressions_of__9e906497_k016b0910__nm_init)) }

fn k_strata_substrate_product_expressions_of__9e906497_k8f185702__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__9e906497_k8f185702() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__9e906497_k8f185702, k_strata_substrate_product_expressions_of__9e906497_k8f185702__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__9e906497_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_89: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_20: Tstd_Tuple2_32dfedd4;
let mut r_87: Tstd_Tuple2_32dfedd4;
let mut t_88: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_t7e59852307ebb3ab());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
t_14 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_20 = Tstd_Tuple2_32dfedd4 { f_0: t_14, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
let mut t_16: Arc<String>;
let mut t_17: Tstd_Tuple2_df67bd7f;
let mut t_18: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_19: Tstd_Map_3e2222ea;
v_15 = __f0;
t_16 = __nm_cat(a0.clone(), &*{".run_key"});
t_17 = k_strata_substrate_product_text_to_ast_6607c626_u(v_15, t_16);
t_18 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_19 = k_std_map_insert_a965dc39_u(t_18, v_11, __nm_t7e59852307ebb3ab(), t_17.f_1);
r_20 = Tstd_Tuple2_32dfedd4 { f_0: t_17.f_0, f_1: t_19 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_20.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_22: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_23: Tstd_Option_3ee93bd4;
let mut r_79: Tstd_Tuple2_32dfedd4;
let mut r_84: Tstd_Tuple2_32dfedd4;
t_22 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_23 = k_std_map_get_a108ffd7_u(t_22, r_20.f_1.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_23;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_24: Tstrata_types_Result_6525f067;
t_24 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_79 = Tstd_Tuple2_32dfedd4 { f_0: t_24, f_1: r_20.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_25: Tstrata_types_Json;
let mut r_76: Tstd_Tuple2_df67bd7f;
let mut t_77: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_78: Tstd_Map_3e2222ea;
v_25 = __f0;
{ let __nm_s = v_25.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_35: Tstd_Map_3e2222ea;
let mut t_36: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_37: Tstd_Tuple2_47456d24;
let mut t_38: Tstd_Tuple2_47456d24;
let mut t_40: u64;
let mut t_41: u64;
let mut t_72: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_73: Tstd_Map_3e2222ea;
let mut t_74: Tstd_Tuple2_32dfedd4;
let mut t_75: Tstrata_types_Json;
v_35 = __f0.clone();
t_36 = k_std_map_entries_cdcfb600(v_35);
t_37 = k_strata_substrate_product_expressions_of__9e906497_k016b0910();
t_38 = t_37;
t_40 = 0u64;
t_41 = (t_36.len() as u64);
'l_L_42: loop {
__nm_tick("strata.substrate.product.expressions_of_automation");
let mut t_39: Tstd_Tuple2_10f8778a;
let mut r_71: Tstd_Tuple2_47456d24;
if ((((t_40) >= (t_41)) as u8)) != 0 {
break 'l_L_42;
} else {
}
t_39 = t_36[__nm_ix(t_40)].clone();
{ let __nm_s = t_38.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_65: Tstd_Tuple2_df67bd7f;
let mut t_66: Tstd_Tuple2_10f8778a;
let mut t_67: Arc<Vec<Tstd_Tuple2_10f8778a>>;
{ let __nm_s = t_39.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_53: Tstd_Map_3e2222ea;
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Option_3ee93bd4;
let mut r_63: Tstd_Tuple2_32dfedd4;
let mut t_64: Tstrata_types_Json;
v_53 = __f0.clone();
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_get_a108ffd7_u(t_54, v_53.clone(), __nm_t369a0093dee4bc76());
{ let __nm_s = t_55;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_56: Tstrata_types_Result_6525f067;
t_56 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_63 = Tstd_Tuple2_32dfedd4 { f_0: t_56, f_1: v_53 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_57: Tstrata_types_Json;
let mut t_58: Arc<String>;
let mut t_59: Arc<String>;
let mut t_60: Tstd_Tuple2_df67bd7f;
let mut t_61: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_62: Tstd_Map_3e2222ea;
v_57 = __f0;
t_58 = __nm_cat(a0.clone(), &*{"."});
t_59 = __nm_cat(t_58, &*{t_39.f_0.clone()});
t_60 = k_strata_substrate_product_expressions_of__f2894fa0_u(v_57, t_59, 0u8);
t_61 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_62 = k_std_map_insert_a965dc39_u(t_61, v_53, __nm_t369a0093dee4bc76(), t_60.f_1);
r_63 = Tstd_Tuple2_32dfedd4 { f_0: t_60.f_0, f_1: t_62 };
}
_ => {
__nm_trap();
}
}
}
t_64 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_63.f_1)) };
r_65 = Tstd_Tuple2_df67bd7f { f_0: r_63.f_0, f_1: t_64 };
}
_ => {
let mut t_44: Tstrata_types_Result_6525f067;
t_44 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_65 = Tstd_Tuple2_df67bd7f { f_0: t_44, f_1: t_39.f_1 };
}
}
}
t_66 = Tstd_Tuple2_10f8778a { f_0: t_39.f_0, f_1: r_65.f_1 };
t_67 = { let mut __t = t_38.f_1; let __v = t_66; __nm_push("strata.substrate.product.expressions_of_automation", &mut __t, __v); __t };
r_71 = Tstd_Tuple2_47456d24 { f_0: r_65.f_0, f_1: t_67 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_68: Arc<String>;
let mut t_69: Tstrata_types_Result_6525f067;
let mut t_70: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_68 = __f0;
t_69 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_68)) };
t_70 = { let mut __t = t_38.f_1; let __v = t_39; __nm_push("strata.substrate.product.expressions_of_automation", &mut __t, __v); __t };
r_71 = Tstd_Tuple2_47456d24 { f_0: t_69, f_1: t_70 };
}
_ => {
__nm_trap();
}
}
}
t_38 = r_71;
t_40 = (t_40).wrapping_add(1u64);
}
t_72 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_73 = k_std_map_of_entries_4c8f995d_u(t_72, t_38.f_1);
t_74 = Tstd_Tuple2_32dfedd4 { f_0: t_38.f_0, f_1: t_73 };
t_75 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_74.f_1)) };
r_76 = Tstd_Tuple2_df67bd7f { f_0: t_74.f_0, f_1: t_75 };
}
_ => {
let mut t_26: Tstrata_types_Result_6525f067;
t_26 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_76 = Tstd_Tuple2_df67bd7f { f_0: t_26, f_1: v_25 };
}
}
}
t_77 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_78 = k_std_map_insert_a965dc39_u(t_77, r_20.f_1, __nm_t4de8e3d13e892d95(), r_76.f_1);
r_79 = Tstd_Tuple2_32dfedd4 { f_0: r_76.f_0, f_1: t_78 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_79.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_81: Tstrata_types_Result_6525f067;
t_81 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_84 = Tstd_Tuple2_32dfedd4 { f_0: t_81, f_1: r_79.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_82: Arc<String>;
let mut t_83: Tstrata_types_Result_6525f067;
v_82 = __f0;
t_83 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_82)) };
r_84 = Tstd_Tuple2_32dfedd4 { f_0: t_83, f_1: r_79.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_84;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_types_Result_6525f067;
v_85 = __f0;
t_86 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_85)) };
r_87 = Tstd_Tuple2_32dfedd4 { f_0: t_86, f_1: r_20.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_88 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_87.f_1)) };
r_89 = Tstd_Tuple2_df67bd7f { f_0: r_87.f_0, f_1: t_88 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__9e906497_k8f185702();
r_89 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_89;
}

pub fn k_strata_substrate_product_expressions_of__a0398e8e(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__a0398e8e_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f, k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__a0398e8e_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_23: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_21: Tstd_Tuple2_32dfedd4;
let mut t_22: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_tf3f8f96fae6e76bf());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
t_14 = k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f();
r_21 = Tstd_Tuple2_32dfedd4 { f_0: t_14, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Tuple2_df67bd7f;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3e2222ea;
v_15 = __f0;
t_16 = __nm_cat(a0, &*{"."});
t_17 = __nm_cat(t_16, &*{"filter"});
t_18 = k_strata_substrate_product_text_to_ast_6607c626_u(v_15, t_17);
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_a965dc39_u(t_19, v_11, __nm_tf3f8f96fae6e76bf(), t_18.f_1);
r_21 = Tstd_Tuple2_32dfedd4 { f_0: t_18.f_0, f_1: t_20 };
}
_ => {
__nm_trap();
}
}
}
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_21.f_1)) };
r_23 = Tstd_Tuple2_df67bd7f { f_0: r_21.f_0, f_1: t_22 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f();
r_23 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_23;
}

pub fn k_strata_substrate_product_expressions_of__a0c016cb_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop4");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop4", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop4", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop4", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__a46447ed(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__a46447ed_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f, k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_268: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
v_11 = __f0.clone();
r_268 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o0(v_11, a0);
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
r_268 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_268;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o0(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_267: Tstd_Tuple2_df67bd7f;
let mut r_268: Tstd_Tuple2_df67bd7f;
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_t3de53c0c9ec093fd());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_267 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o1(v_11, a0);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_44: Tstrata_types_Json;
v_44 = __f0;
r_267 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o2(v_44, v_11, a0);
}
_ => {
__nm_trap();
}
}
}
r_268 = r_267;
return r_268;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o1(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_14: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_15: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Tuple2_df67bd7f;
let mut r_267: Tstd_Tuple2_df67bd7f;
t_14 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_15 = k_std_map_get_a108ffd7_u(t_14, v_11.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_15;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_16: Tstrata_types_Result_6525f067;
let mut t_17: Tstrata_types_Json;
t_16 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_17 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_43 = Tstd_Tuple2_df67bd7f { f_0: t_16, f_1: t_17 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_18: Tstrata_types_Json;
let mut r_42: Tstd_Tuple2_df67bd7f;
v_18 = __f0;
{ let __nm_s = v_18;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_30: Arc<Vec<Tstrata_types_Json>>;
let mut t_31: Big;
let mut t_32: Tstrata_types_Result_6525f067;
let mut t_33: Tstd_Tuple2_fb7c312f;
let mut t_34: Tstd_Tuple2_fb7c312f;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_36: Tstrata_types_Json;
let mut t_37: Tstd_Map_3e2222ea;
let mut t_38: Tstrata_types_Json;
v_30 = __f0;
t_31 = Big::S(0i64);
t_32 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_33 = Tstd_Tuple2_fb7c312f { f_0: t_32, f_1: v_30 };
t_34 = k_strata_substrate_product_expressions_of__196b24e6_u(a0, t_31, t_33);
t_35 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_36 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_34.f_1)) };
t_37 = k_std_map_insert_a965dc39_u(t_35, v_11, __nm_t4de8e3d13e892d95(), t_36);
t_38 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_37)) };
r_42 = Tstd_Tuple2_df67bd7f { f_0: t_34.f_0, f_1: t_38 };
}
_ => {
let mut t_19: Tstrata_types_Result_6525f067;
let mut t_20: Tstrata_types_Json;
t_19 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_20 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_42 = Tstd_Tuple2_df67bd7f { f_0: t_19, f_1: t_20 };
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
r_267 = r_43;
return r_267;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o2(mut v_44: Tstrata_types_Json, mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_266: Tstd_Tuple2_df67bd7f;
let mut r_267: Tstd_Tuple2_df67bd7f;
{ let __nm_s = v_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_266 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o3(v_11, a0);
}
__nm_Tstrata_types_Json::C1(__f0) => {
r_266 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o4(v_11, a0);
}
__nm_Tstrata_types_Json::C2(__f0) => {
r_266 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o5(v_11, a0);
}
__nm_Tstrata_types_Json::C3(__f0) => {
r_266 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o6(v_11, a0);
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_168: Arc<Vec<Tstrata_types_Json>>;
v_168 = __f0;
r_266 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o7(v_168, a0, v_11);
}
__nm_Tstrata_types_Json::C5(__f0) => {
r_266 = k_strata_substrate_product_expressions_of__a46447ed_l_0_o8(v_11, a0);
}
_ => {
__nm_trap();
}
}
}
r_267 = r_266;
return r_267;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o3(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_74: Tstd_Tuple2_df67bd7f;
let mut r_266: Tstd_Tuple2_df67bd7f;
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_11.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Tstrata_types_Result_6525f067;
let mut t_48: Tstrata_types_Json;
t_47 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_48 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_74 = Tstd_Tuple2_df67bd7f { f_0: t_47, f_1: t_48 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_49: Tstrata_types_Json;
let mut r_73: Tstd_Tuple2_df67bd7f;
v_49 = __f0;
{ let __nm_s = v_49;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_61: Arc<Vec<Tstrata_types_Json>>;
let mut t_62: Big;
let mut t_63: Tstrata_types_Result_6525f067;
let mut t_64: Tstd_Tuple2_fb7c312f;
let mut t_65: Tstd_Tuple2_fb7c312f;
let mut t_66: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_67: Tstrata_types_Json;
let mut t_68: Tstd_Map_3e2222ea;
let mut t_69: Tstrata_types_Json;
v_61 = __f0;
t_62 = Big::S(0i64);
t_63 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_64 = Tstd_Tuple2_fb7c312f { f_0: t_63, f_1: v_61 };
t_65 = k_strata_substrate_product_expressions_of__a7e12bb5_u(a0, t_62, t_64);
t_66 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_67 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_65.f_1)) };
t_68 = k_std_map_insert_a965dc39_u(t_66, v_11, __nm_t4de8e3d13e892d95(), t_67);
t_69 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_68)) };
r_73 = Tstd_Tuple2_df67bd7f { f_0: t_65.f_0, f_1: t_69 };
}
_ => {
let mut t_50: Tstrata_types_Result_6525f067;
let mut t_51: Tstrata_types_Json;
t_50 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_51 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_73 = Tstd_Tuple2_df67bd7f { f_0: t_50, f_1: t_51 };
}
}
}
r_74 = r_73;
}
_ => {
__nm_trap();
}
}
}
r_266 = r_74;
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o4(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_76: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_77: Tstd_Option_3ee93bd4;
let mut r_105: Tstd_Tuple2_df67bd7f;
let mut r_266: Tstd_Tuple2_df67bd7f;
t_76 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_77 = k_std_map_get_a108ffd7_u(t_76, v_11.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_77;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_78: Tstrata_types_Result_6525f067;
let mut t_79: Tstrata_types_Json;
t_78 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_79 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_105 = Tstd_Tuple2_df67bd7f { f_0: t_78, f_1: t_79 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_80: Tstrata_types_Json;
let mut r_104: Tstd_Tuple2_df67bd7f;
v_80 = __f0;
{ let __nm_s = v_80;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_92: Arc<Vec<Tstrata_types_Json>>;
let mut t_93: Big;
let mut t_94: Tstrata_types_Result_6525f067;
let mut t_95: Tstd_Tuple2_fb7c312f;
let mut t_96: Tstd_Tuple2_fb7c312f;
let mut t_97: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_98: Tstrata_types_Json;
let mut t_99: Tstd_Map_3e2222ea;
let mut t_100: Tstrata_types_Json;
v_92 = __f0;
t_93 = Big::S(0i64);
t_94 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_95 = Tstd_Tuple2_fb7c312f { f_0: t_94, f_1: v_92 };
t_96 = k_strata_substrate_product_expressions_of__61a3ed00_u(a0, t_93, t_95);
t_97 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_98 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_96.f_1)) };
t_99 = k_std_map_insert_a965dc39_u(t_97, v_11, __nm_t4de8e3d13e892d95(), t_98);
t_100 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_99)) };
r_104 = Tstd_Tuple2_df67bd7f { f_0: t_96.f_0, f_1: t_100 };
}
_ => {
let mut t_81: Tstrata_types_Result_6525f067;
let mut t_82: Tstrata_types_Json;
t_81 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_82 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_104 = Tstd_Tuple2_df67bd7f { f_0: t_81, f_1: t_82 };
}
}
}
r_105 = r_104;
}
_ => {
__nm_trap();
}
}
}
r_266 = r_105;
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o5(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_108: Tstd_Option_3ee93bd4;
let mut r_136: Tstd_Tuple2_df67bd7f;
let mut r_266: Tstd_Tuple2_df67bd7f;
t_107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_108 = k_std_map_get_a108ffd7_u(t_107, v_11.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_108;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_109: Tstrata_types_Result_6525f067;
let mut t_110: Tstrata_types_Json;
t_109 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_110 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_136 = Tstd_Tuple2_df67bd7f { f_0: t_109, f_1: t_110 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_111: Tstrata_types_Json;
let mut r_135: Tstd_Tuple2_df67bd7f;
v_111 = __f0;
{ let __nm_s = v_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_123: Arc<Vec<Tstrata_types_Json>>;
let mut t_124: Big;
let mut t_125: Tstrata_types_Result_6525f067;
let mut t_126: Tstd_Tuple2_fb7c312f;
let mut t_127: Tstd_Tuple2_fb7c312f;
let mut t_128: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_129: Tstrata_types_Json;
let mut t_130: Tstd_Map_3e2222ea;
let mut t_131: Tstrata_types_Json;
v_123 = __f0;
t_124 = Big::S(0i64);
t_125 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_126 = Tstd_Tuple2_fb7c312f { f_0: t_125, f_1: v_123 };
t_127 = k_strata_substrate_product_expressions_of__58ce6f37_u(a0, t_124, t_126);
t_128 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_129 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_127.f_1)) };
t_130 = k_std_map_insert_a965dc39_u(t_128, v_11, __nm_t4de8e3d13e892d95(), t_129);
t_131 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_130)) };
r_135 = Tstd_Tuple2_df67bd7f { f_0: t_127.f_0, f_1: t_131 };
}
_ => {
let mut t_112: Tstrata_types_Result_6525f067;
let mut t_113: Tstrata_types_Json;
t_112 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_113 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_135 = Tstd_Tuple2_df67bd7f { f_0: t_112, f_1: t_113 };
}
}
}
r_136 = r_135;
}
_ => {
__nm_trap();
}
}
}
r_266 = r_136;
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o6(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_138: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_139: Tstd_Option_3ee93bd4;
let mut r_167: Tstd_Tuple2_df67bd7f;
let mut r_266: Tstd_Tuple2_df67bd7f;
t_138 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_139 = k_std_map_get_a108ffd7_u(t_138, v_11.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_139;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_140: Tstrata_types_Result_6525f067;
let mut t_141: Tstrata_types_Json;
t_140 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_141 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_167 = Tstd_Tuple2_df67bd7f { f_0: t_140, f_1: t_141 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_142: Tstrata_types_Json;
let mut r_166: Tstd_Tuple2_df67bd7f;
v_142 = __f0;
{ let __nm_s = v_142;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_154: Arc<Vec<Tstrata_types_Json>>;
let mut t_155: Big;
let mut t_156: Tstrata_types_Result_6525f067;
let mut t_157: Tstd_Tuple2_fb7c312f;
let mut t_158: Tstd_Tuple2_fb7c312f;
let mut t_159: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_160: Tstrata_types_Json;
let mut t_161: Tstd_Map_3e2222ea;
let mut t_162: Tstrata_types_Json;
v_154 = __f0;
t_155 = Big::S(0i64);
t_156 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_157 = Tstd_Tuple2_fb7c312f { f_0: t_156, f_1: v_154 };
t_158 = k_strata_substrate_product_expressions_of__a0c016cb_u(a0, t_155, t_157);
t_159 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_160 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_158.f_1)) };
t_161 = k_std_map_insert_a965dc39_u(t_159, v_11, __nm_t4de8e3d13e892d95(), t_160);
t_162 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_161)) };
r_166 = Tstd_Tuple2_df67bd7f { f_0: t_158.f_0, f_1: t_162 };
}
_ => {
let mut t_143: Tstrata_types_Result_6525f067;
let mut t_144: Tstrata_types_Json;
t_143 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_144 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_166 = Tstd_Tuple2_df67bd7f { f_0: t_143, f_1: t_144 };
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
r_266 = r_167;
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o7(mut v_168: Arc<Vec<Tstrata_types_Json>>, mut a0: Arc<String>, mut v_11: Tstd_Map_3e2222ea) -> Tstd_Tuple2_df67bd7f {
let mut t_169: Big;
let mut t_170: Tstrata_types_Result_6525f067;
let mut t_171: Tstd_Tuple2_fb7c312f;
let mut t_172: Tstd_Tuple2_fb7c312f;
let mut r_234: Tstd_Tuple2_df67bd7f;
let mut r_266: Tstd_Tuple2_df67bd7f;
t_169 = Big::S(0i64);
t_170 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_171 = Tstd_Tuple2_fb7c312f { f_0: t_170, f_1: v_168 };
t_172 = k_strata_substrate_product_expressions_of__3472f997_u(a0.clone(), t_169, t_171);
{ let __nm_s = t_172.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_174: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_175: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_176: Tstrata_types_Json;
let mut t_177: Tstd_Map_3e2222ea;
let mut t_178: Tstd_Option_3ee93bd4;
let mut r_227: Tstd_Tuple2_df67bd7f;
t_174 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_175 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_176 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_172.f_1.clone())) };
t_177 = k_std_map_insert_a965dc39_u(t_175, v_11.clone(), __nm_t3de53c0c9ec093fd(), t_176);
t_178 = k_std_map_get_a108ffd7_u(t_174, t_177, __nm_t4de8e3d13e892d95());
{ let __nm_s = t_178;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_179: Tstrata_types_Result_6525f067;
let mut t_180: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_181: Tstrata_types_Json;
let mut t_182: Tstd_Map_3e2222ea;
let mut t_183: Tstrata_types_Json;
t_179 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_180 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_181 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_172.f_1)) };
t_182 = k_std_map_insert_a965dc39_u(t_180, v_11, __nm_t3de53c0c9ec093fd(), t_181);
t_183 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_182)) };
r_227 = Tstd_Tuple2_df67bd7f { f_0: t_179, f_1: t_183 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_184: Tstrata_types_Json;
let mut r_226: Tstd_Tuple2_df67bd7f;
v_184 = __f0;
{ let __nm_s = v_184;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_208: Arc<Vec<Tstrata_types_Json>>;
let mut t_209: Big;
let mut t_210: Tstrata_types_Result_6525f067;
let mut t_211: Tstd_Tuple2_fb7c312f;
let mut t_212: Tstd_Tuple2_fb7c312f;
let mut t_213: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_214: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_215: Tstrata_types_Json;
let mut t_216: Tstd_Map_3e2222ea;
let mut t_217: Tstrata_types_Json;
let mut t_218: Tstd_Map_3e2222ea;
let mut t_219: Tstrata_types_Json;
v_208 = __f0;
t_209 = Big::S(0i64);
t_210 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_211 = Tstd_Tuple2_fb7c312f { f_0: t_210, f_1: v_208 };
t_212 = k_strata_substrate_product_expressions_of__8ceff3a7_u(a0, t_209, t_211);
t_213 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_214 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_215 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_172.f_1)) };
t_216 = k_std_map_insert_a965dc39_u(t_214, v_11, __nm_t3de53c0c9ec093fd(), t_215);
t_217 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_212.f_1)) };
t_218 = k_std_map_insert_a965dc39_u(t_213, t_216, __nm_t4de8e3d13e892d95(), t_217);
t_219 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_218)) };
r_226 = Tstd_Tuple2_df67bd7f { f_0: t_212.f_0, f_1: t_219 };
}
_ => {
let mut t_185: Tstrata_types_Result_6525f067;
let mut t_186: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_187: Tstrata_types_Json;
let mut t_188: Tstd_Map_3e2222ea;
let mut t_189: Tstrata_types_Json;
t_185 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_186 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_187 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_172.f_1)) };
t_188 = k_std_map_insert_a965dc39_u(t_186, v_11, __nm_t3de53c0c9ec093fd(), t_187);
t_189 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_188)) };
r_226 = Tstd_Tuple2_df67bd7f { f_0: t_185, f_1: t_189 };
}
}
}
r_227 = r_226;
}
_ => {
__nm_trap();
}
}
}
r_234 = r_227;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_228: Arc<String>;
let mut t_229: Tstrata_types_Result_6525f067;
let mut t_230: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_231: Tstrata_types_Json;
let mut t_232: Tstd_Map_3e2222ea;
let mut t_233: Tstrata_types_Json;
v_228 = __f0;
t_229 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_228)) };
t_230 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_231 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_172.f_1)) };
t_232 = k_std_map_insert_a965dc39_u(t_230, v_11, __nm_t3de53c0c9ec093fd(), t_231);
t_233 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_232)) };
r_234 = Tstd_Tuple2_df67bd7f { f_0: t_229, f_1: t_233 };
}
_ => {
__nm_trap();
}
}
}
r_266 = r_234;
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__a46447ed_l_0_o8(mut v_11: Tstd_Map_3e2222ea, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_236: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_237: Tstd_Option_3ee93bd4;
let mut r_265: Tstd_Tuple2_df67bd7f;
let mut r_266: Tstd_Tuple2_df67bd7f;
t_236 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_237 = k_std_map_get_a108ffd7_u(t_236, v_11.clone(), __nm_t4de8e3d13e892d95());
{ let __nm_s = t_237;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_238: Tstrata_types_Result_6525f067;
let mut t_239: Tstrata_types_Json;
t_238 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_239 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_265 = Tstd_Tuple2_df67bd7f { f_0: t_238, f_1: t_239 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_240: Tstrata_types_Json;
let mut r_264: Tstd_Tuple2_df67bd7f;
v_240 = __f0;
{ let __nm_s = v_240;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_252: Arc<Vec<Tstrata_types_Json>>;
let mut t_253: Big;
let mut t_254: Tstrata_types_Result_6525f067;
let mut t_255: Tstd_Tuple2_fb7c312f;
let mut t_256: Tstd_Tuple2_fb7c312f;
let mut t_257: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_258: Tstrata_types_Json;
let mut t_259: Tstd_Map_3e2222ea;
let mut t_260: Tstrata_types_Json;
v_252 = __f0;
t_253 = Big::S(0i64);
t_254 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_255 = Tstd_Tuple2_fb7c312f { f_0: t_254, f_1: v_252 };
t_256 = k_strata_substrate_product_expressions_of__66733446_u(a0, t_253, t_255);
t_257 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_258 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_256.f_1)) };
t_259 = k_std_map_insert_a965dc39_u(t_257, v_11, __nm_t4de8e3d13e892d95(), t_258);
t_260 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_259)) };
r_264 = Tstd_Tuple2_df67bd7f { f_0: t_256.f_0, f_1: t_260 };
}
_ => {
let mut t_241: Tstrata_types_Result_6525f067;
let mut t_242: Tstrata_types_Json;
t_241 = k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f();
t_242 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_11)) };
r_264 = Tstd_Tuple2_df67bd7f { f_0: t_241, f_1: t_242 };
}
}
}
r_265 = r_264;
}
_ => {
__nm_trap();
}
}
}
r_266 = r_265;
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__a7e12bb5_u(mut a0: Arc<String>, mut a1: Big, mut a2: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
'l_tail: loop {
__nm_tick("strata.substrate.product.expressions_of_operation/loop1");
let mut t_0: Big;
let mut t_1: u8;
let mut r_18: Tstd_Tuple2_fb7c312f;
t_0 = __nm_bofu((((a2.f_1.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstd_Tuple2_df67bd7f;
let mut t_9: Big;
let mut t_10: Arc<Vec<Tstrata_types_Json>>;
let mut x_11: Tstd_Tuple2_fb7c312f;
let mut r_14: u8;
let mut r_17: Tstd_Tuple2_fb7c312f;
x_2 = a2.f_1;
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop1", &*{"array: out of bounds"});
} else {
}
x_4 = x_2[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
t_5 = __nm_cat(a0.clone(), &*{".step "});
t_6 = __nm_bdec(a1.clone());
t_7 = __nm_cat(t_5, &*{t_6});
t_8 = k_strata_substrate_product_expressions_of__f2894fa0_u(x_4, t_7, 1u8);
t_9 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_9, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_operation/loop1", &*{"array: out of bounds"});
} else {
}
t_10 = { let mut __t = x_2; let __i = __nm_ix(((__nm_btos(a1.clone())) as u64)); let __v = t_8.f_1; __nm_set("strata.substrate.product.expressions_of_operation/loop1", &mut __t, __i, __v); __t };
x_11 = Tstd_Tuple2_fb7c312f { f_0: t_8.f_0, f_1: t_10 };
{ let __nm_s = x_11.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_14 = 1u8;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
r_14 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_14) != 0 {
let mut t_15: Big;
let mut t_16: Big;
let mut tcp_a0: Arc<String>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_fb7c312f;
t_15 = Big::S(1i64);
t_16 = __nm_badd(a1, t_15);
tcp_a0 = a0;
tcp_a1 = t_16;
tcp_a2 = x_11;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_17 = x_11;
}
r_18 = r_17;
} else {
r_18 = a2;
}
return r_18;
}
}

pub fn k_strata_substrate_product_expressions_of__ad0ccc06(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__ad0ccc06_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049, k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__ad0ccc06_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_23: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_21: Tstd_Tuple2_32dfedd4;
let mut t_22: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_taac851aa4442229d());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
t_14 = k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049();
r_21 = Tstd_Tuple2_32dfedd4 { f_0: t_14, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Tuple2_df67bd7f;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3e2222ea;
v_15 = __f0;
t_16 = __nm_cat(a0, &*{"."});
t_17 = __nm_cat(t_16, &*{"condition"});
t_18 = k_strata_substrate_product_text_to_ast_6607c626_u(v_15, t_17);
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_a965dc39_u(t_19, v_11, __nm_taac851aa4442229d(), t_18.f_1);
r_21 = Tstd_Tuple2_32dfedd4 { f_0: t_18.f_0, f_1: t_20 };
}
_ => {
__nm_trap();
}
}
}
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_21.f_1)) };
r_23 = Tstd_Tuple2_df67bd7f { f_0: r_21.f_0, f_1: t_22 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049();
r_23 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_23;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>, mut a2: u8) -> Tstd_Tuple2_df67bd7f {
let mut r_1180: Tstd_Tuple2_df67bd7f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_9: Tstd_Map_3e2222ea;
v_9 = __f0.clone();
r_1180 = k_strata_substrate_product_expressions_of__f2894fa0_u_o0(v_9, a2, a1);
}
_ => {
let mut t_0: Tstrata_types_Result_6525f067;
t_0 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1180 = Tstd_Tuple2_df67bd7f { f_0: t_0, f_1: a0 };
}
}
}
return r_1180;
}

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0, k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0__nm_init)) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926__nm_init() -> Tstd_Tuple2_fb7c312f {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstrata_types_Json>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstrata_types_Json>::new());
return Tstd_Tuple2_fb7c312f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926() -> Tstd_Tuple2_fb7c312f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926, k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926__nm_init)) }

fn k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb__nm_init() -> Tstd_Tuple2_47456d24 {
let mut t_0: Tstrata_types_Result_6525f067;
let mut t_1: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_0 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
t_1 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
return Tstd_Tuple2_47456d24 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb() -> Tstd_Tuple2_47456d24 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb, k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o0(mut v_9: Tstd_Map_3e2222ea, mut a2: u8, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_10: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_11: Tstd_Tuple2_47456d24;
let mut t_12: Tstd_Tuple2_47456d24;
let mut t_14: u64;
let mut t_15: u64;
let mut t_1176: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1177: Tstd_Map_3e2222ea;
let mut t_1178: Tstd_Tuple2_32dfedd4;
let mut t_1179: Tstrata_types_Json;
let mut r_1180: Tstd_Tuple2_df67bd7f;
t_10 = k_std_map_entries_cdcfb600(v_9);
t_11 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_12 = t_11;
t_14 = 0u64;
t_15 = (t_10.len() as u64);
'l_L_16: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_13: Tstd_Tuple2_10f8778a;
let mut r_1175: Tstd_Tuple2_47456d24;
if ((((t_14) >= (t_15)) as u8)) != 0 {
break 'l_L_16;
} else {
}
t_13 = t_10[__nm_ix(t_14)].clone();
{ let __nm_s = t_12.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_1175 = k_strata_substrate_product_expressions_of__f2894fa0_u_o1(t_13, a2, a1.clone(), t_12);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1172: Arc<String>;
let mut t_1173: Tstrata_types_Result_6525f067;
let mut t_1174: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_1172 = __f0.clone();
t_1173 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1172)) };
t_1174 = { let mut __t = t_12.f_1; let __v = t_13; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1175 = Tstd_Tuple2_47456d24 { f_0: t_1173, f_1: t_1174 };
}
_ => {
__nm_trap();
}
}
}
t_12 = r_1175;
t_14 = (t_14).wrapping_add(1u64);
}
t_1176 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1177 = k_std_map_of_entries_4c8f995d_u(t_1176, t_12.f_1);
t_1178 = Tstd_Tuple2_32dfedd4 { f_0: t_12.f_0, f_1: t_1177 };
t_1179 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_1178.f_1)) };
r_1180 = Tstd_Tuple2_df67bd7f { f_0: t_1178.f_0, f_1: t_1179 };
return r_1180;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o1(mut t_13: Tstd_Tuple2_10f8778a, mut a2: u8, mut a1: Arc<String>, mut t_12: Tstd_Tuple2_47456d24) -> Tstd_Tuple2_47456d24 {
let mut r_1169: Tstd_Tuple2_df67bd7f;
let mut t_1170: Tstd_Tuple2_10f8778a;
let mut t_1171: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut r_1175: Tstd_Tuple2_47456d24;
{ let __nm_s = t_13.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_27: Tstd_Map_3e2222ea;
v_27 = __f0.clone();
r_1169 = k_strata_substrate_product_expressions_of__f2894fa0_u_o2(a2, t_13.clone(), v_27, a1);
}
_ => {
let mut t_18: Tstrata_types_Result_6525f067;
t_18 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1169 = Tstd_Tuple2_df67bd7f { f_0: t_18, f_1: t_13.f_1 };
}
}
}
t_1170 = Tstd_Tuple2_10f8778a { f_0: t_13.f_0, f_1: r_1169.f_1 };
t_1171 = { let mut __t = t_12.f_1; let __v = t_1170; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1175 = Tstd_Tuple2_47456d24 { f_0: r_1169.f_0, f_1: t_1171 };
return r_1175;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o10(mut v_63: Arc<Vec<Tstrata_types_Json>>, mut t_69: Big, mut a1: Arc<String>, mut t_68: Tstd_Tuple2_fb7c312f) -> Tstd_Tuple2_fb7c312f {
let mut t_74: Big;
let mut t_75: Tstrata_types_Json;
let mut r_182: Tstd_Tuple2_df67bd7f;
let mut t_183: Arc<Vec<Tstrata_types_Json>>;
let mut r_189: Tstd_Tuple2_fb7c312f;
t_74 = __nm_bofu((((v_63.len() as u64)) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (__nm_ble(t_74, t_69.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_75 = v_63[__nm_ix(((__nm_btos(t_69.clone())) as u64))].clone();
{ let __nm_s = t_75;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_95: Tstd_Map_3e2222ea;
let mut t_96: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_97: Tstd_Option_3ee93bd4;
let mut r_145: Tstd_Tuple2_32dfedd4;
let mut r_180: Tstd_Tuple2_32dfedd4;
let mut t_181: Tstrata_types_Json;
v_95 = __f0;
t_96 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_97 = k_std_map_get_a108ffd7_u(t_96, v_95.clone(), __nm_t1040e350f8141b2e());
{ let __nm_s = t_97;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_98: Tstrata_types_Result_6525f067;
t_98 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_145 = Tstd_Tuple2_32dfedd4 { f_0: t_98, f_1: v_95 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_99: Tstrata_types_Json;
let mut r_142: Tstd_Tuple2_df67bd7f;
let mut t_143: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_144: Tstd_Map_3e2222ea;
v_99 = __f0;
{ let __nm_s = v_99.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_109: Tstd_Map_3e2222ea;
let mut t_110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_111: Tstd_Option_3ee93bd4;
let mut r_140: Tstd_Tuple2_32dfedd4;
let mut t_141: Tstrata_types_Json;
v_109 = __f0.clone();
t_110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_111 = k_std_map_get_a108ffd7_u(t_110, v_109.clone(), __nm_t2251846ea946e2a7());
{ let __nm_s = t_111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_112: Tstrata_types_Result_6525f067;
t_112 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_140 = Tstd_Tuple2_32dfedd4 { f_0: t_112, f_1: v_109 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_113: Tstrata_types_Json;
let mut r_137: Tstd_Tuple2_df67bd7f;
let mut t_138: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_139: Tstd_Map_3e2222ea;
v_113 = __f0;
{ let __nm_s = v_113.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_123: Tstd_Map_3e2222ea;
let mut t_124: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_125: Tstd_Option_3ee93bd4;
let mut r_135: Tstd_Tuple2_32dfedd4;
let mut t_136: Tstrata_types_Json;
v_123 = __f0.clone();
t_124 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_125 = k_std_map_get_a108ffd7_u(t_124, v_123.clone(), __nm_tc53076276e0c0460());
{ let __nm_s = t_125;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_126: Tstrata_types_Result_6525f067;
t_126 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_135 = Tstd_Tuple2_32dfedd4 { f_0: t_126, f_1: v_123 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_127: Tstrata_types_Json;
let mut t_128: Arc<String>;
let mut t_129: Arc<String>;
let mut t_130: Arc<String>;
let mut t_131: Arc<String>;
let mut t_132: Tstd_Tuple2_df67bd7f;
let mut t_133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_134: Tstd_Map_3e2222ea;
v_127 = __f0;
t_128 = __nm_cat(a1.clone(), &*{".leg "});
t_129 = __nm_bdec(t_69.clone());
t_130 = __nm_cat(t_128, &*{t_129});
t_131 = __nm_cat(t_130, &*{".owner"});
t_132 = k_strata_substrate_product_text_to_ast_6607c626_u(v_127, t_131);
t_133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_134 = k_std_map_insert_a965dc39_u(t_133, v_123, __nm_tc53076276e0c0460(), t_132.f_1);
r_135 = Tstd_Tuple2_32dfedd4 { f_0: t_132.f_0, f_1: t_134 };
}
_ => {
__nm_trap();
}
}
}
t_136 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_135.f_1)) };
r_137 = Tstd_Tuple2_df67bd7f { f_0: r_135.f_0, f_1: t_136 };
}
_ => {
let mut t_114: Tstrata_types_Result_6525f067;
t_114 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_137 = Tstd_Tuple2_df67bd7f { f_0: t_114, f_1: v_113 };
}
}
}
t_138 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_139 = k_std_map_insert_a965dc39_u(t_138, v_109, __nm_t2251846ea946e2a7(), r_137.f_1);
r_140 = Tstd_Tuple2_32dfedd4 { f_0: r_137.f_0, f_1: t_139 };
}
_ => {
__nm_trap();
}
}
}
t_141 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_140.f_1)) };
r_142 = Tstd_Tuple2_df67bd7f { f_0: r_140.f_0, f_1: t_141 };
}
_ => {
let mut t_100: Tstrata_types_Result_6525f067;
t_100 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_142 = Tstd_Tuple2_df67bd7f { f_0: t_100, f_1: v_99 };
}
}
}
t_143 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_144 = k_std_map_insert_a965dc39_u(t_143, v_95, __nm_t1040e350f8141b2e(), r_142.f_1);
r_145 = Tstd_Tuple2_32dfedd4 { f_0: r_142.f_0, f_1: t_144 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_145.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_147: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_148: Tstd_Option_3ee93bd4;
let mut r_157: Tstd_Tuple2_32dfedd4;
let mut r_177: Tstd_Tuple2_32dfedd4;
t_147 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_148 = k_std_map_get_a108ffd7_u(t_147, r_145.f_1.clone(), __nm_t75419ae57e4af79c());
{ let __nm_s = t_148;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_149: Tstrata_types_Result_6525f067;
t_149 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_157 = Tstd_Tuple2_32dfedd4 { f_0: t_149, f_1: r_145.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_150: Tstrata_types_Json;
let mut t_151: Arc<String>;
let mut t_152: Arc<String>;
let mut t_153: Arc<String>;
let mut t_154: Tstd_Tuple2_df67bd7f;
let mut t_155: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_156: Tstd_Map_3e2222ea;
v_150 = __f0;
t_151 = __nm_cat(a1.clone(), &*{".leg "});
t_152 = __nm_bdec(t_69.clone());
t_153 = __nm_cat(t_151, &*{t_152});
t_154 = k_strata_substrate_product_text_to_ast_6607c626_u(v_150, t_153);
t_155 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_156 = k_std_map_insert_a965dc39_u(t_155, r_145.f_1, __nm_t75419ae57e4af79c(), t_154.f_1);
r_157 = Tstd_Tuple2_32dfedd4 { f_0: t_154.f_0, f_1: t_156 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_157.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_159: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_160: Tstd_Option_3ee93bd4;
let mut r_169: Tstd_Tuple2_32dfedd4;
let mut r_174: Tstd_Tuple2_32dfedd4;
t_159 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_160 = k_std_map_get_a108ffd7_u(t_159, r_157.f_1.clone(), __nm_tbc88312ff8400cb2());
{ let __nm_s = t_160;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_161: Tstrata_types_Result_6525f067;
t_161 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_169 = Tstd_Tuple2_32dfedd4 { f_0: t_161, f_1: r_157.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_162: Tstrata_types_Json;
let mut t_163: Arc<String>;
let mut t_164: Arc<String>;
let mut t_165: Arc<String>;
let mut t_166: Tstd_Tuple2_df67bd7f;
let mut t_167: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_168: Tstd_Map_3e2222ea;
v_162 = __f0;
t_163 = __nm_cat(a1, &*{".leg "});
t_164 = __nm_bdec(t_69);
t_165 = __nm_cat(t_163, &*{t_164});
t_166 = k_strata_substrate_product_text_to_ast_6607c626_u(v_162, t_165);
t_167 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_168 = k_std_map_insert_a965dc39_u(t_167, r_157.f_1, __nm_tbc88312ff8400cb2(), t_166.f_1);
r_169 = Tstd_Tuple2_32dfedd4 { f_0: t_166.f_0, f_1: t_168 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_169.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_171: Tstrata_types_Result_6525f067;
t_171 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_174 = Tstd_Tuple2_32dfedd4 { f_0: t_171, f_1: r_169.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_172: Arc<String>;
let mut t_173: Tstrata_types_Result_6525f067;
v_172 = __f0;
t_173 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_172)) };
r_174 = Tstd_Tuple2_32dfedd4 { f_0: t_173, f_1: r_169.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_177 = r_174;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_175: Arc<String>;
let mut t_176: Tstrata_types_Result_6525f067;
v_175 = __f0;
t_176 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_175)) };
r_177 = Tstd_Tuple2_32dfedd4 { f_0: t_176, f_1: r_157.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_180 = r_177;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_178: Arc<String>;
let mut t_179: Tstrata_types_Result_6525f067;
v_178 = __f0;
t_179 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_178)) };
r_180 = Tstd_Tuple2_32dfedd4 { f_0: t_179, f_1: r_145.f_1 };
}
_ => {
__nm_trap();
}
}
}
t_181 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_180.f_1)) };
r_182 = Tstd_Tuple2_df67bd7f { f_0: r_180.f_0, f_1: t_181 };
}
_ => {
let mut t_76: Tstrata_types_Result_6525f067;
let mut t_77: Big;
let mut t_78: Tstrata_types_Json;
t_76 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
t_77 = __nm_bofu((((v_63.len() as u64)) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (__nm_ble(t_77, t_69.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_78 = {v_63}[__nm_ix(((__nm_btos(t_69)) as u64))].clone();
r_182 = Tstd_Tuple2_df67bd7f { f_0: t_76, f_1: t_78 };
}
}
}
t_183 = { let mut __t = t_68.f_1; let __v = r_182.f_1; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_189 = Tstd_Tuple2_fb7c312f { f_0: r_182.f_0, f_1: t_183 };
return r_189;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o11(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_205: u8;
let mut r_785: Tstd_Tuple2_32dfedd4;
let mut r_786: Tstd_Tuple2_32dfedd4;
t_205 = __nm_seq(&*{t_13.f_0.clone()}, &*{"ReverseLedgerTransaction"});
if (t_205) != 0 {
r_785 = k_strata_substrate_product_expressions_of__f2894fa0_u_o12(v_27, a1);
} else {
r_785 = k_strata_substrate_product_expressions_of__f2894fa0_u_o13(t_13, v_27, a1);
}
r_786 = r_785;
return r_786;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o12(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_206: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_207: Tstd_Option_3ee93bd4;
let mut r_213: Tstd_Tuple2_32dfedd4;
let mut r_218: Tstd_Tuple2_32dfedd4;
let mut r_785: Tstd_Tuple2_32dfedd4;
t_206 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_207 = k_std_map_get_a108ffd7_u(t_206, v_27.clone(), __nm_tc4522a444aceff5b());
{ let __nm_s = t_207;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_208: Tstrata_types_Result_6525f067;
t_208 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_213 = Tstd_Tuple2_32dfedd4 { f_0: t_208, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_209: Tstrata_types_Json;
let mut t_210: Tstd_Tuple2_df67bd7f;
let mut t_211: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_212: Tstd_Map_3e2222ea;
v_209 = __f0;
t_210 = k_strata_substrate_product_text_to_ast_6607c626_u(v_209, a1);
t_211 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_212 = k_std_map_insert_a965dc39_u(t_211, v_27, __nm_tc4522a444aceff5b(), t_210.f_1);
r_213 = Tstd_Tuple2_32dfedd4 { f_0: t_210.f_0, f_1: t_212 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_213.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_215: Tstrata_types_Result_6525f067;
t_215 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_218 = Tstd_Tuple2_32dfedd4 { f_0: t_215, f_1: r_213.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_216: Arc<String>;
let mut t_217: Tstrata_types_Result_6525f067;
v_216 = __f0;
t_217 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_216)) };
r_218 = Tstd_Tuple2_32dfedd4 { f_0: t_217, f_1: r_213.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_785 = r_218;
return r_785;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o13(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_219: u8;
let mut r_784: Tstd_Tuple2_32dfedd4;
let mut r_785: Tstd_Tuple2_32dfedd4;
t_219 = __nm_seq(&*{t_13.f_0.clone()}, &*{"Branch"});
if (t_219) != 0 {
r_784 = k_strata_substrate_product_expressions_of__f2894fa0_u_o14(v_27, a1);
} else {
r_784 = k_strata_substrate_product_expressions_of__f2894fa0_u_o17(t_13, v_27, a1);
}
r_785 = r_784;
return r_785;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o14(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_220: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_221: Tstd_Option_3ee93bd4;
let mut r_266: Tstd_Tuple2_32dfedd4;
let mut r_367: Tstd_Tuple2_32dfedd4;
let mut r_784: Tstd_Tuple2_32dfedd4;
t_220 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_221 = k_std_map_get_a108ffd7_u(t_220, v_27.clone(), __nm_t75b150e36b0729a2());
{ let __nm_s = t_221;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_222: Tstrata_types_Result_6525f067;
t_222 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_266 = Tstd_Tuple2_32dfedd4 { f_0: t_222, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_223: Tstrata_types_Json;
v_223 = __f0;
r_266 = k_strata_substrate_product_expressions_of__f2894fa0_u_o15(v_223, a1.clone(), v_27);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_266.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_367 = k_strata_substrate_product_expressions_of__f2894fa0_u_o16(r_266, a1);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_365: Arc<String>;
let mut t_366: Tstrata_types_Result_6525f067;
v_365 = __f0.clone();
t_366 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_365)) };
r_367 = Tstd_Tuple2_32dfedd4 { f_0: t_366, f_1: r_266.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_784 = r_367;
return r_784;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o15(mut v_223: Tstrata_types_Json, mut a1: Arc<String>, mut v_27: Tstd_Map_3e2222ea) -> Tstd_Tuple2_32dfedd4 {
let mut r_263: Tstd_Tuple2_df67bd7f;
let mut t_264: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_265: Tstd_Map_3e2222ea;
let mut r_266: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_223.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_233: Tstd_Map_3e2222ea;
let mut t_234: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_235: Tstd_Option_3ee93bd4;
let mut r_261: Tstd_Tuple2_32dfedd4;
let mut t_262: Tstrata_types_Json;
v_233 = __f0.clone();
t_234 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_235 = k_std_map_get_a108ffd7_u(t_234, v_233.clone(), __nm_t7630958b9f95a915());
{ let __nm_s = t_235;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_236: Tstrata_types_Result_6525f067;
t_236 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_261 = Tstd_Tuple2_32dfedd4 { f_0: t_236, f_1: v_233 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_237: Tstrata_types_Json;
let mut r_258: Tstd_Tuple2_df67bd7f;
let mut t_259: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_260: Tstd_Map_3e2222ea;
v_237 = __f0;
{ let __nm_s = v_237.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_247: Tstd_Map_3e2222ea;
let mut t_248: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_249: Tstd_Option_3ee93bd4;
let mut r_256: Tstd_Tuple2_32dfedd4;
let mut t_257: Tstrata_types_Json;
v_247 = __f0.clone();
t_248 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_249 = k_std_map_get_a108ffd7_u(t_248, v_247.clone(), __nm_tfb4ab9dc95bbb5e5());
{ let __nm_s = t_249;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_250: Tstrata_types_Result_6525f067;
t_250 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_256 = Tstd_Tuple2_32dfedd4 { f_0: t_250, f_1: v_247 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_251: Tstrata_types_Json;
let mut t_252: Arc<String>;
let mut t_253: Tstd_Tuple2_df67bd7f;
let mut t_254: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_255: Tstd_Map_3e2222ea;
v_251 = __f0;
t_252 = __nm_cat(a1, &*{".test"});
t_253 = k_strata_substrate_product_text_to_ast_6607c626_u(v_251, t_252);
t_254 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_255 = k_std_map_insert_a965dc39_u(t_254, v_247, __nm_tfb4ab9dc95bbb5e5(), t_253.f_1);
r_256 = Tstd_Tuple2_32dfedd4 { f_0: t_253.f_0, f_1: t_255 };
}
_ => {
__nm_trap();
}
}
}
t_257 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_256.f_1)) };
r_258 = Tstd_Tuple2_df67bd7f { f_0: r_256.f_0, f_1: t_257 };
}
_ => {
let mut t_238: Tstrata_types_Result_6525f067;
t_238 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_258 = Tstd_Tuple2_df67bd7f { f_0: t_238, f_1: v_237 };
}
}
}
t_259 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_260 = k_std_map_insert_a965dc39_u(t_259, v_233, __nm_t7630958b9f95a915(), r_258.f_1);
r_261 = Tstd_Tuple2_32dfedd4 { f_0: r_258.f_0, f_1: t_260 };
}
_ => {
__nm_trap();
}
}
}
t_262 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_261.f_1)) };
r_263 = Tstd_Tuple2_df67bd7f { f_0: r_261.f_0, f_1: t_262 };
}
_ => {
let mut t_224: Tstrata_types_Result_6525f067;
t_224 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_263 = Tstd_Tuple2_df67bd7f { f_0: t_224, f_1: v_223 };
}
}
}
t_264 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_265 = k_std_map_insert_a965dc39_u(t_264, v_27, __nm_t75b150e36b0729a2(), r_263.f_1);
r_266 = Tstd_Tuple2_32dfedd4 { f_0: r_263.f_0, f_1: t_265 };
return r_266;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o16(mut r_266: Tstd_Tuple2_32dfedd4, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_268: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_269: Tstd_Option_3ee93bd4;
let mut r_311: Tstd_Tuple2_32dfedd4;
let mut r_364: Tstd_Tuple2_32dfedd4;
let mut r_367: Tstd_Tuple2_32dfedd4;
t_268 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_269 = k_std_map_get_a108ffd7_u(t_268, r_266.f_1.clone(), __nm_t5a7fabf7feff0fcb());
{ let __nm_s = t_269;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_270: Tstrata_types_Result_6525f067;
t_270 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_311 = Tstd_Tuple2_32dfedd4 { f_0: t_270, f_1: r_266.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_271: Tstrata_types_Json;
let mut r_308: Tstd_Tuple2_df67bd7f;
let mut t_309: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_310: Tstd_Map_3e2222ea;
v_271 = __f0;
{ let __nm_s = v_271.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_279: Arc<Vec<Tstrata_types_Json>>;
let mut t_280: Big;
let mut t_281: Big;
let mut t_282: Arc<Vec<Big>>;
let mut t_283: Tstd_Tuple2_fb7c312f;
let mut t_284: Tstd_Tuple2_fb7c312f;
let mut t_286: u64;
let mut t_287: u64;
let mut t_305: Tstrata_types_Json;
v_279 = __f0.clone();
t_280 = Big::S(0i64);
t_281 = __nm_bofu((((v_279.len() as u64)) as u128));
t_282 = k_std_array_range_b5e8a0dd_u(t_280, t_281);
t_283 = k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926();
t_284 = t_283;
t_286 = 0u64;
t_287 = (t_282.len() as u64);
'l_L_288: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_285: Big;
let mut r_304: Tstd_Tuple2_fb7c312f;
if ((((t_286) >= (t_287)) as u8)) != 0 {
break 'l_L_288;
} else {
}
t_285 = t_282[__nm_ix(t_286)].clone();
{ let __nm_s = t_284.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_290: Big;
let mut t_291: Tstrata_types_Json;
let mut t_292: Arc<String>;
let mut t_293: Arc<String>;
let mut t_294: Arc<String>;
let mut t_295: Arc<String>;
let mut t_296: Arc<String>;
let mut t_297: Tstd_Tuple2_df67bd7f;
let mut t_298: Arc<Vec<Tstrata_types_Json>>;
t_290 = __nm_bofu((((v_279.len() as u64)) as u128));
if (((__nm_blt(t_285.clone(), Big::S(0i64))) | (__nm_ble(t_290, t_285.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_291 = v_279[__nm_ix(((__nm_btos(t_285.clone())) as u64))].clone();
t_292 = __nm_cat(a1.clone(), &*{"."});
t_293 = __nm_cat(t_292, &*{"matched"});
t_294 = __nm_cat(t_293, &*{" "});
t_295 = __nm_bdec(t_285);
t_296 = __nm_cat(t_294, &*{t_295});
t_297 = k_strata_substrate_product_expressions_of__f2894fa0_u(t_291, t_296, 1u8);
t_298 = { let mut __t = t_284.f_1; let __v = t_297.f_1; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_304 = Tstd_Tuple2_fb7c312f { f_0: t_297.f_0, f_1: t_298 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_299: Arc<String>;
let mut t_300: Tstrata_types_Result_6525f067;
let mut t_301: Big;
let mut t_302: Tstrata_types_Json;
let mut t_303: Arc<Vec<Tstrata_types_Json>>;
v_299 = __f0;
t_300 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_299)) };
t_301 = __nm_bofu((((v_279.len() as u64)) as u128));
if (((__nm_blt(t_285.clone(), Big::S(0i64))) | (__nm_ble(t_301, t_285.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_302 = v_279[__nm_ix(((__nm_btos(t_285)) as u64))].clone();
t_303 = { let mut __t = t_284.f_1; let __v = t_302; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_304 = Tstd_Tuple2_fb7c312f { f_0: t_300, f_1: t_303 };
}
_ => {
__nm_trap();
}
}
}
t_284 = r_304;
t_286 = (t_286).wrapping_add(1u64);
}
t_305 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_284.f_1)) };
r_308 = Tstd_Tuple2_df67bd7f { f_0: t_284.f_0, f_1: t_305 };
}
_ => {
let mut t_272: Tstrata_types_Result_6525f067;
t_272 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_308 = Tstd_Tuple2_df67bd7f { f_0: t_272, f_1: v_271 };
}
}
}
t_309 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_310 = k_std_map_insert_a965dc39_u(t_309, r_266.f_1, __nm_t5a7fabf7feff0fcb(), r_308.f_1);
r_311 = Tstd_Tuple2_32dfedd4 { f_0: r_308.f_0, f_1: t_310 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_311.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_313: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_314: Tstd_Option_3ee93bd4;
let mut r_356: Tstd_Tuple2_32dfedd4;
let mut r_361: Tstd_Tuple2_32dfedd4;
t_313 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_314 = k_std_map_get_a108ffd7_u(t_313, r_311.f_1.clone(), __nm_te4ee4efa794e6db5());
{ let __nm_s = t_314;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_315: Tstrata_types_Result_6525f067;
t_315 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_356 = Tstd_Tuple2_32dfedd4 { f_0: t_315, f_1: r_311.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_316: Tstrata_types_Json;
let mut r_353: Tstd_Tuple2_df67bd7f;
let mut t_354: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_355: Tstd_Map_3e2222ea;
v_316 = __f0;
{ let __nm_s = v_316.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_324: Arc<Vec<Tstrata_types_Json>>;
let mut t_325: Big;
let mut t_326: Big;
let mut t_327: Arc<Vec<Big>>;
let mut t_328: Tstd_Tuple2_fb7c312f;
let mut t_329: Tstd_Tuple2_fb7c312f;
let mut t_331: u64;
let mut t_332: u64;
let mut t_350: Tstrata_types_Json;
v_324 = __f0.clone();
t_325 = Big::S(0i64);
t_326 = __nm_bofu((((v_324.len() as u64)) as u128));
t_327 = k_std_array_range_b5e8a0dd_u(t_325, t_326);
t_328 = k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926();
t_329 = t_328;
t_331 = 0u64;
t_332 = (t_327.len() as u64);
'l_L_333: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_330: Big;
let mut r_349: Tstd_Tuple2_fb7c312f;
if ((((t_331) >= (t_332)) as u8)) != 0 {
break 'l_L_333;
} else {
}
t_330 = t_327[__nm_ix(t_331)].clone();
{ let __nm_s = t_329.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_335: Big;
let mut t_336: Tstrata_types_Json;
let mut t_337: Arc<String>;
let mut t_338: Arc<String>;
let mut t_339: Arc<String>;
let mut t_340: Arc<String>;
let mut t_341: Arc<String>;
let mut t_342: Tstd_Tuple2_df67bd7f;
let mut t_343: Arc<Vec<Tstrata_types_Json>>;
t_335 = __nm_bofu((((v_324.len() as u64)) as u128));
if (((__nm_blt(t_330.clone(), Big::S(0i64))) | (__nm_ble(t_335, t_330.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_336 = v_324[__nm_ix(((__nm_btos(t_330.clone())) as u64))].clone();
t_337 = __nm_cat(a1.clone(), &*{"."});
t_338 = __nm_cat(t_337, &*{"unmatched"});
t_339 = __nm_cat(t_338, &*{" "});
t_340 = __nm_bdec(t_330);
t_341 = __nm_cat(t_339, &*{t_340});
t_342 = k_strata_substrate_product_expressions_of__f2894fa0_u(t_336, t_341, 1u8);
t_343 = { let mut __t = t_329.f_1; let __v = t_342.f_1; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_349 = Tstd_Tuple2_fb7c312f { f_0: t_342.f_0, f_1: t_343 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_344: Arc<String>;
let mut t_345: Tstrata_types_Result_6525f067;
let mut t_346: Big;
let mut t_347: Tstrata_types_Json;
let mut t_348: Arc<Vec<Tstrata_types_Json>>;
v_344 = __f0;
t_345 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_344)) };
t_346 = __nm_bofu((((v_324.len() as u64)) as u128));
if (((__nm_blt(t_330.clone(), Big::S(0i64))) | (__nm_ble(t_346, t_330.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_347 = v_324[__nm_ix(((__nm_btos(t_330)) as u64))].clone();
t_348 = { let mut __t = t_329.f_1; let __v = t_347; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_349 = Tstd_Tuple2_fb7c312f { f_0: t_345, f_1: t_348 };
}
_ => {
__nm_trap();
}
}
}
t_329 = r_349;
t_331 = (t_331).wrapping_add(1u64);
}
t_350 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_329.f_1)) };
r_353 = Tstd_Tuple2_df67bd7f { f_0: t_329.f_0, f_1: t_350 };
}
_ => {
let mut t_317: Tstrata_types_Result_6525f067;
t_317 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_353 = Tstd_Tuple2_df67bd7f { f_0: t_317, f_1: v_316 };
}
}
}
t_354 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_355 = k_std_map_insert_a965dc39_u(t_354, r_311.f_1, __nm_te4ee4efa794e6db5(), r_353.f_1);
r_356 = Tstd_Tuple2_32dfedd4 { f_0: r_353.f_0, f_1: t_355 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_356.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_358: Tstrata_types_Result_6525f067;
t_358 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_361 = Tstd_Tuple2_32dfedd4 { f_0: t_358, f_1: r_356.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_359: Arc<String>;
let mut t_360: Tstrata_types_Result_6525f067;
v_359 = __f0;
t_360 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_359)) };
r_361 = Tstd_Tuple2_32dfedd4 { f_0: t_360, f_1: r_356.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_364 = r_361;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_362: Arc<String>;
let mut t_363: Tstrata_types_Result_6525f067;
v_362 = __f0;
t_363 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_362)) };
r_364 = Tstd_Tuple2_32dfedd4 { f_0: t_363, f_1: r_311.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_367 = r_364;
return r_367;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o17(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_368: u8;
let mut r_783: Tstd_Tuple2_32dfedd4;
let mut r_784: Tstd_Tuple2_32dfedd4;
t_368 = __nm_seq(&*{t_13.f_0.clone()}, &*{"CreateRecord"});
if (t_368) != 0 {
r_783 = k_strata_substrate_product_expressions_of__f2894fa0_u_o18(v_27, a1);
} else {
r_783 = k_strata_substrate_product_expressions_of__f2894fa0_u_o19(t_13, v_27, a1);
}
r_784 = r_783;
return r_784;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o18(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_369: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_370: Tstd_Option_3ee93bd4;
let mut r_409: Tstd_Tuple2_32dfedd4;
let mut r_414: Tstd_Tuple2_32dfedd4;
let mut r_783: Tstd_Tuple2_32dfedd4;
t_369 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_370 = k_std_map_get_a108ffd7_u(t_369, v_27.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_370;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_371: Tstrata_types_Result_6525f067;
t_371 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_409 = Tstd_Tuple2_32dfedd4 { f_0: t_371, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_372: Tstrata_types_Json;
let mut r_406: Tstd_Tuple2_df67bd7f;
let mut t_407: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_408: Tstd_Map_3e2222ea;
v_372 = __f0;
{ let __nm_s = v_372.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_382: Tstd_Map_3e2222ea;
let mut t_383: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_384: Tstd_Tuple2_47456d24;
let mut t_385: Tstd_Tuple2_47456d24;
let mut t_387: u64;
let mut t_388: u64;
let mut t_402: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_403: Tstd_Map_3e2222ea;
let mut t_404: Tstd_Tuple2_32dfedd4;
let mut t_405: Tstrata_types_Json;
v_382 = __f0.clone();
t_383 = k_std_map_entries_cdcfb600(v_382);
t_384 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_385 = t_384;
t_387 = 0u64;
t_388 = (t_383.len() as u64);
'l_L_389: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_386: Tstd_Tuple2_10f8778a;
let mut r_401: Tstd_Tuple2_47456d24;
if ((((t_387) >= (t_388)) as u8)) != 0 {
break 'l_L_389;
} else {
}
t_386 = t_383[__nm_ix(t_387)].clone();
{ let __nm_s = t_385.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_391: Arc<String>;
let mut t_392: Arc<String>;
let mut t_393: Arc<String>;
let mut t_394: Arc<String>;
let mut t_395: Tstd_Tuple2_df67bd7f;
let mut t_396: Tstd_Tuple2_10f8778a;
let mut t_397: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_391 = __nm_cat(a1.clone(), &*{"."});
t_392 = __nm_cat(t_391, &*{"fields"});
t_393 = __nm_cat(t_392, &*{"."});
t_394 = __nm_cat(t_393, &*{t_386.f_0.clone()});
t_395 = k_strata_substrate_product_text_to_ast_6607c626_u(t_386.f_1, t_394);
t_396 = Tstd_Tuple2_10f8778a { f_0: t_386.f_0, f_1: t_395.f_1 };
t_397 = { let mut __t = t_385.f_1; let __v = t_396; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_401 = Tstd_Tuple2_47456d24 { f_0: t_395.f_0, f_1: t_397 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_398: Arc<String>;
let mut t_399: Tstrata_types_Result_6525f067;
let mut t_400: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_398 = __f0;
t_399 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_398)) };
t_400 = { let mut __t = t_385.f_1; let __v = t_386; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_401 = Tstd_Tuple2_47456d24 { f_0: t_399, f_1: t_400 };
}
_ => {
__nm_trap();
}
}
}
t_385 = r_401;
t_387 = (t_387).wrapping_add(1u64);
}
t_402 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_403 = k_std_map_of_entries_4c8f995d_u(t_402, t_385.f_1);
t_404 = Tstd_Tuple2_32dfedd4 { f_0: t_385.f_0, f_1: t_403 };
t_405 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_404.f_1)) };
r_406 = Tstd_Tuple2_df67bd7f { f_0: t_404.f_0, f_1: t_405 };
}
_ => {
let mut t_373: Tstrata_types_Result_6525f067;
t_373 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_406 = Tstd_Tuple2_df67bd7f { f_0: t_373, f_1: v_372 };
}
}
}
t_407 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_408 = k_std_map_insert_a965dc39_u(t_407, v_27, __nm_tfb57c70901b14bad(), r_406.f_1);
r_409 = Tstd_Tuple2_32dfedd4 { f_0: r_406.f_0, f_1: t_408 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_409.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_411: Tstrata_types_Result_6525f067;
t_411 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_414 = Tstd_Tuple2_32dfedd4 { f_0: t_411, f_1: r_409.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_412: Arc<String>;
let mut t_413: Tstrata_types_Result_6525f067;
v_412 = __f0;
t_413 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_412)) };
r_414 = Tstd_Tuple2_32dfedd4 { f_0: t_413, f_1: r_409.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_783 = r_414;
return r_783;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o19(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_415: u8;
let mut r_782: Tstd_Tuple2_32dfedd4;
let mut r_783: Tstd_Tuple2_32dfedd4;
t_415 = __nm_seq(&*{t_13.f_0.clone()}, &*{"UpdateRecord"});
if (t_415) != 0 {
r_782 = k_strata_substrate_product_expressions_of__f2894fa0_u_o20(v_27, a1);
} else {
r_782 = k_strata_substrate_product_expressions_of__f2894fa0_u_o21(t_13, v_27, a1);
}
r_783 = r_782;
return r_783;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o2(mut a2: u8, mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_1167: Tstd_Tuple2_32dfedd4;
let mut t_1168: Tstrata_types_Json;
let mut r_1169: Tstd_Tuple2_df67bd7f;
if (a2) != 0 {
r_1167 = k_strata_substrate_product_expressions_of__f2894fa0_u_o3(t_13, v_27, a1);
} else {
r_1167 = k_strata_substrate_product_expressions_of__f2894fa0_u_o34(t_13, v_27, a1);
}
t_1168 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_1167.f_1)) };
r_1169 = Tstd_Tuple2_df67bd7f { f_0: r_1167.f_0, f_1: t_1168 };
return r_1169;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o20(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_416: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_417: Tstd_Option_3ee93bd4;
let mut r_425: Tstd_Tuple2_32dfedd4;
let mut r_475: Tstd_Tuple2_32dfedd4;
let mut r_782: Tstd_Tuple2_32dfedd4;
t_416 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_417 = k_std_map_get_a108ffd7_u(t_416, v_27.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_417;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_418: Tstrata_types_Result_6525f067;
t_418 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_425 = Tstd_Tuple2_32dfedd4 { f_0: t_418, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_419: Tstrata_types_Json;
let mut t_420: Arc<String>;
let mut t_421: Arc<String>;
let mut t_422: Tstd_Tuple2_df67bd7f;
let mut t_423: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_424: Tstd_Map_3e2222ea;
v_419 = __f0;
t_420 = __nm_cat(a1.clone(), &*{"."});
t_421 = __nm_cat(t_420, &*{"record"});
t_422 = k_strata_substrate_product_text_to_ast_6607c626_u(v_419, t_421);
t_423 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_424 = k_std_map_insert_a965dc39_u(t_423, v_27, __nm_ta79dc0c08fc9336b(), t_422.f_1);
r_425 = Tstd_Tuple2_32dfedd4 { f_0: t_422.f_0, f_1: t_424 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_425.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_427: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_428: Tstd_Option_3ee93bd4;
let mut r_467: Tstd_Tuple2_32dfedd4;
let mut r_472: Tstd_Tuple2_32dfedd4;
t_427 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_428 = k_std_map_get_a108ffd7_u(t_427, r_425.f_1.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_428;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_429: Tstrata_types_Result_6525f067;
t_429 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_467 = Tstd_Tuple2_32dfedd4 { f_0: t_429, f_1: r_425.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_430: Tstrata_types_Json;
let mut r_464: Tstd_Tuple2_df67bd7f;
let mut t_465: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_466: Tstd_Map_3e2222ea;
v_430 = __f0;
{ let __nm_s = v_430.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_440: Tstd_Map_3e2222ea;
let mut t_441: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_442: Tstd_Tuple2_47456d24;
let mut t_443: Tstd_Tuple2_47456d24;
let mut t_445: u64;
let mut t_446: u64;
let mut t_460: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_461: Tstd_Map_3e2222ea;
let mut t_462: Tstd_Tuple2_32dfedd4;
let mut t_463: Tstrata_types_Json;
v_440 = __f0.clone();
t_441 = k_std_map_entries_cdcfb600(v_440);
t_442 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_443 = t_442;
t_445 = 0u64;
t_446 = (t_441.len() as u64);
'l_L_447: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_444: Tstd_Tuple2_10f8778a;
let mut r_459: Tstd_Tuple2_47456d24;
if ((((t_445) >= (t_446)) as u8)) != 0 {
break 'l_L_447;
} else {
}
t_444 = t_441[__nm_ix(t_445)].clone();
{ let __nm_s = t_443.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_449: Arc<String>;
let mut t_450: Arc<String>;
let mut t_451: Arc<String>;
let mut t_452: Arc<String>;
let mut t_453: Tstd_Tuple2_df67bd7f;
let mut t_454: Tstd_Tuple2_10f8778a;
let mut t_455: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_449 = __nm_cat(a1.clone(), &*{"."});
t_450 = __nm_cat(t_449, &*{"fields"});
t_451 = __nm_cat(t_450, &*{"."});
t_452 = __nm_cat(t_451, &*{t_444.f_0.clone()});
t_453 = k_strata_substrate_product_text_to_ast_6607c626_u(t_444.f_1, t_452);
t_454 = Tstd_Tuple2_10f8778a { f_0: t_444.f_0, f_1: t_453.f_1 };
t_455 = { let mut __t = t_443.f_1; let __v = t_454; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_459 = Tstd_Tuple2_47456d24 { f_0: t_453.f_0, f_1: t_455 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_456: Arc<String>;
let mut t_457: Tstrata_types_Result_6525f067;
let mut t_458: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_456 = __f0;
t_457 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_456)) };
t_458 = { let mut __t = t_443.f_1; let __v = t_444; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_459 = Tstd_Tuple2_47456d24 { f_0: t_457, f_1: t_458 };
}
_ => {
__nm_trap();
}
}
}
t_443 = r_459;
t_445 = (t_445).wrapping_add(1u64);
}
t_460 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_461 = k_std_map_of_entries_4c8f995d_u(t_460, t_443.f_1);
t_462 = Tstd_Tuple2_32dfedd4 { f_0: t_443.f_0, f_1: t_461 };
t_463 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_462.f_1)) };
r_464 = Tstd_Tuple2_df67bd7f { f_0: t_462.f_0, f_1: t_463 };
}
_ => {
let mut t_431: Tstrata_types_Result_6525f067;
t_431 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_464 = Tstd_Tuple2_df67bd7f { f_0: t_431, f_1: v_430 };
}
}
}
t_465 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_466 = k_std_map_insert_a965dc39_u(t_465, r_425.f_1, __nm_tfb57c70901b14bad(), r_464.f_1);
r_467 = Tstd_Tuple2_32dfedd4 { f_0: r_464.f_0, f_1: t_466 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_467.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_469: Tstrata_types_Result_6525f067;
t_469 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_472 = Tstd_Tuple2_32dfedd4 { f_0: t_469, f_1: r_467.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_470: Arc<String>;
let mut t_471: Tstrata_types_Result_6525f067;
v_470 = __f0;
t_471 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_470)) };
r_472 = Tstd_Tuple2_32dfedd4 { f_0: t_471, f_1: r_467.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_475 = r_472;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_473: Arc<String>;
let mut t_474: Tstrata_types_Result_6525f067;
v_473 = __f0;
t_474 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_473)) };
r_475 = Tstd_Tuple2_32dfedd4 { f_0: t_474, f_1: r_425.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_782 = r_475;
return r_782;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o21(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_476: u8;
let mut r_781: Tstd_Tuple2_32dfedd4;
let mut r_782: Tstd_Tuple2_32dfedd4;
t_476 = __nm_seq(&*{t_13.f_0.clone()}, &*{"DeleteRecord"});
if (t_476) != 0 {
r_781 = k_strata_substrate_product_expressions_of__f2894fa0_u_o22(v_27, a1);
} else {
r_781 = k_strata_substrate_product_expressions_of__f2894fa0_u_o23(t_13, v_27, a1);
}
r_782 = r_781;
return r_782;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o22(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_477: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_478: Tstd_Option_3ee93bd4;
let mut r_486: Tstd_Tuple2_32dfedd4;
let mut r_491: Tstd_Tuple2_32dfedd4;
let mut r_781: Tstd_Tuple2_32dfedd4;
t_477 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_478 = k_std_map_get_a108ffd7_u(t_477, v_27.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_478;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_479: Tstrata_types_Result_6525f067;
t_479 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_486 = Tstd_Tuple2_32dfedd4 { f_0: t_479, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_480: Tstrata_types_Json;
let mut t_481: Arc<String>;
let mut t_482: Arc<String>;
let mut t_483: Tstd_Tuple2_df67bd7f;
let mut t_484: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_485: Tstd_Map_3e2222ea;
v_480 = __f0;
t_481 = __nm_cat(a1, &*{"."});
t_482 = __nm_cat(t_481, &*{"record"});
t_483 = k_strata_substrate_product_text_to_ast_6607c626_u(v_480, t_482);
t_484 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_485 = k_std_map_insert_a965dc39_u(t_484, v_27, __nm_ta79dc0c08fc9336b(), t_483.f_1);
r_486 = Tstd_Tuple2_32dfedd4 { f_0: t_483.f_0, f_1: t_485 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_486.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_488: Tstrata_types_Result_6525f067;
t_488 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_491 = Tstd_Tuple2_32dfedd4 { f_0: t_488, f_1: r_486.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_489: Arc<String>;
let mut t_490: Tstrata_types_Result_6525f067;
v_489 = __f0;
t_490 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_489)) };
r_491 = Tstd_Tuple2_32dfedd4 { f_0: t_490, f_1: r_486.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_781 = r_491;
return r_781;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o23(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_492: u8;
let mut r_780: Tstd_Tuple2_32dfedd4;
let mut r_781: Tstd_Tuple2_32dfedd4;
t_492 = __nm_seq(&*{t_13.f_0.clone()}, &*{"PostLedger"});
if (t_492) != 0 {
r_780 = k_strata_substrate_product_expressions_of__f2894fa0_u_o24(v_27, a1);
} else {
r_780 = k_strata_substrate_product_expressions_of__f2894fa0_u_o25(t_13, v_27, a1);
}
r_781 = r_780;
return r_781;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o24(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_493: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_494: Tstd_Option_3ee93bd4;
let mut r_539: Tstd_Tuple2_32dfedd4;
let mut r_586: Tstd_Tuple2_32dfedd4;
let mut r_780: Tstd_Tuple2_32dfedd4;
t_493 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_494 = k_std_map_get_a108ffd7_u(t_493, v_27.clone(), __nm_t1040e350f8141b2e());
{ let __nm_s = t_494;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_495: Tstrata_types_Result_6525f067;
t_495 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_539 = Tstd_Tuple2_32dfedd4 { f_0: t_495, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_496: Tstrata_types_Json;
let mut r_536: Tstd_Tuple2_df67bd7f;
let mut t_537: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_538: Tstd_Map_3e2222ea;
v_496 = __f0;
{ let __nm_s = v_496.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_506: Tstd_Map_3e2222ea;
let mut t_507: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_508: Tstd_Option_3ee93bd4;
let mut r_534: Tstd_Tuple2_32dfedd4;
let mut t_535: Tstrata_types_Json;
v_506 = __f0.clone();
t_507 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_508 = k_std_map_get_a108ffd7_u(t_507, v_506.clone(), __nm_t2251846ea946e2a7());
{ let __nm_s = t_508;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_509: Tstrata_types_Result_6525f067;
t_509 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_534 = Tstd_Tuple2_32dfedd4 { f_0: t_509, f_1: v_506 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_510: Tstrata_types_Json;
let mut r_531: Tstd_Tuple2_df67bd7f;
let mut t_532: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_533: Tstd_Map_3e2222ea;
v_510 = __f0;
{ let __nm_s = v_510.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_520: Tstd_Map_3e2222ea;
let mut t_521: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_522: Tstd_Option_3ee93bd4;
let mut r_529: Tstd_Tuple2_32dfedd4;
let mut t_530: Tstrata_types_Json;
v_520 = __f0.clone();
t_521 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_522 = k_std_map_get_a108ffd7_u(t_521, v_520.clone(), __nm_tc53076276e0c0460());
{ let __nm_s = t_522;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_523: Tstrata_types_Result_6525f067;
t_523 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_529 = Tstd_Tuple2_32dfedd4 { f_0: t_523, f_1: v_520 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_524: Tstrata_types_Json;
let mut t_525: Arc<String>;
let mut t_526: Tstd_Tuple2_df67bd7f;
let mut t_527: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_528: Tstd_Map_3e2222ea;
v_524 = __f0;
t_525 = __nm_cat(a1.clone(), &*{".owner"});
t_526 = k_strata_substrate_product_text_to_ast_6607c626_u(v_524, t_525);
t_527 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_528 = k_std_map_insert_a965dc39_u(t_527, v_520, __nm_tc53076276e0c0460(), t_526.f_1);
r_529 = Tstd_Tuple2_32dfedd4 { f_0: t_526.f_0, f_1: t_528 };
}
_ => {
__nm_trap();
}
}
}
t_530 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_529.f_1)) };
r_531 = Tstd_Tuple2_df67bd7f { f_0: r_529.f_0, f_1: t_530 };
}
_ => {
let mut t_511: Tstrata_types_Result_6525f067;
t_511 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_531 = Tstd_Tuple2_df67bd7f { f_0: t_511, f_1: v_510 };
}
}
}
t_532 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_533 = k_std_map_insert_a965dc39_u(t_532, v_506, __nm_t2251846ea946e2a7(), r_531.f_1);
r_534 = Tstd_Tuple2_32dfedd4 { f_0: r_531.f_0, f_1: t_533 };
}
_ => {
__nm_trap();
}
}
}
t_535 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_534.f_1)) };
r_536 = Tstd_Tuple2_df67bd7f { f_0: r_534.f_0, f_1: t_535 };
}
_ => {
let mut t_497: Tstrata_types_Result_6525f067;
t_497 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_536 = Tstd_Tuple2_df67bd7f { f_0: t_497, f_1: v_496 };
}
}
}
t_537 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_538 = k_std_map_insert_a965dc39_u(t_537, v_27, __nm_t1040e350f8141b2e(), r_536.f_1);
r_539 = Tstd_Tuple2_32dfedd4 { f_0: r_536.f_0, f_1: t_538 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_539.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_541: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_542: Tstd_Option_3ee93bd4;
let mut r_550: Tstd_Tuple2_32dfedd4;
let mut r_583: Tstd_Tuple2_32dfedd4;
t_541 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_542 = k_std_map_get_a108ffd7_u(t_541, r_539.f_1.clone(), __nm_t75419ae57e4af79c());
{ let __nm_s = t_542;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_543: Tstrata_types_Result_6525f067;
t_543 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_550 = Tstd_Tuple2_32dfedd4 { f_0: t_543, f_1: r_539.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_544: Tstrata_types_Json;
let mut t_545: Arc<String>;
let mut t_546: Arc<String>;
let mut t_547: Tstd_Tuple2_df67bd7f;
let mut t_548: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_549: Tstd_Map_3e2222ea;
v_544 = __f0;
t_545 = __nm_cat(a1.clone(), &*{"."});
t_546 = __nm_cat(t_545, &*{"scope"});
t_547 = k_strata_substrate_product_text_to_ast_6607c626_u(v_544, t_546);
t_548 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_549 = k_std_map_insert_a965dc39_u(t_548, r_539.f_1, __nm_t75419ae57e4af79c(), t_547.f_1);
r_550 = Tstd_Tuple2_32dfedd4 { f_0: t_547.f_0, f_1: t_549 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_550.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_552: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_553: Tstd_Option_3ee93bd4;
let mut r_561: Tstd_Tuple2_32dfedd4;
let mut r_580: Tstd_Tuple2_32dfedd4;
t_552 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_553 = k_std_map_get_a108ffd7_u(t_552, r_550.f_1.clone(), __nm_tbc88312ff8400cb2());
{ let __nm_s = t_553;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_554: Tstrata_types_Result_6525f067;
t_554 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_561 = Tstd_Tuple2_32dfedd4 { f_0: t_554, f_1: r_550.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_555: Tstrata_types_Json;
let mut t_556: Arc<String>;
let mut t_557: Arc<String>;
let mut t_558: Tstd_Tuple2_df67bd7f;
let mut t_559: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_560: Tstd_Map_3e2222ea;
v_555 = __f0;
t_556 = __nm_cat(a1.clone(), &*{"."});
t_557 = __nm_cat(t_556, &*{"amount"});
t_558 = k_strata_substrate_product_text_to_ast_6607c626_u(v_555, t_557);
t_559 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_560 = k_std_map_insert_a965dc39_u(t_559, r_550.f_1, __nm_tbc88312ff8400cb2(), t_558.f_1);
r_561 = Tstd_Tuple2_32dfedd4 { f_0: t_558.f_0, f_1: t_560 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_561.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_563: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_564: Tstd_Option_3ee93bd4;
let mut r_572: Tstd_Tuple2_32dfedd4;
let mut r_577: Tstd_Tuple2_32dfedd4;
t_563 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_564 = k_std_map_get_a108ffd7_u(t_563, r_561.f_1.clone(), __nm_tc4522a444aceff5b());
{ let __nm_s = t_564;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_565: Tstrata_types_Result_6525f067;
t_565 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_572 = Tstd_Tuple2_32dfedd4 { f_0: t_565, f_1: r_561.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_566: Tstrata_types_Json;
let mut t_567: Arc<String>;
let mut t_568: Arc<String>;
let mut t_569: Tstd_Tuple2_df67bd7f;
let mut t_570: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_571: Tstd_Map_3e2222ea;
v_566 = __f0;
t_567 = __nm_cat(a1, &*{"."});
t_568 = __nm_cat(t_567, &*{"reference"});
t_569 = k_strata_substrate_product_text_to_ast_6607c626_u(v_566, t_568);
t_570 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_571 = k_std_map_insert_a965dc39_u(t_570, r_561.f_1, __nm_tc4522a444aceff5b(), t_569.f_1);
r_572 = Tstd_Tuple2_32dfedd4 { f_0: t_569.f_0, f_1: t_571 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_572.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_574: Tstrata_types_Result_6525f067;
t_574 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_577 = Tstd_Tuple2_32dfedd4 { f_0: t_574, f_1: r_572.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_575: Arc<String>;
let mut t_576: Tstrata_types_Result_6525f067;
v_575 = __f0;
t_576 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_575)) };
r_577 = Tstd_Tuple2_32dfedd4 { f_0: t_576, f_1: r_572.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_580 = r_577;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_578: Arc<String>;
let mut t_579: Tstrata_types_Result_6525f067;
v_578 = __f0;
t_579 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_578)) };
r_580 = Tstd_Tuple2_32dfedd4 { f_0: t_579, f_1: r_561.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_583 = r_580;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_581: Arc<String>;
let mut t_582: Tstrata_types_Result_6525f067;
v_581 = __f0;
t_582 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_581)) };
r_583 = Tstd_Tuple2_32dfedd4 { f_0: t_582, f_1: r_550.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_586 = r_583;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_584: Arc<String>;
let mut t_585: Tstrata_types_Result_6525f067;
v_584 = __f0;
t_585 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_584)) };
r_586 = Tstd_Tuple2_32dfedd4 { f_0: t_585, f_1: r_539.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_780 = r_586;
return r_780;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o25(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_587: u8;
let mut r_779: Tstd_Tuple2_32dfedd4;
let mut r_780: Tstd_Tuple2_32dfedd4;
t_587 = __nm_seq(&*{t_13.f_0.clone()}, &*{"ReverseLedger"});
if (t_587) != 0 {
r_779 = k_strata_substrate_product_expressions_of__f2894fa0_u_o26(v_27, a1);
} else {
r_779 = k_strata_substrate_product_expressions_of__f2894fa0_u_o27(t_13, v_27, a1);
}
r_780 = r_779;
return r_780;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o26(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_588: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_589: Tstd_Option_3ee93bd4;
let mut r_597: Tstd_Tuple2_32dfedd4;
let mut r_602: Tstd_Tuple2_32dfedd4;
let mut r_779: Tstd_Tuple2_32dfedd4;
t_588 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_589 = k_std_map_get_a108ffd7_u(t_588, v_27.clone(), __nm_tc4522a444aceff5b());
{ let __nm_s = t_589;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_590: Tstrata_types_Result_6525f067;
t_590 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_597 = Tstd_Tuple2_32dfedd4 { f_0: t_590, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_591: Tstrata_types_Json;
let mut t_592: Arc<String>;
let mut t_593: Arc<String>;
let mut t_594: Tstd_Tuple2_df67bd7f;
let mut t_595: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_596: Tstd_Map_3e2222ea;
v_591 = __f0;
t_592 = __nm_cat(a1, &*{"."});
t_593 = __nm_cat(t_592, &*{"reference"});
t_594 = k_strata_substrate_product_text_to_ast_6607c626_u(v_591, t_593);
t_595 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_596 = k_std_map_insert_a965dc39_u(t_595, v_27, __nm_tc4522a444aceff5b(), t_594.f_1);
r_597 = Tstd_Tuple2_32dfedd4 { f_0: t_594.f_0, f_1: t_596 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_597.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_599: Tstrata_types_Result_6525f067;
t_599 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_602 = Tstd_Tuple2_32dfedd4 { f_0: t_599, f_1: r_597.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_600: Arc<String>;
let mut t_601: Tstrata_types_Result_6525f067;
v_600 = __f0;
t_601 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_600)) };
r_602 = Tstd_Tuple2_32dfedd4 { f_0: t_601, f_1: r_597.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_779 = r_602;
return r_779;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o27(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_603: u8;
let mut r_778: Tstd_Tuple2_32dfedd4;
let mut r_779: Tstd_Tuple2_32dfedd4;
t_603 = __nm_seq(&*{t_13.f_0.clone()}, &*{"WriteSetting"});
if (t_603) != 0 {
r_778 = k_strata_substrate_product_expressions_of__f2894fa0_u_o28(v_27, a1);
} else {
r_778 = k_strata_substrate_product_expressions_of__f2894fa0_u_o29(t_13, v_27, a1);
}
r_779 = r_778;
return r_779;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o28(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_604: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_605: Tstd_Option_3ee93bd4;
let mut r_613: Tstd_Tuple2_32dfedd4;
let mut r_618: Tstd_Tuple2_32dfedd4;
let mut r_778: Tstd_Tuple2_32dfedd4;
t_604 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_605 = k_std_map_get_a108ffd7_u(t_604, v_27.clone(), __nm_tb24a5876733d2e89());
{ let __nm_s = t_605;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_606: Tstrata_types_Result_6525f067;
t_606 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_613 = Tstd_Tuple2_32dfedd4 { f_0: t_606, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_607: Tstrata_types_Json;
let mut t_608: Arc<String>;
let mut t_609: Arc<String>;
let mut t_610: Tstd_Tuple2_df67bd7f;
let mut t_611: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_612: Tstd_Map_3e2222ea;
v_607 = __f0;
t_608 = __nm_cat(a1, &*{"."});
t_609 = __nm_cat(t_608, &*{"value"});
t_610 = k_strata_substrate_product_text_to_ast_6607c626_u(v_607, t_609);
t_611 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_612 = k_std_map_insert_a965dc39_u(t_611, v_27, __nm_tb24a5876733d2e89(), t_610.f_1);
r_613 = Tstd_Tuple2_32dfedd4 { f_0: t_610.f_0, f_1: t_612 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_613.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_615: Tstrata_types_Result_6525f067;
t_615 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_618 = Tstd_Tuple2_32dfedd4 { f_0: t_615, f_1: r_613.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_616: Arc<String>;
let mut t_617: Tstrata_types_Result_6525f067;
v_616 = __f0;
t_617 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_616)) };
r_618 = Tstd_Tuple2_32dfedd4 { f_0: t_617, f_1: r_613.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_778 = r_618;
return r_778;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o29(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_619: u8;
let mut r_777: Tstd_Tuple2_32dfedd4;
let mut r_778: Tstd_Tuple2_32dfedd4;
t_619 = __nm_seq(&*{t_13.f_0.clone()}, &*{"SendMail"});
if (t_619) != 0 {
r_777 = k_strata_substrate_product_expressions_of__f2894fa0_u_o30(v_27, a1);
} else {
r_777 = k_strata_substrate_product_expressions_of__f2894fa0_u_o31(t_13, v_27, a1);
}
r_778 = r_777;
return r_778;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o3(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_28: u8;
let mut r_787: Tstd_Tuple2_32dfedd4;
let mut r_1167: Tstd_Tuple2_32dfedd4;
t_28 = __nm_seq(&*{t_13.f_0.clone()}, &*{"FindRecord"});
if (t_28) != 0 {
r_787 = k_strata_substrate_product_expressions_of__f2894fa0_u_o4(v_27, a1);
} else {
r_787 = k_strata_substrate_product_expressions_of__f2894fa0_u_o5(t_13, v_27, a1);
}
r_1167 = r_787;
return r_1167;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o30(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_620: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_621: Tstd_Option_3ee93bd4;
let mut r_629: Tstd_Tuple2_32dfedd4;
let mut r_648: Tstd_Tuple2_32dfedd4;
let mut r_777: Tstd_Tuple2_32dfedd4;
t_620 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_621 = k_std_map_get_a108ffd7_u(t_620, v_27.clone(), __nm_tda228ee5dc576ee3());
{ let __nm_s = t_621;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_622: Tstrata_types_Result_6525f067;
t_622 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_629 = Tstd_Tuple2_32dfedd4 { f_0: t_622, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_623: Tstrata_types_Json;
let mut t_624: Arc<String>;
let mut t_625: Arc<String>;
let mut t_626: Tstd_Tuple2_df67bd7f;
let mut t_627: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_628: Tstd_Map_3e2222ea;
v_623 = __f0;
t_624 = __nm_cat(a1.clone(), &*{"."});
t_625 = __nm_cat(t_624, &*{"to"});
t_626 = k_strata_substrate_product_text_to_ast_6607c626_u(v_623, t_625);
t_627 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_628 = k_std_map_insert_a965dc39_u(t_627, v_27, __nm_tda228ee5dc576ee3(), t_626.f_1);
r_629 = Tstd_Tuple2_32dfedd4 { f_0: t_626.f_0, f_1: t_628 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_629.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_631: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_632: Tstd_Option_3ee93bd4;
let mut r_640: Tstd_Tuple2_32dfedd4;
let mut r_645: Tstd_Tuple2_32dfedd4;
t_631 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_632 = k_std_map_get_a108ffd7_u(t_631, r_629.f_1.clone(), __nm_t8dff35bfa74037b4());
{ let __nm_s = t_632;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_633: Tstrata_types_Result_6525f067;
t_633 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_640 = Tstd_Tuple2_32dfedd4 { f_0: t_633, f_1: r_629.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_634: Tstrata_types_Json;
let mut t_635: Arc<String>;
let mut t_636: Arc<String>;
let mut t_637: Tstd_Tuple2_df67bd7f;
let mut t_638: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_639: Tstd_Map_3e2222ea;
v_634 = __f0;
t_635 = __nm_cat(a1, &*{"."});
t_636 = __nm_cat(t_635, &*{"address"});
t_637 = k_strata_substrate_product_text_to_ast_6607c626_u(v_634, t_636);
t_638 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_639 = k_std_map_insert_a965dc39_u(t_638, r_629.f_1, __nm_t8dff35bfa74037b4(), t_637.f_1);
r_640 = Tstd_Tuple2_32dfedd4 { f_0: t_637.f_0, f_1: t_639 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_640.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_642: Tstrata_types_Result_6525f067;
t_642 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_645 = Tstd_Tuple2_32dfedd4 { f_0: t_642, f_1: r_640.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_643: Arc<String>;
let mut t_644: Tstrata_types_Result_6525f067;
v_643 = __f0;
t_644 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_643)) };
r_645 = Tstd_Tuple2_32dfedd4 { f_0: t_644, f_1: r_640.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_648 = r_645;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_646: Arc<String>;
let mut t_647: Tstrata_types_Result_6525f067;
v_646 = __f0;
t_647 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_646)) };
r_648 = Tstd_Tuple2_32dfedd4 { f_0: t_647, f_1: r_629.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_777 = r_648;
return r_777;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o31(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_649: u8;
let mut r_776: Tstd_Tuple2_32dfedd4;
let mut r_777: Tstd_Tuple2_32dfedd4;
t_649 = __nm_seq(&*{t_13.f_0.clone()}, &*{"CreateNotice"});
if (t_649) != 0 {
r_776 = k_strata_substrate_product_expressions_of__f2894fa0_u_o32(v_27, a1);
} else {
r_776 = k_strata_substrate_product_expressions_of__f2894fa0_u_o33(t_13, v_27, a1);
}
r_777 = r_776;
return r_777;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o32(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_650: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_651: Tstd_Option_3ee93bd4;
let mut r_659: Tstd_Tuple2_32dfedd4;
let mut r_678: Tstd_Tuple2_32dfedd4;
let mut r_776: Tstd_Tuple2_32dfedd4;
t_650 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_651 = k_std_map_get_a108ffd7_u(t_650, v_27.clone(), __nm_tda228ee5dc576ee3());
{ let __nm_s = t_651;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_652: Tstrata_types_Result_6525f067;
t_652 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_659 = Tstd_Tuple2_32dfedd4 { f_0: t_652, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_653: Tstrata_types_Json;
let mut t_654: Arc<String>;
let mut t_655: Arc<String>;
let mut t_656: Tstd_Tuple2_df67bd7f;
let mut t_657: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_658: Tstd_Map_3e2222ea;
v_653 = __f0;
t_654 = __nm_cat(a1.clone(), &*{"."});
t_655 = __nm_cat(t_654, &*{"to"});
t_656 = k_strata_substrate_product_text_to_ast_6607c626_u(v_653, t_655);
t_657 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_658 = k_std_map_insert_a965dc39_u(t_657, v_27, __nm_tda228ee5dc576ee3(), t_656.f_1);
r_659 = Tstd_Tuple2_32dfedd4 { f_0: t_656.f_0, f_1: t_658 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_659.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_661: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_662: Tstd_Option_3ee93bd4;
let mut r_670: Tstd_Tuple2_32dfedd4;
let mut r_675: Tstd_Tuple2_32dfedd4;
t_661 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_662 = k_std_map_get_a108ffd7_u(t_661, r_659.f_1.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_662;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_663: Tstrata_types_Result_6525f067;
t_663 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_670 = Tstd_Tuple2_32dfedd4 { f_0: t_663, f_1: r_659.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_664: Tstrata_types_Json;
let mut t_665: Arc<String>;
let mut t_666: Arc<String>;
let mut t_667: Tstd_Tuple2_df67bd7f;
let mut t_668: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_669: Tstd_Map_3e2222ea;
v_664 = __f0;
t_665 = __nm_cat(a1, &*{"."});
t_666 = __nm_cat(t_665, &*{"record"});
t_667 = k_strata_substrate_product_text_to_ast_6607c626_u(v_664, t_666);
t_668 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_669 = k_std_map_insert_a965dc39_u(t_668, r_659.f_1, __nm_ta79dc0c08fc9336b(), t_667.f_1);
r_670 = Tstd_Tuple2_32dfedd4 { f_0: t_667.f_0, f_1: t_669 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_670.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_672: Tstrata_types_Result_6525f067;
t_672 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_675 = Tstd_Tuple2_32dfedd4 { f_0: t_672, f_1: r_670.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_673: Arc<String>;
let mut t_674: Tstrata_types_Result_6525f067;
v_673 = __f0;
t_674 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_673)) };
r_675 = Tstd_Tuple2_32dfedd4 { f_0: t_674, f_1: r_670.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_678 = r_675;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_676: Arc<String>;
let mut t_677: Tstrata_types_Result_6525f067;
v_676 = __f0;
t_677 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_676)) };
r_678 = Tstd_Tuple2_32dfedd4 { f_0: t_677, f_1: r_659.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_776 = r_678;
return r_776;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o33(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_679: u8;
let mut r_775: Tstd_Tuple2_32dfedd4;
let mut r_776: Tstd_Tuple2_32dfedd4;
t_679 = __nm_seq(&*{t_13.f_0.clone()}, &*{"CallWebhook"});
if (t_679) != 0 {
let mut t_680: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_681: Tstd_Option_3ee93bd4;
let mut r_720: Tstd_Tuple2_32dfedd4;
let mut r_725: Tstd_Tuple2_32dfedd4;
t_680 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_681 = k_std_map_get_a108ffd7_u(t_680, v_27.clone(), __nm_t6873a545fdc434c6());
{ let __nm_s = t_681;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_682: Tstrata_types_Result_6525f067;
t_682 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_720 = Tstd_Tuple2_32dfedd4 { f_0: t_682, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_683: Tstrata_types_Json;
let mut r_717: Tstd_Tuple2_df67bd7f;
let mut t_718: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_719: Tstd_Map_3e2222ea;
v_683 = __f0;
{ let __nm_s = v_683.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_693: Tstd_Map_3e2222ea;
let mut t_694: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_695: Tstd_Tuple2_47456d24;
let mut t_696: Tstd_Tuple2_47456d24;
let mut t_698: u64;
let mut t_699: u64;
let mut t_713: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_714: Tstd_Map_3e2222ea;
let mut t_715: Tstd_Tuple2_32dfedd4;
let mut t_716: Tstrata_types_Json;
v_693 = __f0.clone();
t_694 = k_std_map_entries_cdcfb600(v_693);
t_695 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_696 = t_695;
t_698 = 0u64;
t_699 = (t_694.len() as u64);
'l_L_700: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_697: Tstd_Tuple2_10f8778a;
let mut r_712: Tstd_Tuple2_47456d24;
if ((((t_698) >= (t_699)) as u8)) != 0 {
break 'l_L_700;
} else {
}
t_697 = t_694[__nm_ix(t_698)].clone();
{ let __nm_s = t_696.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_702: Arc<String>;
let mut t_703: Arc<String>;
let mut t_704: Arc<String>;
let mut t_705: Arc<String>;
let mut t_706: Tstd_Tuple2_df67bd7f;
let mut t_707: Tstd_Tuple2_10f8778a;
let mut t_708: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_702 = __nm_cat(a1.clone(), &*{"."});
t_703 = __nm_cat(t_702, &*{"body"});
t_704 = __nm_cat(t_703, &*{"."});
t_705 = __nm_cat(t_704, &*{t_697.f_0.clone()});
t_706 = k_strata_substrate_product_text_to_ast_6607c626_u(t_697.f_1, t_705);
t_707 = Tstd_Tuple2_10f8778a { f_0: t_697.f_0, f_1: t_706.f_1 };
t_708 = { let mut __t = t_696.f_1; let __v = t_707; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_712 = Tstd_Tuple2_47456d24 { f_0: t_706.f_0, f_1: t_708 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_709: Arc<String>;
let mut t_710: Tstrata_types_Result_6525f067;
let mut t_711: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_709 = __f0;
t_710 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_709)) };
t_711 = { let mut __t = t_696.f_1; let __v = t_697; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_712 = Tstd_Tuple2_47456d24 { f_0: t_710, f_1: t_711 };
}
_ => {
__nm_trap();
}
}
}
t_696 = r_712;
t_698 = (t_698).wrapping_add(1u64);
}
t_713 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_714 = k_std_map_of_entries_4c8f995d_u(t_713, t_696.f_1);
t_715 = Tstd_Tuple2_32dfedd4 { f_0: t_696.f_0, f_1: t_714 };
t_716 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_715.f_1)) };
r_717 = Tstd_Tuple2_df67bd7f { f_0: t_715.f_0, f_1: t_716 };
}
_ => {
let mut t_684: Tstrata_types_Result_6525f067;
t_684 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_717 = Tstd_Tuple2_df67bd7f { f_0: t_684, f_1: v_683 };
}
}
}
t_718 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_719 = k_std_map_insert_a965dc39_u(t_718, v_27, __nm_t6873a545fdc434c6(), r_717.f_1);
r_720 = Tstd_Tuple2_32dfedd4 { f_0: r_717.f_0, f_1: t_719 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_720.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_722: Tstrata_types_Result_6525f067;
t_722 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_725 = Tstd_Tuple2_32dfedd4 { f_0: t_722, f_1: r_720.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_723: Arc<String>;
let mut t_724: Tstrata_types_Result_6525f067;
v_723 = __f0;
t_724 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_723)) };
r_725 = Tstd_Tuple2_32dfedd4 { f_0: t_724, f_1: r_720.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_775 = r_725;
} else {
let mut t_726: u8;
let mut r_774: Tstd_Tuple2_32dfedd4;
t_726 = __nm_seq(&*{t_13.f_0.clone()}, &*{"WaitUntil"});
if (t_726) != 0 {
let mut t_727: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_728: Tstd_Option_3ee93bd4;
let mut r_736: Tstd_Tuple2_32dfedd4;
let mut r_741: Tstd_Tuple2_32dfedd4;
t_727 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_728 = k_std_map_get_a108ffd7_u(t_727, v_27.clone(), __nm_tc817a3adc1156a35());
{ let __nm_s = t_728;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_729: Tstrata_types_Result_6525f067;
t_729 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_736 = Tstd_Tuple2_32dfedd4 { f_0: t_729, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_730: Tstrata_types_Json;
let mut t_731: Arc<String>;
let mut t_732: Arc<String>;
let mut t_733: Tstd_Tuple2_df67bd7f;
let mut t_734: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_735: Tstd_Map_3e2222ea;
v_730 = __f0;
t_731 = __nm_cat(a1, &*{"."});
t_732 = __nm_cat(t_731, &*{"at"});
t_733 = k_strata_substrate_product_text_to_ast_6607c626_u(v_730, t_732);
t_734 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_735 = k_std_map_insert_a965dc39_u(t_734, v_27, __nm_tc817a3adc1156a35(), t_733.f_1);
r_736 = Tstd_Tuple2_32dfedd4 { f_0: t_733.f_0, f_1: t_735 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_736.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_738: Tstrata_types_Result_6525f067;
t_738 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_741 = Tstd_Tuple2_32dfedd4 { f_0: t_738, f_1: r_736.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_739: Arc<String>;
let mut t_740: Tstrata_types_Result_6525f067;
v_739 = __f0;
t_740 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_739)) };
r_741 = Tstd_Tuple2_32dfedd4 { f_0: t_740, f_1: r_736.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_774 = r_741;
} else {
let mut t_742: u8;
let mut r_773: Tstd_Tuple2_32dfedd4;
t_742 = __nm_seq(&*{t_13.f_0}, &*{"Branch"});
if (t_742) != 0 {
let mut t_743: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_744: Tstd_Option_3ee93bd4;
let mut r_752: Tstd_Tuple2_32dfedd4;
let mut r_771: Tstd_Tuple2_32dfedd4;
t_743 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_744 = k_std_map_get_a108ffd7_u(t_743, v_27.clone(), __nm_taac851aa4442229d());
{ let __nm_s = t_744;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_745: Tstrata_types_Result_6525f067;
t_745 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_752 = Tstd_Tuple2_32dfedd4 { f_0: t_745, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_746: Tstrata_types_Json;
let mut t_747: Arc<String>;
let mut t_748: Arc<String>;
let mut t_749: Tstd_Tuple2_df67bd7f;
let mut t_750: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_751: Tstd_Map_3e2222ea;
v_746 = __f0;
t_747 = __nm_cat(a1.clone(), &*{"."});
t_748 = __nm_cat(t_747, &*{"condition"});
t_749 = k_strata_substrate_product_text_to_ast_6607c626_u(v_746, t_748);
t_750 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_751 = k_std_map_insert_a965dc39_u(t_750, v_27, __nm_taac851aa4442229d(), t_749.f_1);
r_752 = Tstd_Tuple2_32dfedd4 { f_0: t_749.f_0, f_1: t_751 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_752.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_754: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_755: Tstd_Option_3ee93bd4;
let mut r_763: Tstd_Tuple2_32dfedd4;
let mut r_768: Tstd_Tuple2_32dfedd4;
t_754 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_755 = k_std_map_get_a108ffd7_u(t_754, r_752.f_1.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_755;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_756: Tstrata_types_Result_6525f067;
t_756 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_763 = Tstd_Tuple2_32dfedd4 { f_0: t_756, f_1: r_752.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_757: Tstrata_types_Json;
let mut t_758: Arc<String>;
let mut t_759: Arc<String>;
let mut t_760: Tstd_Tuple2_df67bd7f;
let mut t_761: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_762: Tstd_Map_3e2222ea;
v_757 = __f0;
t_758 = __nm_cat(a1, &*{"."});
t_759 = __nm_cat(t_758, &*{"record"});
t_760 = k_strata_substrate_product_text_to_ast_6607c626_u(v_757, t_759);
t_761 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_762 = k_std_map_insert_a965dc39_u(t_761, r_752.f_1, __nm_ta79dc0c08fc9336b(), t_760.f_1);
r_763 = Tstd_Tuple2_32dfedd4 { f_0: t_760.f_0, f_1: t_762 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_763.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_765: Tstrata_types_Result_6525f067;
t_765 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_768 = Tstd_Tuple2_32dfedd4 { f_0: t_765, f_1: r_763.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_766: Arc<String>;
let mut t_767: Tstrata_types_Result_6525f067;
v_766 = __f0;
t_767 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_766)) };
r_768 = Tstd_Tuple2_32dfedd4 { f_0: t_767, f_1: r_763.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_771 = r_768;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_769: Arc<String>;
let mut t_770: Tstrata_types_Result_6525f067;
v_769 = __f0;
t_770 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_769)) };
r_771 = Tstd_Tuple2_32dfedd4 { f_0: t_770, f_1: r_752.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_773 = r_771;
} else {
let mut t_772: Tstrata_types_Result_6525f067;
t_772 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_773 = Tstd_Tuple2_32dfedd4 { f_0: t_772, f_1: v_27 };
}
r_774 = r_773;
}
r_775 = r_774;
}
r_776 = r_775;
return r_776;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o34(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_788: u8;
let mut r_1166: Tstd_Tuple2_32dfedd4;
let mut r_1167: Tstd_Tuple2_32dfedd4;
t_788 = __nm_seq(&*{t_13.f_0.clone()}, &*{"CreateRecord"});
if (t_788) != 0 {
r_1166 = k_strata_substrate_product_expressions_of__f2894fa0_u_o35(v_27, a1);
} else {
r_1166 = k_strata_substrate_product_expressions_of__f2894fa0_u_o36(t_13, v_27, a1);
}
r_1167 = r_1166;
return r_1167;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o35(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_789: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_790: Tstd_Option_3ee93bd4;
let mut r_829: Tstd_Tuple2_32dfedd4;
let mut r_834: Tstd_Tuple2_32dfedd4;
let mut r_1166: Tstd_Tuple2_32dfedd4;
t_789 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_790 = k_std_map_get_a108ffd7_u(t_789, v_27.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_790;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_791: Tstrata_types_Result_6525f067;
t_791 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_829 = Tstd_Tuple2_32dfedd4 { f_0: t_791, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_792: Tstrata_types_Json;
let mut r_826: Tstd_Tuple2_df67bd7f;
let mut t_827: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_828: Tstd_Map_3e2222ea;
v_792 = __f0;
{ let __nm_s = v_792.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_802: Tstd_Map_3e2222ea;
let mut t_803: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_804: Tstd_Tuple2_47456d24;
let mut t_805: Tstd_Tuple2_47456d24;
let mut t_807: u64;
let mut t_808: u64;
let mut t_822: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_823: Tstd_Map_3e2222ea;
let mut t_824: Tstd_Tuple2_32dfedd4;
let mut t_825: Tstrata_types_Json;
v_802 = __f0.clone();
t_803 = k_std_map_entries_cdcfb600(v_802);
t_804 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_805 = t_804;
t_807 = 0u64;
t_808 = (t_803.len() as u64);
'l_L_809: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_806: Tstd_Tuple2_10f8778a;
let mut r_821: Tstd_Tuple2_47456d24;
if ((((t_807) >= (t_808)) as u8)) != 0 {
break 'l_L_809;
} else {
}
t_806 = t_803[__nm_ix(t_807)].clone();
{ let __nm_s = t_805.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_811: Arc<String>;
let mut t_812: Arc<String>;
let mut t_813: Arc<String>;
let mut t_814: Arc<String>;
let mut t_815: Tstd_Tuple2_df67bd7f;
let mut t_816: Tstd_Tuple2_10f8778a;
let mut t_817: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_811 = __nm_cat(a1.clone(), &*{"."});
t_812 = __nm_cat(t_811, &*{"fields"});
t_813 = __nm_cat(t_812, &*{"."});
t_814 = __nm_cat(t_813, &*{t_806.f_0.clone()});
t_815 = k_strata_substrate_product_text_to_ast_6607c626_u(t_806.f_1, t_814);
t_816 = Tstd_Tuple2_10f8778a { f_0: t_806.f_0, f_1: t_815.f_1 };
t_817 = { let mut __t = t_805.f_1; let __v = t_816; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_821 = Tstd_Tuple2_47456d24 { f_0: t_815.f_0, f_1: t_817 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_818: Arc<String>;
let mut t_819: Tstrata_types_Result_6525f067;
let mut t_820: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_818 = __f0;
t_819 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_818)) };
t_820 = { let mut __t = t_805.f_1; let __v = t_806; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_821 = Tstd_Tuple2_47456d24 { f_0: t_819, f_1: t_820 };
}
_ => {
__nm_trap();
}
}
}
t_805 = r_821;
t_807 = (t_807).wrapping_add(1u64);
}
t_822 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_823 = k_std_map_of_entries_4c8f995d_u(t_822, t_805.f_1);
t_824 = Tstd_Tuple2_32dfedd4 { f_0: t_805.f_0, f_1: t_823 };
t_825 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_824.f_1)) };
r_826 = Tstd_Tuple2_df67bd7f { f_0: t_824.f_0, f_1: t_825 };
}
_ => {
let mut t_793: Tstrata_types_Result_6525f067;
t_793 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_826 = Tstd_Tuple2_df67bd7f { f_0: t_793, f_1: v_792 };
}
}
}
t_827 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_828 = k_std_map_insert_a965dc39_u(t_827, v_27, __nm_tfb57c70901b14bad(), r_826.f_1);
r_829 = Tstd_Tuple2_32dfedd4 { f_0: r_826.f_0, f_1: t_828 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_829.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_831: Tstrata_types_Result_6525f067;
t_831 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_834 = Tstd_Tuple2_32dfedd4 { f_0: t_831, f_1: r_829.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_832: Arc<String>;
let mut t_833: Tstrata_types_Result_6525f067;
v_832 = __f0;
t_833 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_832)) };
r_834 = Tstd_Tuple2_32dfedd4 { f_0: t_833, f_1: r_829.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1166 = r_834;
return r_1166;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o36(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_835: u8;
let mut r_1165: Tstd_Tuple2_32dfedd4;
let mut r_1166: Tstd_Tuple2_32dfedd4;
t_835 = __nm_seq(&*{t_13.f_0.clone()}, &*{"UpdateRecord"});
if (t_835) != 0 {
r_1165 = k_strata_substrate_product_expressions_of__f2894fa0_u_o37(v_27, a1);
} else {
r_1165 = k_strata_substrate_product_expressions_of__f2894fa0_u_o38(t_13, v_27, a1);
}
r_1166 = r_1165;
return r_1166;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o37(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_836: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_837: Tstd_Option_3ee93bd4;
let mut r_845: Tstd_Tuple2_32dfedd4;
let mut r_895: Tstd_Tuple2_32dfedd4;
let mut r_1165: Tstd_Tuple2_32dfedd4;
t_836 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_837 = k_std_map_get_a108ffd7_u(t_836, v_27.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_837;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_838: Tstrata_types_Result_6525f067;
t_838 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_845 = Tstd_Tuple2_32dfedd4 { f_0: t_838, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_839: Tstrata_types_Json;
let mut t_840: Arc<String>;
let mut t_841: Arc<String>;
let mut t_842: Tstd_Tuple2_df67bd7f;
let mut t_843: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_844: Tstd_Map_3e2222ea;
v_839 = __f0;
t_840 = __nm_cat(a1.clone(), &*{"."});
t_841 = __nm_cat(t_840, &*{"record"});
t_842 = k_strata_substrate_product_text_to_ast_6607c626_u(v_839, t_841);
t_843 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_844 = k_std_map_insert_a965dc39_u(t_843, v_27, __nm_ta79dc0c08fc9336b(), t_842.f_1);
r_845 = Tstd_Tuple2_32dfedd4 { f_0: t_842.f_0, f_1: t_844 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_845.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_847: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_848: Tstd_Option_3ee93bd4;
let mut r_887: Tstd_Tuple2_32dfedd4;
let mut r_892: Tstd_Tuple2_32dfedd4;
t_847 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_848 = k_std_map_get_a108ffd7_u(t_847, r_845.f_1.clone(), __nm_tfb57c70901b14bad());
{ let __nm_s = t_848;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_849: Tstrata_types_Result_6525f067;
t_849 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_887 = Tstd_Tuple2_32dfedd4 { f_0: t_849, f_1: r_845.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_850: Tstrata_types_Json;
let mut r_884: Tstd_Tuple2_df67bd7f;
let mut t_885: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_886: Tstd_Map_3e2222ea;
v_850 = __f0;
{ let __nm_s = v_850.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_860: Tstd_Map_3e2222ea;
let mut t_861: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_862: Tstd_Tuple2_47456d24;
let mut t_863: Tstd_Tuple2_47456d24;
let mut t_865: u64;
let mut t_866: u64;
let mut t_880: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_881: Tstd_Map_3e2222ea;
let mut t_882: Tstd_Tuple2_32dfedd4;
let mut t_883: Tstrata_types_Json;
v_860 = __f0.clone();
t_861 = k_std_map_entries_cdcfb600(v_860);
t_862 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_863 = t_862;
t_865 = 0u64;
t_866 = (t_861.len() as u64);
'l_L_867: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_864: Tstd_Tuple2_10f8778a;
let mut r_879: Tstd_Tuple2_47456d24;
if ((((t_865) >= (t_866)) as u8)) != 0 {
break 'l_L_867;
} else {
}
t_864 = t_861[__nm_ix(t_865)].clone();
{ let __nm_s = t_863.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_869: Arc<String>;
let mut t_870: Arc<String>;
let mut t_871: Arc<String>;
let mut t_872: Arc<String>;
let mut t_873: Tstd_Tuple2_df67bd7f;
let mut t_874: Tstd_Tuple2_10f8778a;
let mut t_875: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_869 = __nm_cat(a1.clone(), &*{"."});
t_870 = __nm_cat(t_869, &*{"fields"});
t_871 = __nm_cat(t_870, &*{"."});
t_872 = __nm_cat(t_871, &*{t_864.f_0.clone()});
t_873 = k_strata_substrate_product_text_to_ast_6607c626_u(t_864.f_1, t_872);
t_874 = Tstd_Tuple2_10f8778a { f_0: t_864.f_0, f_1: t_873.f_1 };
t_875 = { let mut __t = t_863.f_1; let __v = t_874; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_879 = Tstd_Tuple2_47456d24 { f_0: t_873.f_0, f_1: t_875 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_876: Arc<String>;
let mut t_877: Tstrata_types_Result_6525f067;
let mut t_878: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_876 = __f0;
t_877 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_876)) };
t_878 = { let mut __t = t_863.f_1; let __v = t_864; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_879 = Tstd_Tuple2_47456d24 { f_0: t_877, f_1: t_878 };
}
_ => {
__nm_trap();
}
}
}
t_863 = r_879;
t_865 = (t_865).wrapping_add(1u64);
}
t_880 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_881 = k_std_map_of_entries_4c8f995d_u(t_880, t_863.f_1);
t_882 = Tstd_Tuple2_32dfedd4 { f_0: t_863.f_0, f_1: t_881 };
t_883 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_882.f_1)) };
r_884 = Tstd_Tuple2_df67bd7f { f_0: t_882.f_0, f_1: t_883 };
}
_ => {
let mut t_851: Tstrata_types_Result_6525f067;
t_851 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_884 = Tstd_Tuple2_df67bd7f { f_0: t_851, f_1: v_850 };
}
}
}
t_885 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_886 = k_std_map_insert_a965dc39_u(t_885, r_845.f_1, __nm_tfb57c70901b14bad(), r_884.f_1);
r_887 = Tstd_Tuple2_32dfedd4 { f_0: r_884.f_0, f_1: t_886 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_887.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_889: Tstrata_types_Result_6525f067;
t_889 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_892 = Tstd_Tuple2_32dfedd4 { f_0: t_889, f_1: r_887.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_890: Arc<String>;
let mut t_891: Tstrata_types_Result_6525f067;
v_890 = __f0;
t_891 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_890)) };
r_892 = Tstd_Tuple2_32dfedd4 { f_0: t_891, f_1: r_887.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_895 = r_892;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_893: Arc<String>;
let mut t_894: Tstrata_types_Result_6525f067;
v_893 = __f0;
t_894 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_893)) };
r_895 = Tstd_Tuple2_32dfedd4 { f_0: t_894, f_1: r_845.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1165 = r_895;
return r_1165;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o38(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_896: u8;
let mut r_1164: Tstd_Tuple2_32dfedd4;
let mut r_1165: Tstd_Tuple2_32dfedd4;
t_896 = __nm_seq(&*{t_13.f_0.clone()}, &*{"DeleteRecord"});
if (t_896) != 0 {
r_1164 = k_strata_substrate_product_expressions_of__f2894fa0_u_o39(v_27, a1);
} else {
r_1164 = k_strata_substrate_product_expressions_of__f2894fa0_u_o40(t_13, v_27, a1);
}
r_1165 = r_1164;
return r_1165;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o39(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_897: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_898: Tstd_Option_3ee93bd4;
let mut r_906: Tstd_Tuple2_32dfedd4;
let mut r_911: Tstd_Tuple2_32dfedd4;
let mut r_1164: Tstd_Tuple2_32dfedd4;
t_897 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_898 = k_std_map_get_a108ffd7_u(t_897, v_27.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_898;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_899: Tstrata_types_Result_6525f067;
t_899 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_906 = Tstd_Tuple2_32dfedd4 { f_0: t_899, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_900: Tstrata_types_Json;
let mut t_901: Arc<String>;
let mut t_902: Arc<String>;
let mut t_903: Tstd_Tuple2_df67bd7f;
let mut t_904: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_905: Tstd_Map_3e2222ea;
v_900 = __f0;
t_901 = __nm_cat(a1, &*{"."});
t_902 = __nm_cat(t_901, &*{"record"});
t_903 = k_strata_substrate_product_text_to_ast_6607c626_u(v_900, t_902);
t_904 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_905 = k_std_map_insert_a965dc39_u(t_904, v_27, __nm_ta79dc0c08fc9336b(), t_903.f_1);
r_906 = Tstd_Tuple2_32dfedd4 { f_0: t_903.f_0, f_1: t_905 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_906.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_908: Tstrata_types_Result_6525f067;
t_908 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_911 = Tstd_Tuple2_32dfedd4 { f_0: t_908, f_1: r_906.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_909: Arc<String>;
let mut t_910: Tstrata_types_Result_6525f067;
v_909 = __f0;
t_910 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_909)) };
r_911 = Tstd_Tuple2_32dfedd4 { f_0: t_910, f_1: r_906.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1164 = r_911;
return r_1164;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o4(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_29: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_30: Tstd_Option_3ee93bd4;
let mut r_36: Tstd_Tuple2_32dfedd4;
let mut r_41: Tstd_Tuple2_32dfedd4;
let mut r_787: Tstd_Tuple2_32dfedd4;
t_29 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_30 = k_std_map_get_a108ffd7_u(t_29, v_27.clone(), __nm_t7377f77db2032719());
{ let __nm_s = t_30;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_31: Tstrata_types_Result_6525f067;
t_31 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_36 = Tstd_Tuple2_32dfedd4 { f_0: t_31, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_32: Tstrata_types_Json;
let mut t_33: Tstd_Tuple2_df67bd7f;
let mut t_34: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_35: Tstd_Map_3e2222ea;
v_32 = __f0;
t_33 = k_strata_substrate_product_text_to_ast_6607c626_u(v_32, a1);
t_34 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_35 = k_std_map_insert_a965dc39_u(t_34, v_27, __nm_t7377f77db2032719(), t_33.f_1);
r_36 = Tstd_Tuple2_32dfedd4 { f_0: t_33.f_0, f_1: t_35 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_38: Tstrata_types_Result_6525f067;
t_38 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_41 = Tstd_Tuple2_32dfedd4 { f_0: t_38, f_1: r_36.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_39: Arc<String>;
let mut t_40: Tstrata_types_Result_6525f067;
v_39 = __f0;
t_40 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_39)) };
r_41 = Tstd_Tuple2_32dfedd4 { f_0: t_40, f_1: r_36.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_787 = r_41;
return r_787;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o40(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_912: u8;
let mut r_1163: Tstd_Tuple2_32dfedd4;
let mut r_1164: Tstd_Tuple2_32dfedd4;
t_912 = __nm_seq(&*{t_13.f_0.clone()}, &*{"PostLedger"});
if (t_912) != 0 {
r_1163 = k_strata_substrate_product_expressions_of__f2894fa0_u_o41(v_27, a1);
} else {
r_1163 = k_strata_substrate_product_expressions_of__f2894fa0_u_o42(t_13, v_27, a1);
}
r_1164 = r_1163;
return r_1164;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o41(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_913: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_914: Tstd_Option_3ee93bd4;
let mut r_922: Tstd_Tuple2_32dfedd4;
let mut r_969: Tstd_Tuple2_32dfedd4;
let mut r_1163: Tstd_Tuple2_32dfedd4;
t_913 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_914 = k_std_map_get_a108ffd7_u(t_913, v_27.clone(), __nm_t1040e350f8141b2e());
{ let __nm_s = t_914;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_915: Tstrata_types_Result_6525f067;
t_915 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_922 = Tstd_Tuple2_32dfedd4 { f_0: t_915, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_916: Tstrata_types_Json;
let mut t_917: Arc<String>;
let mut t_918: Arc<String>;
let mut t_919: Tstd_Tuple2_df67bd7f;
let mut t_920: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_921: Tstd_Map_3e2222ea;
v_916 = __f0;
t_917 = __nm_cat(a1.clone(), &*{"."});
t_918 = __nm_cat(t_917, &*{"owner"});
t_919 = k_strata_substrate_product_text_to_ast_6607c626_u(v_916, t_918);
t_920 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_921 = k_std_map_insert_a965dc39_u(t_920, v_27, __nm_t1040e350f8141b2e(), t_919.f_1);
r_922 = Tstd_Tuple2_32dfedd4 { f_0: t_919.f_0, f_1: t_921 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_922.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_924: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_925: Tstd_Option_3ee93bd4;
let mut r_933: Tstd_Tuple2_32dfedd4;
let mut r_966: Tstd_Tuple2_32dfedd4;
t_924 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_925 = k_std_map_get_a108ffd7_u(t_924, r_922.f_1.clone(), __nm_t75419ae57e4af79c());
{ let __nm_s = t_925;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_926: Tstrata_types_Result_6525f067;
t_926 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_933 = Tstd_Tuple2_32dfedd4 { f_0: t_926, f_1: r_922.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_927: Tstrata_types_Json;
let mut t_928: Arc<String>;
let mut t_929: Arc<String>;
let mut t_930: Tstd_Tuple2_df67bd7f;
let mut t_931: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_932: Tstd_Map_3e2222ea;
v_927 = __f0;
t_928 = __nm_cat(a1.clone(), &*{"."});
t_929 = __nm_cat(t_928, &*{"scope"});
t_930 = k_strata_substrate_product_text_to_ast_6607c626_u(v_927, t_929);
t_931 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_932 = k_std_map_insert_a965dc39_u(t_931, r_922.f_1, __nm_t75419ae57e4af79c(), t_930.f_1);
r_933 = Tstd_Tuple2_32dfedd4 { f_0: t_930.f_0, f_1: t_932 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_933.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_935: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_936: Tstd_Option_3ee93bd4;
let mut r_944: Tstd_Tuple2_32dfedd4;
let mut r_963: Tstd_Tuple2_32dfedd4;
t_935 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_936 = k_std_map_get_a108ffd7_u(t_935, r_933.f_1.clone(), __nm_tbc88312ff8400cb2());
{ let __nm_s = t_936;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_937: Tstrata_types_Result_6525f067;
t_937 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_944 = Tstd_Tuple2_32dfedd4 { f_0: t_937, f_1: r_933.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_938: Tstrata_types_Json;
let mut t_939: Arc<String>;
let mut t_940: Arc<String>;
let mut t_941: Tstd_Tuple2_df67bd7f;
let mut t_942: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_943: Tstd_Map_3e2222ea;
v_938 = __f0;
t_939 = __nm_cat(a1.clone(), &*{"."});
t_940 = __nm_cat(t_939, &*{"amount"});
t_941 = k_strata_substrate_product_text_to_ast_6607c626_u(v_938, t_940);
t_942 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_943 = k_std_map_insert_a965dc39_u(t_942, r_933.f_1, __nm_tbc88312ff8400cb2(), t_941.f_1);
r_944 = Tstd_Tuple2_32dfedd4 { f_0: t_941.f_0, f_1: t_943 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_944.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_946: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_947: Tstd_Option_3ee93bd4;
let mut r_955: Tstd_Tuple2_32dfedd4;
let mut r_960: Tstd_Tuple2_32dfedd4;
t_946 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_947 = k_std_map_get_a108ffd7_u(t_946, r_944.f_1.clone(), __nm_tc4522a444aceff5b());
{ let __nm_s = t_947;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_948: Tstrata_types_Result_6525f067;
t_948 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_955 = Tstd_Tuple2_32dfedd4 { f_0: t_948, f_1: r_944.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_949: Tstrata_types_Json;
let mut t_950: Arc<String>;
let mut t_951: Arc<String>;
let mut t_952: Tstd_Tuple2_df67bd7f;
let mut t_953: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_954: Tstd_Map_3e2222ea;
v_949 = __f0;
t_950 = __nm_cat(a1, &*{"."});
t_951 = __nm_cat(t_950, &*{"reference"});
t_952 = k_strata_substrate_product_text_to_ast_6607c626_u(v_949, t_951);
t_953 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_954 = k_std_map_insert_a965dc39_u(t_953, r_944.f_1, __nm_tc4522a444aceff5b(), t_952.f_1);
r_955 = Tstd_Tuple2_32dfedd4 { f_0: t_952.f_0, f_1: t_954 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_955.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_957: Tstrata_types_Result_6525f067;
t_957 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_960 = Tstd_Tuple2_32dfedd4 { f_0: t_957, f_1: r_955.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_958: Arc<String>;
let mut t_959: Tstrata_types_Result_6525f067;
v_958 = __f0;
t_959 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_958)) };
r_960 = Tstd_Tuple2_32dfedd4 { f_0: t_959, f_1: r_955.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_963 = r_960;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_961: Arc<String>;
let mut t_962: Tstrata_types_Result_6525f067;
v_961 = __f0;
t_962 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_961)) };
r_963 = Tstd_Tuple2_32dfedd4 { f_0: t_962, f_1: r_944.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_966 = r_963;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_964: Arc<String>;
let mut t_965: Tstrata_types_Result_6525f067;
v_964 = __f0;
t_965 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_964)) };
r_966 = Tstd_Tuple2_32dfedd4 { f_0: t_965, f_1: r_933.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_969 = r_966;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_967: Arc<String>;
let mut t_968: Tstrata_types_Result_6525f067;
v_967 = __f0;
t_968 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_967)) };
r_969 = Tstd_Tuple2_32dfedd4 { f_0: t_968, f_1: r_922.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1163 = r_969;
return r_1163;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o42(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_970: u8;
let mut r_1162: Tstd_Tuple2_32dfedd4;
let mut r_1163: Tstd_Tuple2_32dfedd4;
t_970 = __nm_seq(&*{t_13.f_0.clone()}, &*{"ReverseLedger"});
if (t_970) != 0 {
r_1162 = k_strata_substrate_product_expressions_of__f2894fa0_u_o43(v_27, a1);
} else {
r_1162 = k_strata_substrate_product_expressions_of__f2894fa0_u_o44(t_13, v_27, a1);
}
r_1163 = r_1162;
return r_1163;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o43(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_971: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_972: Tstd_Option_3ee93bd4;
let mut r_980: Tstd_Tuple2_32dfedd4;
let mut r_985: Tstd_Tuple2_32dfedd4;
let mut r_1162: Tstd_Tuple2_32dfedd4;
t_971 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_972 = k_std_map_get_a108ffd7_u(t_971, v_27.clone(), __nm_tc4522a444aceff5b());
{ let __nm_s = t_972;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_973: Tstrata_types_Result_6525f067;
t_973 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_980 = Tstd_Tuple2_32dfedd4 { f_0: t_973, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_974: Tstrata_types_Json;
let mut t_975: Arc<String>;
let mut t_976: Arc<String>;
let mut t_977: Tstd_Tuple2_df67bd7f;
let mut t_978: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_979: Tstd_Map_3e2222ea;
v_974 = __f0;
t_975 = __nm_cat(a1, &*{"."});
t_976 = __nm_cat(t_975, &*{"reference"});
t_977 = k_strata_substrate_product_text_to_ast_6607c626_u(v_974, t_976);
t_978 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_979 = k_std_map_insert_a965dc39_u(t_978, v_27, __nm_tc4522a444aceff5b(), t_977.f_1);
r_980 = Tstd_Tuple2_32dfedd4 { f_0: t_977.f_0, f_1: t_979 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_980.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_982: Tstrata_types_Result_6525f067;
t_982 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_985 = Tstd_Tuple2_32dfedd4 { f_0: t_982, f_1: r_980.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_983: Arc<String>;
let mut t_984: Tstrata_types_Result_6525f067;
v_983 = __f0;
t_984 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_983)) };
r_985 = Tstd_Tuple2_32dfedd4 { f_0: t_984, f_1: r_980.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1162 = r_985;
return r_1162;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o44(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_986: u8;
let mut r_1161: Tstd_Tuple2_32dfedd4;
let mut r_1162: Tstd_Tuple2_32dfedd4;
t_986 = __nm_seq(&*{t_13.f_0.clone()}, &*{"WriteSetting"});
if (t_986) != 0 {
r_1161 = k_strata_substrate_product_expressions_of__f2894fa0_u_o45(v_27, a1);
} else {
r_1161 = k_strata_substrate_product_expressions_of__f2894fa0_u_o46(t_13, v_27, a1);
}
r_1162 = r_1161;
return r_1162;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o45(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_987: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_988: Tstd_Option_3ee93bd4;
let mut r_996: Tstd_Tuple2_32dfedd4;
let mut r_1001: Tstd_Tuple2_32dfedd4;
let mut r_1161: Tstd_Tuple2_32dfedd4;
t_987 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_988 = k_std_map_get_a108ffd7_u(t_987, v_27.clone(), __nm_tb24a5876733d2e89());
{ let __nm_s = t_988;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_989: Tstrata_types_Result_6525f067;
t_989 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_996 = Tstd_Tuple2_32dfedd4 { f_0: t_989, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_990: Tstrata_types_Json;
let mut t_991: Arc<String>;
let mut t_992: Arc<String>;
let mut t_993: Tstd_Tuple2_df67bd7f;
let mut t_994: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_995: Tstd_Map_3e2222ea;
v_990 = __f0;
t_991 = __nm_cat(a1, &*{"."});
t_992 = __nm_cat(t_991, &*{"value"});
t_993 = k_strata_substrate_product_text_to_ast_6607c626_u(v_990, t_992);
t_994 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_995 = k_std_map_insert_a965dc39_u(t_994, v_27, __nm_tb24a5876733d2e89(), t_993.f_1);
r_996 = Tstd_Tuple2_32dfedd4 { f_0: t_993.f_0, f_1: t_995 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_996.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_998: Tstrata_types_Result_6525f067;
t_998 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1001 = Tstd_Tuple2_32dfedd4 { f_0: t_998, f_1: r_996.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_999: Arc<String>;
let mut t_1000: Tstrata_types_Result_6525f067;
v_999 = __f0;
t_1000 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_999)) };
r_1001 = Tstd_Tuple2_32dfedd4 { f_0: t_1000, f_1: r_996.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1161 = r_1001;
return r_1161;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o46(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1002: u8;
let mut r_1160: Tstd_Tuple2_32dfedd4;
let mut r_1161: Tstd_Tuple2_32dfedd4;
t_1002 = __nm_seq(&*{t_13.f_0.clone()}, &*{"SendMail"});
if (t_1002) != 0 {
r_1160 = k_strata_substrate_product_expressions_of__f2894fa0_u_o47(v_27, a1);
} else {
r_1160 = k_strata_substrate_product_expressions_of__f2894fa0_u_o48(t_13, v_27, a1);
}
r_1161 = r_1160;
return r_1161;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o47(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1003: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1004: Tstd_Option_3ee93bd4;
let mut r_1012: Tstd_Tuple2_32dfedd4;
let mut r_1031: Tstd_Tuple2_32dfedd4;
let mut r_1160: Tstd_Tuple2_32dfedd4;
t_1003 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1004 = k_std_map_get_a108ffd7_u(t_1003, v_27.clone(), __nm_tda228ee5dc576ee3());
{ let __nm_s = t_1004;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1005: Tstrata_types_Result_6525f067;
t_1005 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1012 = Tstd_Tuple2_32dfedd4 { f_0: t_1005, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1006: Tstrata_types_Json;
let mut t_1007: Arc<String>;
let mut t_1008: Arc<String>;
let mut t_1009: Tstd_Tuple2_df67bd7f;
let mut t_1010: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1011: Tstd_Map_3e2222ea;
v_1006 = __f0;
t_1007 = __nm_cat(a1.clone(), &*{"."});
t_1008 = __nm_cat(t_1007, &*{"to"});
t_1009 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1006, t_1008);
t_1010 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1011 = k_std_map_insert_a965dc39_u(t_1010, v_27, __nm_tda228ee5dc576ee3(), t_1009.f_1);
r_1012 = Tstd_Tuple2_32dfedd4 { f_0: t_1009.f_0, f_1: t_1011 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1012.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1014: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1015: Tstd_Option_3ee93bd4;
let mut r_1023: Tstd_Tuple2_32dfedd4;
let mut r_1028: Tstd_Tuple2_32dfedd4;
t_1014 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1015 = k_std_map_get_a108ffd7_u(t_1014, r_1012.f_1.clone(), __nm_t8dff35bfa74037b4());
{ let __nm_s = t_1015;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1016: Tstrata_types_Result_6525f067;
t_1016 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1023 = Tstd_Tuple2_32dfedd4 { f_0: t_1016, f_1: r_1012.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1017: Tstrata_types_Json;
let mut t_1018: Arc<String>;
let mut t_1019: Arc<String>;
let mut t_1020: Tstd_Tuple2_df67bd7f;
let mut t_1021: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1022: Tstd_Map_3e2222ea;
v_1017 = __f0;
t_1018 = __nm_cat(a1, &*{"."});
t_1019 = __nm_cat(t_1018, &*{"address"});
t_1020 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1017, t_1019);
t_1021 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1022 = k_std_map_insert_a965dc39_u(t_1021, r_1012.f_1, __nm_t8dff35bfa74037b4(), t_1020.f_1);
r_1023 = Tstd_Tuple2_32dfedd4 { f_0: t_1020.f_0, f_1: t_1022 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1023.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1025: Tstrata_types_Result_6525f067;
t_1025 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1028 = Tstd_Tuple2_32dfedd4 { f_0: t_1025, f_1: r_1023.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1026: Arc<String>;
let mut t_1027: Tstrata_types_Result_6525f067;
v_1026 = __f0;
t_1027 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1026)) };
r_1028 = Tstd_Tuple2_32dfedd4 { f_0: t_1027, f_1: r_1023.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1031 = r_1028;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1029: Arc<String>;
let mut t_1030: Tstrata_types_Result_6525f067;
v_1029 = __f0;
t_1030 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1029)) };
r_1031 = Tstd_Tuple2_32dfedd4 { f_0: t_1030, f_1: r_1012.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1160 = r_1031;
return r_1160;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o48(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1032: u8;
let mut r_1159: Tstd_Tuple2_32dfedd4;
let mut r_1160: Tstd_Tuple2_32dfedd4;
t_1032 = __nm_seq(&*{t_13.f_0.clone()}, &*{"CreateNotice"});
if (t_1032) != 0 {
r_1159 = k_strata_substrate_product_expressions_of__f2894fa0_u_o49(v_27, a1);
} else {
r_1159 = k_strata_substrate_product_expressions_of__f2894fa0_u_o50(t_13, v_27, a1);
}
r_1160 = r_1159;
return r_1160;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o49(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1033: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1034: Tstd_Option_3ee93bd4;
let mut r_1042: Tstd_Tuple2_32dfedd4;
let mut r_1061: Tstd_Tuple2_32dfedd4;
let mut r_1159: Tstd_Tuple2_32dfedd4;
t_1033 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1034 = k_std_map_get_a108ffd7_u(t_1033, v_27.clone(), __nm_tda228ee5dc576ee3());
{ let __nm_s = t_1034;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1035: Tstrata_types_Result_6525f067;
t_1035 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1042 = Tstd_Tuple2_32dfedd4 { f_0: t_1035, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1036: Tstrata_types_Json;
let mut t_1037: Arc<String>;
let mut t_1038: Arc<String>;
let mut t_1039: Tstd_Tuple2_df67bd7f;
let mut t_1040: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1041: Tstd_Map_3e2222ea;
v_1036 = __f0;
t_1037 = __nm_cat(a1.clone(), &*{"."});
t_1038 = __nm_cat(t_1037, &*{"to"});
t_1039 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1036, t_1038);
t_1040 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1041 = k_std_map_insert_a965dc39_u(t_1040, v_27, __nm_tda228ee5dc576ee3(), t_1039.f_1);
r_1042 = Tstd_Tuple2_32dfedd4 { f_0: t_1039.f_0, f_1: t_1041 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1042.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1044: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1045: Tstd_Option_3ee93bd4;
let mut r_1053: Tstd_Tuple2_32dfedd4;
let mut r_1058: Tstd_Tuple2_32dfedd4;
t_1044 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1045 = k_std_map_get_a108ffd7_u(t_1044, r_1042.f_1.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_1045;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1046: Tstrata_types_Result_6525f067;
t_1046 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1053 = Tstd_Tuple2_32dfedd4 { f_0: t_1046, f_1: r_1042.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1047: Tstrata_types_Json;
let mut t_1048: Arc<String>;
let mut t_1049: Arc<String>;
let mut t_1050: Tstd_Tuple2_df67bd7f;
let mut t_1051: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1052: Tstd_Map_3e2222ea;
v_1047 = __f0;
t_1048 = __nm_cat(a1, &*{"."});
t_1049 = __nm_cat(t_1048, &*{"record"});
t_1050 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1047, t_1049);
t_1051 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1052 = k_std_map_insert_a965dc39_u(t_1051, r_1042.f_1, __nm_ta79dc0c08fc9336b(), t_1050.f_1);
r_1053 = Tstd_Tuple2_32dfedd4 { f_0: t_1050.f_0, f_1: t_1052 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1053.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1055: Tstrata_types_Result_6525f067;
t_1055 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1058 = Tstd_Tuple2_32dfedd4 { f_0: t_1055, f_1: r_1053.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1056: Arc<String>;
let mut t_1057: Tstrata_types_Result_6525f067;
v_1056 = __f0;
t_1057 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1056)) };
r_1058 = Tstd_Tuple2_32dfedd4 { f_0: t_1057, f_1: r_1053.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1061 = r_1058;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1059: Arc<String>;
let mut t_1060: Tstrata_types_Result_6525f067;
v_1059 = __f0;
t_1060 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1059)) };
r_1061 = Tstd_Tuple2_32dfedd4 { f_0: t_1060, f_1: r_1042.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1159 = r_1061;
return r_1159;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o5(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_42: u8;
let mut r_786: Tstd_Tuple2_32dfedd4;
let mut r_787: Tstd_Tuple2_32dfedd4;
t_42 = __nm_seq(&*{t_13.f_0.clone()}, &*{"PostLedgerTransaction"});
if (t_42) != 0 {
r_786 = k_strata_substrate_product_expressions_of__f2894fa0_u_o6(v_27, a1);
} else {
r_786 = k_strata_substrate_product_expressions_of__f2894fa0_u_o11(t_13, v_27, a1);
}
r_787 = r_786;
return r_787;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o50(mut t_13: Tstd_Tuple2_10f8778a, mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_1062: u8;
let mut r_1158: Tstd_Tuple2_32dfedd4;
let mut r_1159: Tstd_Tuple2_32dfedd4;
t_1062 = __nm_seq(&*{t_13.f_0.clone()}, &*{"CallWebhook"});
if (t_1062) != 0 {
let mut t_1063: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1064: Tstd_Option_3ee93bd4;
let mut r_1103: Tstd_Tuple2_32dfedd4;
let mut r_1108: Tstd_Tuple2_32dfedd4;
t_1063 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1064 = k_std_map_get_a108ffd7_u(t_1063, v_27.clone(), __nm_t6873a545fdc434c6());
{ let __nm_s = t_1064;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1065: Tstrata_types_Result_6525f067;
t_1065 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1103 = Tstd_Tuple2_32dfedd4 { f_0: t_1065, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1066: Tstrata_types_Json;
let mut r_1100: Tstd_Tuple2_df67bd7f;
let mut t_1101: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1102: Tstd_Map_3e2222ea;
v_1066 = __f0;
{ let __nm_s = v_1066.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_1076: Tstd_Map_3e2222ea;
let mut t_1077: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_1078: Tstd_Tuple2_47456d24;
let mut t_1079: Tstd_Tuple2_47456d24;
let mut t_1081: u64;
let mut t_1082: u64;
let mut t_1096: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1097: Tstd_Map_3e2222ea;
let mut t_1098: Tstd_Tuple2_32dfedd4;
let mut t_1099: Tstrata_types_Json;
v_1076 = __f0.clone();
t_1077 = k_std_map_entries_cdcfb600(v_1076);
t_1078 = k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb();
t_1079 = t_1078;
t_1081 = 0u64;
t_1082 = (t_1077.len() as u64);
'l_L_1083: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_1080: Tstd_Tuple2_10f8778a;
let mut r_1095: Tstd_Tuple2_47456d24;
if ((((t_1081) >= (t_1082)) as u8)) != 0 {
break 'l_L_1083;
} else {
}
t_1080 = t_1077[__nm_ix(t_1081)].clone();
{ let __nm_s = t_1079.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1085: Arc<String>;
let mut t_1086: Arc<String>;
let mut t_1087: Arc<String>;
let mut t_1088: Arc<String>;
let mut t_1089: Tstd_Tuple2_df67bd7f;
let mut t_1090: Tstd_Tuple2_10f8778a;
let mut t_1091: Arc<Vec<Tstd_Tuple2_10f8778a>>;
t_1085 = __nm_cat(a1.clone(), &*{"."});
t_1086 = __nm_cat(t_1085, &*{"body"});
t_1087 = __nm_cat(t_1086, &*{"."});
t_1088 = __nm_cat(t_1087, &*{t_1080.f_0.clone()});
t_1089 = k_strata_substrate_product_text_to_ast_6607c626_u(t_1080.f_1, t_1088);
t_1090 = Tstd_Tuple2_10f8778a { f_0: t_1080.f_0, f_1: t_1089.f_1 };
t_1091 = { let mut __t = t_1079.f_1; let __v = t_1090; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1095 = Tstd_Tuple2_47456d24 { f_0: t_1089.f_0, f_1: t_1091 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1092: Arc<String>;
let mut t_1093: Tstrata_types_Result_6525f067;
let mut t_1094: Arc<Vec<Tstd_Tuple2_10f8778a>>;
v_1092 = __f0;
t_1093 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1092)) };
t_1094 = { let mut __t = t_1079.f_1; let __v = t_1080; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_1095 = Tstd_Tuple2_47456d24 { f_0: t_1093, f_1: t_1094 };
}
_ => {
__nm_trap();
}
}
}
t_1079 = r_1095;
t_1081 = (t_1081).wrapping_add(1u64);
}
t_1096 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1097 = k_std_map_of_entries_4c8f995d_u(t_1096, t_1079.f_1);
t_1098 = Tstd_Tuple2_32dfedd4 { f_0: t_1079.f_0, f_1: t_1097 };
t_1099 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_1098.f_1)) };
r_1100 = Tstd_Tuple2_df67bd7f { f_0: t_1098.f_0, f_1: t_1099 };
}
_ => {
let mut t_1067: Tstrata_types_Result_6525f067;
t_1067 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1100 = Tstd_Tuple2_df67bd7f { f_0: t_1067, f_1: v_1066 };
}
}
}
t_1101 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1102 = k_std_map_insert_a965dc39_u(t_1101, v_27, __nm_t6873a545fdc434c6(), r_1100.f_1);
r_1103 = Tstd_Tuple2_32dfedd4 { f_0: r_1100.f_0, f_1: t_1102 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1103.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1105: Tstrata_types_Result_6525f067;
t_1105 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1108 = Tstd_Tuple2_32dfedd4 { f_0: t_1105, f_1: r_1103.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1106: Arc<String>;
let mut t_1107: Tstrata_types_Result_6525f067;
v_1106 = __f0;
t_1107 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1106)) };
r_1108 = Tstd_Tuple2_32dfedd4 { f_0: t_1107, f_1: r_1103.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1158 = r_1108;
} else {
let mut t_1109: u8;
let mut r_1157: Tstd_Tuple2_32dfedd4;
t_1109 = __nm_seq(&*{t_13.f_0.clone()}, &*{"WaitUntil"});
if (t_1109) != 0 {
let mut t_1110: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1111: Tstd_Option_3ee93bd4;
let mut r_1119: Tstd_Tuple2_32dfedd4;
let mut r_1124: Tstd_Tuple2_32dfedd4;
t_1110 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1111 = k_std_map_get_a108ffd7_u(t_1110, v_27.clone(), __nm_tc817a3adc1156a35());
{ let __nm_s = t_1111;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1112: Tstrata_types_Result_6525f067;
t_1112 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1119 = Tstd_Tuple2_32dfedd4 { f_0: t_1112, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1113: Tstrata_types_Json;
let mut t_1114: Arc<String>;
let mut t_1115: Arc<String>;
let mut t_1116: Tstd_Tuple2_df67bd7f;
let mut t_1117: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1118: Tstd_Map_3e2222ea;
v_1113 = __f0;
t_1114 = __nm_cat(a1, &*{"."});
t_1115 = __nm_cat(t_1114, &*{"at"});
t_1116 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1113, t_1115);
t_1117 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1118 = k_std_map_insert_a965dc39_u(t_1117, v_27, __nm_tc817a3adc1156a35(), t_1116.f_1);
r_1119 = Tstd_Tuple2_32dfedd4 { f_0: t_1116.f_0, f_1: t_1118 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1119.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1121: Tstrata_types_Result_6525f067;
t_1121 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1124 = Tstd_Tuple2_32dfedd4 { f_0: t_1121, f_1: r_1119.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1122: Arc<String>;
let mut t_1123: Tstrata_types_Result_6525f067;
v_1122 = __f0;
t_1123 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1122)) };
r_1124 = Tstd_Tuple2_32dfedd4 { f_0: t_1123, f_1: r_1119.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1157 = r_1124;
} else {
let mut t_1125: u8;
let mut r_1156: Tstd_Tuple2_32dfedd4;
t_1125 = __nm_seq(&*{t_13.f_0}, &*{"Branch"});
if (t_1125) != 0 {
let mut t_1126: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1127: Tstd_Option_3ee93bd4;
let mut r_1135: Tstd_Tuple2_32dfedd4;
let mut r_1154: Tstd_Tuple2_32dfedd4;
t_1126 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1127 = k_std_map_get_a108ffd7_u(t_1126, v_27.clone(), __nm_taac851aa4442229d());
{ let __nm_s = t_1127;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1128: Tstrata_types_Result_6525f067;
t_1128 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1135 = Tstd_Tuple2_32dfedd4 { f_0: t_1128, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1129: Tstrata_types_Json;
let mut t_1130: Arc<String>;
let mut t_1131: Arc<String>;
let mut t_1132: Tstd_Tuple2_df67bd7f;
let mut t_1133: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1134: Tstd_Map_3e2222ea;
v_1129 = __f0;
t_1130 = __nm_cat(a1.clone(), &*{"."});
t_1131 = __nm_cat(t_1130, &*{"condition"});
t_1132 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1129, t_1131);
t_1133 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1134 = k_std_map_insert_a965dc39_u(t_1133, v_27, __nm_taac851aa4442229d(), t_1132.f_1);
r_1135 = Tstd_Tuple2_32dfedd4 { f_0: t_1132.f_0, f_1: t_1134 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1135.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1137: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1138: Tstd_Option_3ee93bd4;
let mut r_1146: Tstd_Tuple2_32dfedd4;
let mut r_1151: Tstd_Tuple2_32dfedd4;
t_1137 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1138 = k_std_map_get_a108ffd7_u(t_1137, r_1135.f_1.clone(), __nm_ta79dc0c08fc9336b());
{ let __nm_s = t_1138;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_1139: Tstrata_types_Result_6525f067;
t_1139 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1146 = Tstd_Tuple2_32dfedd4 { f_0: t_1139, f_1: r_1135.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_1140: Tstrata_types_Json;
let mut t_1141: Arc<String>;
let mut t_1142: Arc<String>;
let mut t_1143: Tstd_Tuple2_df67bd7f;
let mut t_1144: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1145: Tstd_Map_3e2222ea;
v_1140 = __f0;
t_1141 = __nm_cat(a1, &*{"."});
t_1142 = __nm_cat(t_1141, &*{"record"});
t_1143 = k_strata_substrate_product_text_to_ast_6607c626_u(v_1140, t_1142);
t_1144 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1145 = k_std_map_insert_a965dc39_u(t_1144, r_1135.f_1, __nm_ta79dc0c08fc9336b(), t_1143.f_1);
r_1146 = Tstd_Tuple2_32dfedd4 { f_0: t_1143.f_0, f_1: t_1145 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_1146.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_1148: Tstrata_types_Result_6525f067;
t_1148 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1151 = Tstd_Tuple2_32dfedd4 { f_0: t_1148, f_1: r_1146.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1149: Arc<String>;
let mut t_1150: Tstrata_types_Result_6525f067;
v_1149 = __f0;
t_1150 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1149)) };
r_1151 = Tstd_Tuple2_32dfedd4 { f_0: t_1150, f_1: r_1146.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1154 = r_1151;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_1152: Arc<String>;
let mut t_1153: Tstrata_types_Result_6525f067;
v_1152 = __f0;
t_1153 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_1152)) };
r_1154 = Tstd_Tuple2_32dfedd4 { f_0: t_1153, f_1: r_1135.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_1156 = r_1154;
} else {
let mut t_1155: Tstrata_types_Result_6525f067;
t_1155 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_1156 = Tstd_Tuple2_32dfedd4 { f_0: t_1155, f_1: v_27 };
}
r_1157 = r_1156;
}
r_1158 = r_1157;
}
r_1159 = r_1158;
return r_1159;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o6(mut v_27: Tstd_Map_3e2222ea, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_50: Tstd_Tuple2_32dfedd4;
let mut r_204: Tstd_Tuple2_32dfedd4;
let mut r_786: Tstd_Tuple2_32dfedd4;
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_27.clone(), __nm_tc4522a444aceff5b());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_45: Tstrata_types_Result_6525f067;
t_45 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_50 = Tstd_Tuple2_32dfedd4 { f_0: t_45, f_1: v_27 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_46: Tstrata_types_Json;
let mut t_47: Tstd_Tuple2_df67bd7f;
let mut t_48: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_49: Tstd_Map_3e2222ea;
v_46 = __f0;
t_47 = k_strata_substrate_product_text_to_ast_6607c626_u(v_46, a1.clone());
t_48 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_49 = k_std_map_insert_a965dc39_u(t_48, v_27, __nm_tc4522a444aceff5b(), t_47.f_1);
r_50 = Tstd_Tuple2_32dfedd4 { f_0: t_47.f_0, f_1: t_49 };
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_50.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_204 = k_strata_substrate_product_expressions_of__f2894fa0_u_o7(r_50, a1);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_202: Arc<String>;
let mut t_203: Tstrata_types_Result_6525f067;
v_202 = __f0.clone();
t_203 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_202)) };
r_204 = Tstd_Tuple2_32dfedd4 { f_0: t_203, f_1: r_50.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_786 = r_204;
return r_786;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o7(mut r_50: Tstd_Tuple2_32dfedd4, mut a1: Arc<String>) -> Tstd_Tuple2_32dfedd4 {
let mut t_52: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_53: Tstd_Option_3ee93bd4;
let mut r_196: Tstd_Tuple2_32dfedd4;
let mut r_201: Tstd_Tuple2_32dfedd4;
let mut r_204: Tstd_Tuple2_32dfedd4;
t_52 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_53 = k_std_map_get_a108ffd7_u(t_52, r_50.f_1.clone(), __nm_te6d9a4ef52f0dc59());
{ let __nm_s = t_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_54: Tstrata_types_Result_6525f067;
t_54 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_196 = Tstd_Tuple2_32dfedd4 { f_0: t_54, f_1: r_50.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_55: Tstrata_types_Json;
v_55 = __f0;
r_196 = k_strata_substrate_product_expressions_of__f2894fa0_u_o8(v_55, a1, r_50);
}
_ => {
__nm_trap();
}
}
}
{ let __nm_s = r_196.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_198: Tstrata_types_Result_6525f067;
t_198 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_201 = Tstd_Tuple2_32dfedd4 { f_0: t_198, f_1: r_196.f_1 };
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_199: Arc<String>;
let mut t_200: Tstrata_types_Result_6525f067;
v_199 = __f0;
t_200 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_199)) };
r_201 = Tstd_Tuple2_32dfedd4 { f_0: t_200, f_1: r_196.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_204 = r_201;
return r_204;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o8(mut v_55: Tstrata_types_Json, mut a1: Arc<String>, mut r_50: Tstd_Tuple2_32dfedd4) -> Tstd_Tuple2_32dfedd4 {
let mut r_193: Tstd_Tuple2_df67bd7f;
let mut t_194: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_195: Tstd_Map_3e2222ea;
let mut r_196: Tstd_Tuple2_32dfedd4;
{ let __nm_s = v_55.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_63: Arc<Vec<Tstrata_types_Json>>;
v_63 = __f0.clone();
r_193 = k_strata_substrate_product_expressions_of__f2894fa0_u_o9(v_63, a1);
}
_ => {
let mut t_56: Tstrata_types_Result_6525f067;
t_56 = k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0();
r_193 = Tstd_Tuple2_df67bd7f { f_0: t_56, f_1: v_55 };
}
}
}
t_194 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_195 = k_std_map_insert_a965dc39_u(t_194, r_50.f_1, __nm_te6d9a4ef52f0dc59(), r_193.f_1);
r_196 = Tstd_Tuple2_32dfedd4 { f_0: r_193.f_0, f_1: t_195 };
return r_196;
}

pub fn k_strata_substrate_product_expressions_of__f2894fa0_u_o9(mut v_63: Arc<Vec<Tstrata_types_Json>>, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_64: Big;
let mut t_65: Big;
let mut t_66: Arc<Vec<Big>>;
let mut t_67: Tstd_Tuple2_fb7c312f;
let mut t_68: Tstd_Tuple2_fb7c312f;
let mut t_70: u64;
let mut t_71: u64;
let mut t_190: Tstrata_types_Json;
let mut r_193: Tstd_Tuple2_df67bd7f;
t_64 = Big::S(0i64);
t_65 = __nm_bofu((((v_63.len() as u64)) as u128));
t_66 = k_std_array_range_b5e8a0dd_u(t_64, t_65);
t_67 = k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926();
t_68 = t_67;
t_70 = 0u64;
t_71 = (t_66.len() as u64);
'l_L_72: loop {
__nm_tick("strata.substrate.product.expressions_of_action");
let mut t_69: Big;
let mut r_189: Tstd_Tuple2_fb7c312f;
if ((((t_70) >= (t_71)) as u8)) != 0 {
break 'l_L_72;
} else {
}
t_69 = t_66[__nm_ix(t_70)].clone();
{ let __nm_s = t_68.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
r_189 = k_strata_substrate_product_expressions_of__f2894fa0_u_o10(v_63.clone(), t_69, a1.clone(), t_68);
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_184: Arc<String>;
let mut t_185: Tstrata_types_Result_6525f067;
let mut t_186: Big;
let mut t_187: Tstrata_types_Json;
let mut t_188: Arc<Vec<Tstrata_types_Json>>;
v_184 = __f0.clone();
t_185 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(v_184)) };
t_186 = __nm_bofu((((v_63.len() as u64)) as u128));
if (((__nm_blt(t_69.clone(), Big::S(0i64))) | (__nm_ble(t_186, t_69.clone())))) != 0 {
__nm_fail("strata.substrate.product.expressions_of_action", &*{"array: out of bounds"});
} else {
}
t_187 = v_63[__nm_ix(((__nm_btos(t_69)) as u64))].clone();
t_188 = { let mut __t = t_68.f_1; let __v = t_187; __nm_push("strata.substrate.product.expressions_of_action", &mut __t, __v); __t };
r_189 = Tstd_Tuple2_fb7c312f { f_0: t_185, f_1: t_188 };
}
_ => {
__nm_trap();
}
}
}
t_68 = r_189;
t_70 = (t_70).wrapping_add(1u64);
}
t_190 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_68.f_1)) };
r_193 = Tstd_Tuple2_df67bd7f { f_0: t_68.f_0, f_1: t_190 };
return r_193;
}

pub fn k_strata_substrate_product_expressions_of__f5ffb31c(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_expressions_of__f5ffb31c_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

fn k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc, k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc__nm_init)) }

pub fn k_strata_substrate_product_expressions_of__f5ffb31c_l_0(mut cp_1: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_23: Tstd_Tuple2_df67bd7f;
{ let __nm_s = cp_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_11: Tstd_Map_3e2222ea;
let mut t_12: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_13: Tstd_Option_3ee93bd4;
let mut r_21: Tstd_Tuple2_32dfedd4;
let mut t_22: Tstrata_types_Json;
v_11 = __f0.clone();
t_12 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_13 = k_std_map_get_a108ffd7_u(t_12, v_11.clone(), __nm_taac851aa4442229d());
{ let __nm_s = t_13;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_14: Tstrata_types_Result_6525f067;
t_14 = k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc();
r_21 = Tstd_Tuple2_32dfedd4 { f_0: t_14, f_1: v_11 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_15: Tstrata_types_Json;
let mut t_16: Arc<String>;
let mut t_17: Arc<String>;
let mut t_18: Tstd_Tuple2_df67bd7f;
let mut t_19: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_20: Tstd_Map_3e2222ea;
v_15 = __f0;
t_16 = __nm_cat(a0, &*{"."});
t_17 = __nm_cat(t_16, &*{"condition"});
t_18 = k_strata_substrate_product_text_to_ast_6607c626_u(v_15, t_17);
t_19 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_20 = k_std_map_insert_a965dc39_u(t_19, v_11, __nm_taac851aa4442229d(), t_18.f_1);
r_21 = Tstd_Tuple2_32dfedd4 { f_0: t_18.f_0, f_1: t_20 };
}
_ => {
__nm_trap();
}
}
}
t_22 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(r_21.f_1)) };
r_23 = Tstd_Tuple2_df67bd7f { f_0: r_21.f_0, f_1: t_22 };
}
_ => {
let mut t_2: Tstrata_types_Result_6525f067;
t_2 = k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc();
r_23 = Tstd_Tuple2_df67bd7f { f_0: t_2, f_1: cp_1 };
}
}
}
return r_23;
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
__nm_fail("strata.substrate.product.is_product_id", &*{"array: out of bounds"});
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
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_daa077fa;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_03a31595_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_f397ee50;
t_10 = k_strata_substrate_product_parse_list_03a31595_u_k72d4062a();
r_97 = Tstd_Tuple2_daa077fa { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_daa077fa;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_f397ee50;
t_12 = k_strata_substrate_product_parse_list_03a31595_u_k72d4062a();
r_96 = Tstd_Tuple2_daa077fa { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_f397ee50;
let mut t_27: Tstrata_types_Result_f397ee50;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_daa077fa;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_03a31595_u_k72d4062a();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_f397ee50;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f397ee50::C0(__f0) => {
let mut v_32: Tstd_Map_6067714f;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_f397ee50;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_6b161a16;
let mut r_80: Tstrata_types_Result_f397ee50;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6b161a16::C0(__f0) => {
let mut v_68: Tstrata_types_NoticeTemplateDecl;
let mut x_69: Tstrata_types_TemplateId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_f397ee50;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_ed48918e_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_6067714f;
t_74 = k_std_map_insert_8bfa2cff_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_6b161a16::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_f397ee50::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f397ee50::C0(__f0) => {
let mut v_88: Tstd_Map_6067714f;
let mut t_89: Tstrata_types_Result_f397ee50;
v_88 = __f0;
t_89 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(v_88)) };
r_92 = Tstd_Tuple2_daa077fa { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_f397ee50::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_f397ee50;
v_90 = __f0;
t_91 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(v_90)) };
r_92 = Tstd_Tuple2_daa077fa { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_f397ee50;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C1(t_14)) };
r_96 = Tstd_Tuple2_daa077fa { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_03a31595_u_k72d4062a__nm_init() -> Tstrata_types_Result_f397ee50 {
let mut t_0: Tstd_Map_6067714f;
t_0 = k_std_map_empty_bfe20ba6();
return Tstrata_types_Result_f397ee50 { v: Arc::new(__nm_Tstrata_types_Result_f397ee50::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_03a31595_u_k72d4062a() -> Tstrata_types_Result_f397ee50 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_03a31595_u_k72d4062a, k_strata_substrate_product_parse_list_03a31595_u_k72d4062a__nm_init)) }

pub fn k_strata_substrate_product_parse_list_03a31595_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_1bbbc158_u(mut a0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_53ab3231>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingId>) -> Tstd_Tuple2_f89c4f6b {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_f89c4f6b;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_1bbbc158_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_1827b603;
t_10 = k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b();
r_97 = Tstd_Tuple2_f89c4f6b { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_f89c4f6b;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_1827b603;
t_12 = k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b();
r_96 = Tstd_Tuple2_f89c4f6b { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_1827b603;
let mut t_27: Tstrata_types_Result_1827b603;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_f89c4f6b;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_1827b603;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_1827b603::C0(__f0) => {
let mut v_32: Tstd_Map_ca3cda9c;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_1827b603;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_53ab3231;
let mut r_80: Tstrata_types_Result_1827b603;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_53ab3231::C0(__f0) => {
let mut v_68: Tstrata_types_SettingDef;
let mut x_69: Tstrata_types_SettingId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_1827b603;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_cfe66c13_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_ca3cda9c;
t_74 = k_std_map_insert_7019178c_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_53ab3231::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_1827b603::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1827b603::C0(__f0) => {
let mut v_88: Tstd_Map_ca3cda9c;
let mut t_89: Tstrata_types_Result_1827b603;
v_88 = __f0;
t_89 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(v_88)) };
r_92 = Tstd_Tuple2_f89c4f6b { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_1827b603::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_1827b603;
v_90 = __f0;
t_91 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(v_90)) };
r_92 = Tstd_Tuple2_f89c4f6b { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_1827b603;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C1(t_14)) };
r_96 = Tstd_Tuple2_f89c4f6b { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b__nm_init() -> Tstrata_types_Result_1827b603 {
let mut t_0: Tstd_Map_ca3cda9c;
t_0 = k_std_map_empty_a2c469c7();
return Tstrata_types_Result_1827b603 { v: Arc::new(__nm_Tstrata_types_Result_1827b603::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b() -> Tstrata_types_Result_1827b603 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b, k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b__nm_init)) }

pub fn k_strata_substrate_product_parse_list_1bbbc158_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_27ef959f_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit>) -> Tstd_Tuple2_4b8b992a {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_4b8b992a;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_27ef959f_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_c923305f;
t_10 = k_strata_substrate_product_parse_list_27ef959f_u_k7468871a();
r_97 = Tstd_Tuple2_4b8b992a { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_4b8b992a;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_c923305f;
t_12 = k_strata_substrate_product_parse_list_27ef959f_u_k7468871a();
r_96 = Tstd_Tuple2_4b8b992a { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_c923305f;
let mut t_27: Tstrata_types_Result_c923305f;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_4b8b992a;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_27ef959f_u_k7468871a();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_c923305f;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c923305f::C0(__f0) => {
let mut v_32: Tstd_Map_918c0c4a;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_c923305f;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_0c3b7cdf;
let mut r_80: Tstrata_types_Result_c923305f;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_0c3b7cdf::C0(__f0) => {
let mut v_68: Tstrata_types_LedgerUnitDecl;
let mut x_69: Tstrata_types_LedgerUnit;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_c923305f;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_cccebae6_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_918c0c4a;
t_74 = k_std_map_insert_8c89215b_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_0c3b7cdf::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_c923305f::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c923305f::C0(__f0) => {
let mut v_88: Tstd_Map_918c0c4a;
let mut t_89: Tstrata_types_Result_c923305f;
v_88 = __f0;
t_89 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(v_88)) };
r_92 = Tstd_Tuple2_4b8b992a { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_c923305f::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_c923305f;
v_90 = __f0;
t_91 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(v_90)) };
r_92 = Tstd_Tuple2_4b8b992a { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_c923305f;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C1(t_14)) };
r_96 = Tstd_Tuple2_4b8b992a { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_27ef959f_u_k7468871a__nm_init() -> Tstrata_types_Result_c923305f {
let mut t_0: Tstd_Map_918c0c4a;
t_0 = k_std_map_empty_51f5c724();
return Tstrata_types_Result_c923305f { v: Arc::new(__nm_Tstrata_types_Result_c923305f::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_27ef959f_u_k7468871a() -> Tstrata_types_Result_c923305f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_27ef959f_u_k7468871a, k_strata_substrate_product_parse_list_27ef959f_u_k7468871a__nm_init)) }

pub fn k_strata_substrate_product_parse_list_27ef959f_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_4f74e55d_u(mut a0: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_549cf52b>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName>) -> Tstd_Tuple2_08d16738 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_08d16738;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_4f74e55d_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_e7d1b428;
t_10 = k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1();
r_97 = Tstd_Tuple2_08d16738 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_08d16738;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_e7d1b428;
t_12 = k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1();
r_96 = Tstd_Tuple2_08d16738 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_e7d1b428;
let mut t_27: Tstrata_types_Result_e7d1b428;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_08d16738;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_e7d1b428;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_e7d1b428::C0(__f0) => {
let mut v_32: Tstd_Map_19741f96;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_e7d1b428;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_549cf52b;
let mut r_80: Tstrata_types_Result_e7d1b428;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_549cf52b::C0(__f0) => {
let mut v_68: Tstrata_types_LedgerPoolDecl;
let mut x_69: Tstrata_types_LedgerPoolName;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_e7d1b428;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_b0354769_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_19741f96;
t_74 = k_std_map_insert_5d476e96_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_549cf52b::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_e7d1b428::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e7d1b428::C0(__f0) => {
let mut v_88: Tstd_Map_19741f96;
let mut t_89: Tstrata_types_Result_e7d1b428;
v_88 = __f0;
t_89 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(v_88)) };
r_92 = Tstd_Tuple2_08d16738 { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_e7d1b428::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_e7d1b428;
v_90 = __f0;
t_91 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(v_90)) };
r_92 = Tstd_Tuple2_08d16738 { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_e7d1b428;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C1(t_14)) };
r_96 = Tstd_Tuple2_08d16738 { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1__nm_init() -> Tstrata_types_Result_e7d1b428 {
let mut t_0: Tstd_Map_19741f96;
t_0 = k_std_map_empty_80467b7b();
return Tstrata_types_Result_e7d1b428 { v: Arc::new(__nm_Tstrata_types_Result_e7d1b428::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1() -> Tstrata_types_Result_e7d1b428 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1, k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1__nm_init)) }

pub fn k_strata_substrate_product_parse_list_4f74e55d_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_5a015007_u(mut a0: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<dyn Fn(Tstrata_types_SeparationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_SeparationId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b1c04f2e>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_SeparationDef) -> Tstrata_types_SeparationId>) -> Tstd_Tuple2_b488f046 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_b488f046;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_5a015007_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_68f31d50;
t_10 = k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6();
r_97 = Tstd_Tuple2_b488f046 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_b488f046;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_68f31d50;
t_12 = k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6();
r_96 = Tstd_Tuple2_b488f046 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_68f31d50;
let mut t_27: Tstrata_types_Result_68f31d50;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_b488f046;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_68f31d50;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_68f31d50::C0(__f0) => {
let mut v_32: Tstd_Map_f76c967d;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_68f31d50;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_b1c04f2e;
let mut r_80: Tstrata_types_Result_68f31d50;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_b1c04f2e::C0(__f0) => {
let mut v_68: Tstrata_types_SeparationDef;
let mut x_69: Tstrata_types_SeparationId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_68f31d50;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_9bc28bfd_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_f76c967d;
t_74 = k_std_map_insert_fcfffe62_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_b1c04f2e::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_68f31d50::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_68f31d50::C0(__f0) => {
let mut v_88: Tstd_Map_f76c967d;
let mut t_89: Tstrata_types_Result_68f31d50;
v_88 = __f0;
t_89 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(v_88)) };
r_92 = Tstd_Tuple2_b488f046 { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_68f31d50::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_68f31d50;
v_90 = __f0;
t_91 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(v_90)) };
r_92 = Tstd_Tuple2_b488f046 { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_68f31d50;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C1(t_14)) };
r_96 = Tstd_Tuple2_b488f046 { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6__nm_init() -> Tstrata_types_Result_68f31d50 {
let mut t_0: Tstd_Map_f76c967d;
t_0 = k_std_map_empty_e79d73a8();
return Tstrata_types_Result_68f31d50 { v: Arc::new(__nm_Tstrata_types_Result_68f31d50::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6() -> Tstrata_types_Result_68f31d50 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6, k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6__nm_init)) }

pub fn k_strata_substrate_product_parse_list_5a015007_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_764e8f80_u(mut a0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_19845a09>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId>) -> Tstd_Tuple2_9415a829 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_9415a829;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_764e8f80_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_5fa1f897;
t_10 = k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142();
r_97 = Tstd_Tuple2_9415a829 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_9415a829;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_5fa1f897;
t_12 = k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142();
r_96 = Tstd_Tuple2_9415a829 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_5fa1f897;
let mut t_27: Tstrata_types_Result_5fa1f897;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_9415a829;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_5fa1f897;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5fa1f897::C0(__f0) => {
let mut v_32: Tstd_Map_a25d6b91;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_5fa1f897;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_19845a09;
let mut r_80: Tstrata_types_Result_5fa1f897;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_19845a09::C0(__f0) => {
let mut v_68: Tstrata_types_TriggerDef;
let mut x_69: Tstrata_types_TriggerId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_5fa1f897;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_652e82ba_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_a25d6b91;
t_74 = k_std_map_insert_c0c5a642_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_19845a09::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_5fa1f897::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5fa1f897::C0(__f0) => {
let mut v_88: Tstd_Map_a25d6b91;
let mut t_89: Tstrata_types_Result_5fa1f897;
v_88 = __f0;
t_89 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(v_88)) };
r_92 = Tstd_Tuple2_9415a829 { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_5fa1f897::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_5fa1f897;
v_90 = __f0;
t_91 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(v_90)) };
r_92 = Tstd_Tuple2_9415a829 { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_5fa1f897;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C1(t_14)) };
r_96 = Tstd_Tuple2_9415a829 { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142__nm_init() -> Tstrata_types_Result_5fa1f897 {
let mut t_0: Tstd_Map_a25d6b91;
t_0 = k_std_map_empty_2954f082();
return Tstrata_types_Result_5fa1f897 { v: Arc::new(__nm_Tstrata_types_Result_5fa1f897::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142() -> Tstrata_types_Result_5fa1f897 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142, k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142__nm_init)) }

pub fn k_strata_substrate_product_parse_list_764e8f80_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_78c795db_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_94a80fa1>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_TokenDecl) -> Arc<String>>) -> Tstd_Tuple2_6e974609 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_6e974609;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_78c795db_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_527b125c;
t_10 = k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45();
r_97 = Tstd_Tuple2_6e974609 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_6e974609;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_527b125c;
t_12 = k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45();
r_96 = Tstd_Tuple2_6e974609 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_527b125c;
let mut t_27: Tstrata_types_Result_527b125c;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_6e974609;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_527b125c;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_527b125c::C0(__f0) => {
let mut v_32: Tstd_Map_19a9c94d;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_527b125c;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_94a80fa1;
let mut r_80: Tstrata_types_Result_527b125c;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_94a80fa1::C0(__f0) => {
let mut v_68: Tstrata_types_TokenDecl;
let mut x_69: Arc<String>;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_527b125c;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_e04d1dcc_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_19a9c94d;
t_74 = k_std_map_insert_0cec6db1_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_94a80fa1::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_527b125c::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_527b125c::C0(__f0) => {
let mut v_88: Tstd_Map_19a9c94d;
let mut t_89: Tstrata_types_Result_527b125c;
v_88 = __f0;
t_89 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(v_88)) };
r_92 = Tstd_Tuple2_6e974609 { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_527b125c::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_527b125c;
v_90 = __f0;
t_91 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(v_90)) };
r_92 = Tstd_Tuple2_6e974609 { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_527b125c;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C1(t_14)) };
r_96 = Tstd_Tuple2_6e974609 { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45__nm_init() -> Tstrata_types_Result_527b125c {
let mut t_0: Tstd_Map_19a9c94d;
t_0 = k_std_map_empty_de481d65();
return Tstrata_types_Result_527b125c { v: Arc::new(__nm_Tstrata_types_Result_527b125c::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45() -> Tstrata_types_Result_527b125c { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45, k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45__nm_init)) }

pub fn k_strata_substrate_product_parse_list_78c795db_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_8f85c32c_u(mut a0: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_HoldRuleId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_4b667a77>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_HoldRule) -> Tstrata_types_HoldRuleId>) -> Tstd_Tuple2_3e28698a {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_3e28698a;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_8f85c32c_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_a3fcc7b6;
t_10 = k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8();
r_97 = Tstd_Tuple2_3e28698a { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_3e28698a;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_a3fcc7b6;
t_12 = k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8();
r_96 = Tstd_Tuple2_3e28698a { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_a3fcc7b6;
let mut t_27: Tstrata_types_Result_a3fcc7b6;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_3e28698a;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_a3fcc7b6;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_a3fcc7b6::C0(__f0) => {
let mut v_32: Tstd_Map_b34b1416;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_a3fcc7b6;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_4b667a77;
let mut r_80: Tstrata_types_Result_a3fcc7b6;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_4b667a77::C0(__f0) => {
let mut v_68: Tstrata_types_HoldRule;
let mut x_69: Tstrata_types_HoldRuleId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_a3fcc7b6;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_549458a0_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_b34b1416;
t_74 = k_std_map_insert_8b46477e_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_4b667a77::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_a3fcc7b6::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a3fcc7b6::C0(__f0) => {
let mut v_88: Tstd_Map_b34b1416;
let mut t_89: Tstrata_types_Result_a3fcc7b6;
v_88 = __f0;
t_89 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(v_88)) };
r_92 = Tstd_Tuple2_3e28698a { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_a3fcc7b6::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_a3fcc7b6;
v_90 = __f0;
t_91 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(v_90)) };
r_92 = Tstd_Tuple2_3e28698a { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_a3fcc7b6;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C1(t_14)) };
r_96 = Tstd_Tuple2_3e28698a { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8__nm_init() -> Tstrata_types_Result_a3fcc7b6 {
let mut t_0: Tstd_Map_b34b1416;
t_0 = k_std_map_empty_2c7b9743();
return Tstrata_types_Result_a3fcc7b6 { v: Arc::new(__nm_Tstrata_types_Result_a3fcc7b6::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8() -> Tstrata_types_Result_a3fcc7b6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8, k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8__nm_init)) }

pub fn k_strata_substrate_product_parse_list_8f85c32c_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_9134bfda_u(mut a0: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<dyn Fn(Tstrata_types_TemplateId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TemplateId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_acf0c4f9>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_MailTemplateDecl) -> Tstrata_types_TemplateId>) -> Tstd_Tuple2_53688c0a {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_53688c0a;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_9134bfda_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_ba13e324;
t_10 = k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0();
r_97 = Tstd_Tuple2_53688c0a { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_53688c0a;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_ba13e324;
t_12 = k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0();
r_96 = Tstd_Tuple2_53688c0a { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_ba13e324;
let mut t_27: Tstrata_types_Result_ba13e324;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_53688c0a;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_ba13e324;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_ba13e324::C0(__f0) => {
let mut v_32: Tstd_Map_89c59361;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_ba13e324;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_acf0c4f9;
let mut r_80: Tstrata_types_Result_ba13e324;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_acf0c4f9::C0(__f0) => {
let mut v_68: Tstrata_types_MailTemplateDecl;
let mut x_69: Tstrata_types_TemplateId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_ba13e324;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_5bd37e71_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_89c59361;
t_74 = k_std_map_insert_bce1e17f_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_acf0c4f9::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_ba13e324::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ba13e324::C0(__f0) => {
let mut v_88: Tstd_Map_89c59361;
let mut t_89: Tstrata_types_Result_ba13e324;
v_88 = __f0;
t_89 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(v_88)) };
r_92 = Tstd_Tuple2_53688c0a { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_ba13e324::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_ba13e324;
v_90 = __f0;
t_91 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(v_90)) };
r_92 = Tstd_Tuple2_53688c0a { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_ba13e324;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C1(t_14)) };
r_96 = Tstd_Tuple2_53688c0a { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0__nm_init() -> Tstrata_types_Result_ba13e324 {
let mut t_0: Tstd_Map_89c59361;
t_0 = k_std_map_empty_35cc26e1();
return Tstrata_types_Result_ba13e324 { v: Arc::new(__nm_Tstrata_types_Result_ba13e324::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0() -> Tstrata_types_Result_ba13e324 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0, k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0__nm_init)) }

pub fn k_strata_substrate_product_parse_list_9134bfda_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_b3966baf_u(mut a0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<String>>) -> Tstd_Tuple2_9942f373 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_9942f373;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_b3966baf_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_f84ddcb6;
t_10 = k_strata_substrate_product_parse_list_b3966baf_u_k08c03369();
r_97 = Tstd_Tuple2_9942f373 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_9942f373;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_f84ddcb6;
t_12 = k_strata_substrate_product_parse_list_b3966baf_u_k08c03369();
r_96 = Tstd_Tuple2_9942f373 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_f84ddcb6;
let mut t_27: Tstrata_types_Result_f84ddcb6;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_9942f373;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_b3966baf_u_k08c03369();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_f84ddcb6;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_f84ddcb6::C0(__f0) => {
let mut v_32: Tstd_Map_25bae264;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_f84ddcb6;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_a53cdeae;
let mut r_80: Tstrata_types_Result_f84ddcb6;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_a53cdeae::C0(__f0) => {
let mut v_68: Tstrata_types_LedgerLimit;
let mut x_69: Arc<String>;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_f84ddcb6;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_f16136f5_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_25bae264;
t_74 = k_std_map_insert_557fbcc4_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_a53cdeae::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_f84ddcb6::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f84ddcb6::C0(__f0) => {
let mut v_88: Tstd_Map_25bae264;
let mut t_89: Tstrata_types_Result_f84ddcb6;
v_88 = __f0;
t_89 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(v_88)) };
r_92 = Tstd_Tuple2_9942f373 { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_f84ddcb6::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_f84ddcb6;
v_90 = __f0;
t_91 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(v_90)) };
r_92 = Tstd_Tuple2_9942f373 { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_f84ddcb6;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C1(t_14)) };
r_96 = Tstd_Tuple2_9942f373 { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_b3966baf_u_k08c03369__nm_init() -> Tstrata_types_Result_f84ddcb6 {
let mut t_0: Tstd_Map_25bae264;
t_0 = k_std_map_empty_99892e1c();
return Tstrata_types_Result_f84ddcb6 { v: Arc::new(__nm_Tstrata_types_Result_f84ddcb6::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_b3966baf_u_k08c03369() -> Tstrata_types_Result_f84ddcb6 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_b3966baf_u_k08c03369, k_strata_substrate_product_parse_list_b3966baf_u_k08c03369__nm_init)) }

pub fn k_strata_substrate_product_parse_list_b3966baf_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_c8ed93c0_u(mut a0: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ce2e1641>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId>) -> Tstd_Tuple2_f711689c {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_f711689c;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_c8ed93c0_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_d894e8d5;
t_10 = k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653();
r_97 = Tstd_Tuple2_f711689c { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_f711689c;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_d894e8d5;
t_12 = k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653();
r_96 = Tstd_Tuple2_f711689c { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_d894e8d5;
let mut t_27: Tstrata_types_Result_d894e8d5;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_f711689c;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_d894e8d5;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_d894e8d5::C0(__f0) => {
let mut v_32: Tstd_Map_2d8a65c3;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_d894e8d5;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_ce2e1641;
let mut r_80: Tstrata_types_Result_d894e8d5;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ce2e1641::C0(__f0) => {
let mut v_68: Tstrata_types_AutomationDef;
let mut x_69: Tstrata_types_WorkflowId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_d894e8d5;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_c4ce051a_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_2d8a65c3;
t_74 = k_std_map_insert_7e1520b1_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_ce2e1641::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_d894e8d5::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d894e8d5::C0(__f0) => {
let mut v_88: Tstd_Map_2d8a65c3;
let mut t_89: Tstrata_types_Result_d894e8d5;
v_88 = __f0;
t_89 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(v_88)) };
r_92 = Tstd_Tuple2_f711689c { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_d894e8d5::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_d894e8d5;
v_90 = __f0;
t_91 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(v_90)) };
r_92 = Tstd_Tuple2_f711689c { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_d894e8d5;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C1(t_14)) };
r_96 = Tstd_Tuple2_f711689c { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653__nm_init() -> Tstrata_types_Result_d894e8d5 {
let mut t_0: Tstd_Map_2d8a65c3;
t_0 = k_std_map_empty_6e5998d2();
return Tstrata_types_Result_d894e8d5 { v: Arc::new(__nm_Tstrata_types_Result_d894e8d5::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653() -> Tstrata_types_Result_d894e8d5 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653, k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653__nm_init)) }

pub fn k_strata_substrate_product_parse_list_c8ed93c0_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_f1f80a7e_u(mut a0: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId>) -> Tstd_Tuple2_6a359e6d {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_6a359e6d;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_f1f80a7e_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_381138ac;
t_10 = k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512();
r_97 = Tstd_Tuple2_6a359e6d { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_6a359e6d;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_381138ac;
t_12 = k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512();
r_96 = Tstd_Tuple2_6a359e6d { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_381138ac;
let mut t_27: Tstrata_types_Result_381138ac;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_6a359e6d;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_381138ac;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_381138ac::C0(__f0) => {
let mut v_32: Tstd_Map_4319e4a8;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_381138ac;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_ff1d8be6;
let mut r_80: Tstrata_types_Result_381138ac;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ff1d8be6::C0(__f0) => {
let mut v_68: Tstrata_types_TenantOperationDef;
let mut x_69: Tstrata_types_TenantOperationId;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_381138ac;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_62d58222_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_4319e4a8;
t_74 = k_std_map_insert_80c0a0e4_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_ff1d8be6::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_381138ac::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_381138ac::C0(__f0) => {
let mut v_88: Tstd_Map_4319e4a8;
let mut t_89: Tstrata_types_Result_381138ac;
v_88 = __f0;
t_89 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(v_88)) };
r_92 = Tstd_Tuple2_6a359e6d { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_381138ac::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_381138ac;
v_90 = __f0;
t_91 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(v_90)) };
r_92 = Tstd_Tuple2_6a359e6d { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_381138ac;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C1(t_14)) };
r_96 = Tstd_Tuple2_6a359e6d { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512__nm_init() -> Tstrata_types_Result_381138ac {
let mut t_0: Tstd_Map_4319e4a8;
t_0 = k_std_map_empty_40674507();
return Tstrata_types_Result_381138ac { v: Arc::new(__nm_Tstrata_types_Result_381138ac::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512() -> Tstrata_types_Result_381138ac { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512, k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512__nm_init)) }

pub fn k_strata_substrate_product_parse_list_f1f80a7e_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_list_f7a49db3_u(mut a0: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>, mut a1: Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<String>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bc05778e>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<String>, mut a6: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>, mut a7: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName>) -> Tstd_Tuple2_313657a9 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_97: Tstd_Tuple2_313657a9;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_list_f7a49db3_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_5e593781;
t_10 = k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec();
r_97 = Tstd_Tuple2_313657a9 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_96: Tstd_Tuple2_313657a9;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_5e593781;
t_12 = k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec();
r_96 = Tstd_Tuple2_313657a9 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_22: Arc<Vec<Tstrata_types_Json>>;
let mut t_23: Big;
let mut t_24: Big;
let mut t_25: Arc<Vec<Big>>;
let mut t_26: Tstrata_types_Result_5e593781;
let mut t_27: Tstrata_types_Result_5e593781;
let mut t_29: u64;
let mut t_30: u64;
let mut r_92: Tstd_Tuple2_313657a9;
v_22 = __f0;
t_23 = Big::S(0i64);
t_24 = __nm_bofu((((v_22.len() as u64)) as u128));
t_25 = k_std_array_range_b5e8a0dd_u(t_23, t_24);
t_26 = k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec();
t_27 = t_26;
t_29 = 0u64;
t_30 = (t_25.len() as u64);
'l_L_31: loop {
__nm_tick("strata.substrate.product.parse_list");
let mut t_28: Big;
let mut r_87: Tstrata_types_Result_5e593781;
if ((((t_29) >= (t_30)) as u8)) != 0 {
break 'l_L_31;
} else {
}
t_28 = t_25[__nm_ix(t_29)].clone();
{ let __nm_s = t_27.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_5e593781::C0(__f0) => {
let mut v_32: Tstd_Map_d4f4b733;
let mut t_33: Big;
let mut x_34: Tstrata_types_Json;
let mut r_61: Arc<String>;
let mut x_62: Arc<String>;
let mut x_63: Tstrata_types_Json;
let mut t_64: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_65: Tstd_Tuple2_df67bd7f;
let mut r_85: Tstrata_types_Result_5e593781;
v_32 = __f0.clone();
t_33 = __nm_bofu((((v_22.len() as u64)) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (__nm_ble(t_33, t_28.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_list", &*{"array: out of bounds"});
} else {
}
x_34 = v_22[__nm_ix(((__nm_btos(t_28.clone())) as u64))].clone();
{ let __nm_s = x_34.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_44: Tstd_Map_3e2222ea;
let mut t_45: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_46: Tstd_Option_3ee93bd4;
let mut r_60: Arc<String>;
v_44 = __f0.clone();
t_45 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_46 = k_std_map_get_a108ffd7_u(t_45, v_44, a5.clone());
{ let __nm_s = t_46;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_47: Arc<String>;
t_47 = __nm_bdec(t_28);
r_60 = __nm_cat(__nm_t35a775124da7c412(), &*{t_47});
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_59: Arc<String>;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_54: Arc<String>;
v_54 = __f0;
r_59 = v_54;
}
_ => {
let mut t_49: Arc<String>;
t_49 = __nm_bdec(t_28);
r_59 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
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
r_61 = r_60;
}
_ => {
let mut t_35: Arc<String>;
t_35 = __nm_bdec(t_28);
r_61 = __nm_cat(__nm_t35a775124da7c412(), &*{t_35});
}
}
}
x_62 = r_61;
x_63 = k_strata_substrate_product_snake_keys_3a8f97f5(x_34);
t_64 = (&*(a6.clone()))(x_63);
t_65 = (&*(t_64))(x_62.clone());
{ let __nm_s = t_65.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut t_67: Tstrata_types_Result_bc05778e;
let mut r_80: Tstrata_types_Result_5e593781;
t_67 = (&*(a2.clone()))(t_65.f_1);
{ let __nm_s = t_67;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bc05778e::C0(__f0) => {
let mut v_68: Tstrata_types_CapabilityDef;
let mut x_69: Tstrata_types_CapabilityName;
let mut t_70: u8;
let mut r_75: Tstrata_types_Result_5e593781;
v_68 = __f0;
x_69 = (&*(a7.clone()))(v_68.clone());
t_70 = k_std_map_has_0c120a9d_u(a0.clone(), v_32.clone(), x_69.clone());
if (t_70) != 0 {
let mut t_71: Arc<String>;
let mut t_72: Arc<String>;
let mut t_73: Tstrata_substrate_product_BundleError;
t_71 = (&*(a1.clone()))(x_69);
t_72 = __nm_cat(t_71, &*{" is declared twice"});
t_73 = (&*(x_5.clone()))(t_72);
r_75 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_73)) };
} else {
let mut t_74: Tstd_Map_d4f4b733;
t_74 = k_std_map_insert_5775c0c6_u(a0.clone(), v_32, x_69, v_68);
r_75 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(t_74)) };
}
r_80 = r_75;
}
__nm_Tstrata_types_Result_bc05778e::C1(__f0) => {
let mut v_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Arc<String>;
let mut t_79: Tstrata_substrate_product_BundleError;
v_76 = __f0;
t_77 = __nm_cat(x_62, &*{": "});
t_78 = __nm_cat(t_77, &*{v_76});
t_79 = (&*(x_5.clone()))(t_78);
r_80 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_79)) };
}
_ => {
__nm_trap();
}
}
}
r_85 = r_80;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_81: Arc<String>;
let mut t_82: Arc<String>;
let mut t_83: Arc<String>;
let mut t_84: Tstrata_substrate_product_BundleError;
v_81 = __f0;
t_82 = __nm_cat(x_62, &*{": "});
t_83 = __nm_cat(t_82, &*{v_81});
t_84 = (&*(x_5.clone()))(t_83);
r_85 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_84)) };
}
_ => {
__nm_trap();
}
}
}
r_87 = r_85;
}
__nm_Tstrata_types_Result_5e593781::C1(__f0) => {
r_87 = t_27;
}
_ => {
__nm_trap();
}
}
}
t_27 = r_87;
t_29 = (t_29).wrapping_add(1u64);
}
{ let __nm_s = t_27;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5e593781::C0(__f0) => {
let mut v_88: Tstd_Map_d4f4b733;
let mut t_89: Tstrata_types_Result_5e593781;
v_88 = __f0;
t_89 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(v_88)) };
r_92 = Tstd_Tuple2_313657a9 { f_0: t_89, f_1: x_7 };
}
__nm_Tstrata_types_Result_5e593781::C1(__f0) => {
let mut v_90: Tstrata_substrate_product_BundleError;
let mut t_91: Tstrata_types_Result_5e593781;
v_90 = __f0;
t_91 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(v_90)) };
r_92 = Tstd_Tuple2_313657a9 { f_0: t_91, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_96 = r_92;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_5e593781;
t_14 = (&*(x_5))(__nm_t4c39fa0a258d0ae0());
t_15 = Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C1(t_14)) };
r_96 = Tstd_Tuple2_313657a9 { f_0: t_15, f_1: x_7 };
}
}
}
r_97 = r_96;
}
_ => {
__nm_trap();
}
}
}
return r_97;
}

fn k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec__nm_init() -> Tstrata_types_Result_5e593781 {
let mut t_0: Tstd_Map_d4f4b733;
t_0 = k_std_map_empty_c595c352();
return Tstrata_types_Result_5e593781 { v: Arc::new(__nm_Tstrata_types_Result_5e593781::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec() -> Tstrata_types_Result_5e593781 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec, k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec__nm_init)) }

pub fn k_strata_substrate_product_parse_list_f7a49db3_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_00411a99_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_165047e6>, mut a1: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_02d8adfa>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_33874c05 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_33874c05;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_00411a99_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_64a2a18d;
t_10 = k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2();
r_93 = Tstd_Tuple2_33874c05 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_33874c05;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_64a2a18d;
t_12 = k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2();
r_92 = Tstd_Tuple2_33874c05 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_33874c05;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_165047e6>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_af50785b;
let mut r_88: Tstd_Tuple2_33874c05;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_165047e6 { k_strata_substrate_product_parse_map_00411a99_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_165047e6>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_bf08baea_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_af50785b::C0(__f0) => {
let mut v_83: Tstd_Map_d57eb5a3;
let mut t_84: Tstrata_types_Result_64a2a18d;
v_83 = __f0;
t_84 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C0(v_83)) };
r_88 = Tstd_Tuple2_33874c05 { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_af50785b::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_64a2a18d;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C1(t_86)) };
r_88 = Tstd_Tuple2_33874c05 { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_64a2a18d;
v_89 = __f0;
t_90 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C1(v_89)) };
r_91 = Tstd_Tuple2_33874c05 { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_64a2a18d;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C1(t_14)) };
r_92 = Tstd_Tuple2_33874c05 { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c, k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c__nm_init)) }

fn k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2__nm_init() -> Tstrata_types_Result_64a2a18d {
let mut t_0: Tstd_Map_d57eb5a3;
t_0 = k_std_map_empty_4b941242();
return Tstrata_types_Result_64a2a18d { v: Arc::new(__nm_Tstrata_types_Result_64a2a18d::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2() -> Tstrata_types_Result_64a2a18d { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2, k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2__nm_init)) }

pub fn k_strata_substrate_product_parse_map_00411a99_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_12b0c934_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_d86628b4>, mut a1: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_6d293c10>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_8b11824a {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_8b11824a;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_12b0c934_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_689205c2;
t_10 = k_strata_substrate_product_parse_map_12b0c934_u_k11789278();
r_93 = Tstd_Tuple2_8b11824a { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_8b11824a;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_689205c2;
t_12 = k_strata_substrate_product_parse_map_12b0c934_u_k11789278();
r_92 = Tstd_Tuple2_8b11824a { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_8b11824a;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_d86628b4>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_1ad2654c;
let mut r_88: Tstd_Tuple2_8b11824a;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_d86628b4 { k_strata_substrate_product_parse_map_12b0c934_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_d86628b4>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_795c71b3_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1ad2654c::C0(__f0) => {
let mut v_83: Tstd_Map_c971934e;
let mut t_84: Tstrata_types_Result_689205c2;
v_83 = __f0;
t_84 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C0(v_83)) };
r_88 = Tstd_Tuple2_8b11824a { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_1ad2654c::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_689205c2;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C1(t_86)) };
r_88 = Tstd_Tuple2_8b11824a { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_689205c2;
v_89 = __f0;
t_90 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C1(v_89)) };
r_91 = Tstd_Tuple2_8b11824a { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_689205c2;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C1(t_14)) };
r_92 = Tstd_Tuple2_8b11824a { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_12b0c934_u_k11789278__nm_init() -> Tstrata_types_Result_689205c2 {
let mut t_0: Tstd_Map_c971934e;
t_0 = k_std_map_empty_ab6a9b92();
return Tstrata_types_Result_689205c2 { v: Arc::new(__nm_Tstrata_types_Result_689205c2::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_12b0c934_u_k11789278() -> Tstrata_types_Result_689205c2 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_12b0c934_u_k11789278, k_strata_substrate_product_parse_map_12b0c934_u_k11789278__nm_init)) }

fn k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad, k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad__nm_init)) }

pub fn k_strata_substrate_product_parse_map_12b0c934_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_8e211b41>, mut a1: Arc<dyn Fn(Tstrata_types_ViewId) -> Arc<dyn Fn(Tstrata_types_ViewId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cc5ebdc6>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_0b505f21 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_0b505f21;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_1fe2ec6a_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_1af50578;
t_10 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3();
r_93 = Tstd_Tuple2_0b505f21 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_0b505f21;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_1af50578;
t_12 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3();
r_92 = Tstd_Tuple2_0b505f21 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_0b505f21;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_8e211b41>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_edba7f23;
let mut r_88: Tstd_Tuple2_0b505f21;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_8e211b41 { k_strata_substrate_product_parse_map_1fe2ec6a_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_8e211b41>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_b6127643_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_edba7f23::C0(__f0) => {
let mut v_83: Tstd_Map_2cf67cf9;
let mut t_84: Tstrata_types_Result_1af50578;
v_83 = __f0;
t_84 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C0(v_83)) };
r_88 = Tstd_Tuple2_0b505f21 { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_edba7f23::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_1af50578;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C1(t_86)) };
r_88 = Tstd_Tuple2_0b505f21 { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_1af50578;
v_89 = __f0;
t_90 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C1(v_89)) };
r_91 = Tstd_Tuple2_0b505f21 { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_1af50578;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C1(t_14)) };
r_92 = Tstd_Tuple2_0b505f21 { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe, k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe__nm_init)) }

fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3__nm_init() -> Tstrata_types_Result_1af50578 {
let mut t_0: Tstd_Map_2cf67cf9;
t_0 = k_std_map_empty_440c0bca();
return Tstrata_types_Result_1af50578 { v: Arc::new(__nm_Tstrata_types_Result_1af50578::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3() -> Tstrata_types_Result_1af50578 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3, k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3__nm_init)) }

pub fn k_strata_substrate_product_parse_map_1fe2ec6a_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_23b0cd18_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bf59562b>, mut a1: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_27f18560>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_26b73618 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_26b73618;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_23b0cd18_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_e95f812c;
t_10 = k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902();
r_93 = Tstd_Tuple2_26b73618 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_26b73618;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_e95f812c;
t_12 = k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902();
r_92 = Tstd_Tuple2_26b73618 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_26b73618;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_26e20af4;
let mut r_88: Tstd_Tuple2_26b73618;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_bf59562b { k_strata_substrate_product_parse_map_23b0cd18_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_bf59562b>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_0b1ae323_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_26e20af4::C0(__f0) => {
let mut v_83: Tstd_Map_074347ad;
let mut t_84: Tstrata_types_Result_e95f812c;
v_83 = __f0;
t_84 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C0(v_83)) };
r_88 = Tstd_Tuple2_26b73618 { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_26e20af4::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_e95f812c;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C1(t_86)) };
r_88 = Tstd_Tuple2_26b73618 { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_e95f812c;
v_89 = __f0;
t_90 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C1(v_89)) };
r_91 = Tstd_Tuple2_26b73618 { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_e95f812c;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C1(t_14)) };
r_92 = Tstd_Tuple2_26b73618 { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee, k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee__nm_init)) }

fn k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902__nm_init() -> Tstrata_types_Result_e95f812c {
let mut t_0: Tstd_Map_074347ad;
t_0 = k_std_map_empty_b421d5ee();
return Tstrata_types_Result_e95f812c { v: Arc::new(__nm_Tstrata_types_Result_e95f812c::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902() -> Tstrata_types_Result_e95f812c { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902, k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902__nm_init)) }

pub fn k_strata_substrate_product_parse_map_23b0cd18_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_68ffad28_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5974e53d>, mut a1: Arc<dyn Fn(Tstrata_types_SegmentKey) -> Arc<dyn Fn(Tstrata_types_SegmentKey) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_7ab096cd>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_befa5c50 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_befa5c50;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_68ffad28_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_70bc78bf;
t_10 = k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d();
r_93 = Tstd_Tuple2_befa5c50 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_befa5c50;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_70bc78bf;
t_12 = k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d();
r_92 = Tstd_Tuple2_befa5c50 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_befa5c50;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_68ffad28_u_k528eded5();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5974e53d>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_ad75409e;
let mut r_88: Tstd_Tuple2_befa5c50;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5974e53d { k_strata_substrate_product_parse_map_68ffad28_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5974e53d>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_2be91ea2_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ad75409e::C0(__f0) => {
let mut v_83: Tstd_Map_3b27ed69;
let mut t_84: Tstrata_types_Result_70bc78bf;
v_83 = __f0;
t_84 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C0(v_83)) };
r_88 = Tstd_Tuple2_befa5c50 { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_ad75409e::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_70bc78bf;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C1(t_86)) };
r_88 = Tstd_Tuple2_befa5c50 { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_70bc78bf;
v_89 = __f0;
t_90 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C1(v_89)) };
r_91 = Tstd_Tuple2_befa5c50 { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_70bc78bf;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C1(t_14)) };
r_92 = Tstd_Tuple2_befa5c50 { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d__nm_init() -> Tstrata_types_Result_70bc78bf {
let mut t_0: Tstd_Map_3b27ed69;
t_0 = k_std_map_empty_c5d141f4();
return Tstrata_types_Result_70bc78bf { v: Arc::new(__nm_Tstrata_types_Result_70bc78bf::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d() -> Tstrata_types_Result_70bc78bf { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d, k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d__nm_init)) }

fn k_strata_substrate_product_parse_map_68ffad28_u_k528eded5__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_68ffad28_u_k528eded5() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_68ffad28_u_k528eded5, k_strata_substrate_product_parse_map_68ffad28_u_k528eded5__nm_init)) }

pub fn k_strata_substrate_product_parse_map_68ffad28_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_7a6d4389_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_5d158359>, mut a1: Arc<dyn Fn(Tstrata_types_PolicyId) -> Arc<dyn Fn(Tstrata_types_PolicyId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_cb6346e9>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_6c0f117f {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_6c0f117f;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_7a6d4389_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_8686fe9c;
t_10 = k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd();
r_93 = Tstd_Tuple2_6c0f117f { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_6c0f117f;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_8686fe9c;
t_12 = k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd();
r_92 = Tstd_Tuple2_6c0f117f { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_6c0f117f;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5d158359>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_db0b5a61;
let mut r_88: Tstd_Tuple2_6c0f117f;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_5d158359 { k_strata_substrate_product_parse_map_7a6d4389_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_5d158359>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_c23f7c16_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_db0b5a61::C0(__f0) => {
let mut v_83: Tstd_Map_c09b7cca;
let mut t_84: Tstrata_types_Result_8686fe9c;
v_83 = __f0;
t_84 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C0(v_83)) };
r_88 = Tstd_Tuple2_6c0f117f { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_db0b5a61::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_8686fe9c;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C1(t_86)) };
r_88 = Tstd_Tuple2_6c0f117f { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_8686fe9c;
v_89 = __f0;
t_90 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C1(v_89)) };
r_91 = Tstd_Tuple2_6c0f117f { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_8686fe9c;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C1(t_14)) };
r_92 = Tstd_Tuple2_6c0f117f { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3, k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3__nm_init)) }

fn k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd__nm_init() -> Tstrata_types_Result_8686fe9c {
let mut t_0: Tstd_Map_c09b7cca;
t_0 = k_std_map_empty_a1d39b7e();
return Tstrata_types_Result_8686fe9c { v: Arc::new(__nm_Tstrata_types_Result_8686fe9c::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd() -> Tstrata_types_Result_8686fe9c { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd, k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd__nm_init)) }

pub fn k_strata_substrate_product_parse_map_7a6d4389_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_b458f903>, mut a1: Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_e536e12a>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_9db3c99f {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_9db3c99f;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_ae7dd33d_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_6816c1b3;
t_10 = k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264();
r_93 = Tstd_Tuple2_9db3c99f { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_9db3c99f;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_6816c1b3;
t_12 = k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264();
r_92 = Tstd_Tuple2_9db3c99f { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_9db3c99f;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_b458f903>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_5978ea5a;
let mut r_88: Tstd_Tuple2_9db3c99f;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_b458f903 { k_strata_substrate_product_parse_map_ae7dd33d_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_b458f903>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_6630efe6_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5978ea5a::C0(__f0) => {
let mut v_83: Tstd_Map_8000f1a8;
let mut t_84: Tstrata_types_Result_6816c1b3;
v_83 = __f0;
t_84 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C0(v_83)) };
r_88 = Tstd_Tuple2_9db3c99f { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_5978ea5a::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_6816c1b3;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C1(t_86)) };
r_88 = Tstd_Tuple2_9db3c99f { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_6816c1b3;
v_89 = __f0;
t_90 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C1(v_89)) };
r_91 = Tstd_Tuple2_9db3c99f { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_6816c1b3;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C1(t_14)) };
r_92 = Tstd_Tuple2_9db3c99f { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264__nm_init() -> Tstrata_types_Result_6816c1b3 {
let mut t_0: Tstd_Map_8000f1a8;
t_0 = k_std_map_empty_e2f99e6f();
return Tstrata_types_Result_6816c1b3 { v: Arc::new(__nm_Tstrata_types_Result_6816c1b3::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264() -> Tstrata_types_Result_6816c1b3 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264, k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264__nm_init)) }

fn k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae, k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae__nm_init)) }

pub fn k_strata_substrate_product_parse_map_ae7dd33d_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u(mut a0: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_1a60211b>, mut a1: Arc<dyn Fn(Tstrata_types_QueryId) -> Arc<dyn Fn(Tstrata_types_QueryId) -> Tstd_Ordering>>, mut a2: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff7d1914>, mut a3: Tstd_Map_3e2222ea, mut a4: Arc<String>, mut a5: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) -> Tstd_Tuple2_f348a204 {
let mut t_0: Arc<String>;
let mut x_1: Arc<String>;
let mut x_5: Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>;
let mut t_6: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_7: Tstd_Map_3e2222ea;
let mut t_8: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_9: Tstd_Option_3ee93bd4;
let mut r_93: Tstd_Tuple2_f348a204;
t_0 = __nm_cat(__nm_t8eadb1458a59a45f(), &*{a4.clone()});
x_1 = __nm_cat(t_0, &*{": "});
x_5 = { let __c0 = x_1; (Arc::new(move |_a0: Arc<String>| -> Tstrata_substrate_product_BundleError { k_strata_substrate_product_parse_map_b93eaa0e_u_l_2(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_substrate_product_BundleError>) };
t_6 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_7 = k_std_map_remove_4051ab66_u(t_6, a3.clone(), a4.clone());
t_8 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_9 = k_std_map_get_a108ffd7_u(t_8, a3, a4);
{ let __nm_s = t_9;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_10: Tstrata_types_Result_fa2f71ab;
t_10 = k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f();
r_93 = Tstd_Tuple2_f348a204 { f_0: t_10, f_1: x_7 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_11: Tstrata_types_Json;
let mut r_92: Tstd_Tuple2_f348a204;
v_11 = __f0;
{ let __nm_s = v_11;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_12: Tstrata_types_Result_fa2f71ab;
t_12 = k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f();
r_92 = Tstd_Tuple2_f348a204 { f_0: t_12, f_1: x_7 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_25: Tstd_Map_3e2222ea;
let mut t_26: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_27: Tstrata_types_Result_8e9abfbe;
let mut t_28: Tstrata_types_Result_8e9abfbe;
let mut t_30: u64;
let mut t_31: u64;
let mut r_91: Tstd_Tuple2_f348a204;
v_25 = __f0;
t_26 = k_std_map_entries_cdcfb600(v_25);
t_27 = k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7();
t_28 = t_27;
t_30 = 0u64;
t_31 = (t_26.len() as u64);
'l_L_32: loop {
__nm_tick("strata.substrate.product.parse_map");
let mut t_29: Tstd_Tuple2_10f8778a;
let mut r_75: Tstrata_types_Result_8e9abfbe;
if ((((t_30) >= (t_31)) as u8)) != 0 {
break 'l_L_32;
} else {
}
t_29 = t_26[__nm_ix(t_30)].clone();
{ let __nm_s = t_28.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut x_34: Tstrata_types_Json;
let mut t_35: Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>;
let mut t_36: Tstd_Tuple2_df67bd7f;
let mut r_73: Tstrata_types_Result_8e9abfbe;
v_33 = __f0.clone();
x_34 = k_strata_substrate_product_snake_keys_3a8f97f5(t_29.f_1);
t_35 = (&*(a5.clone()))(x_34);
t_36 = (&*(t_35))(t_29.f_0.clone());
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6525f067::C0(__f0) => {
let mut r_53: Tstd_Option_ac72a09a;
let mut r_68: Tstrata_types_Result_8e9abfbe;
{ let __nm_s = t_36.f_1.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_42: Tstd_Map_3e2222ea;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_44: Tstd_Option_3ee93bd4;
let mut r_52: Tstd_Option_ac72a09a;
v_42 = __f0.clone();
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_44 = k_std_map_get_a108ffd7_u(t_43, v_42, __nm_tfde4253a55b7c4de());
{ let __nm_s = t_44;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_52 = __nm_ce976b50b3a22bcf2();
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_45: Tstrata_types_Json;
let mut r_51: Tstd_Option_ac72a09a;
v_45 = __f0;
{ let __nm_s = v_45;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_48: Arc<String>;
v_48 = __f0;
r_51 = Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C1(v_48)) };
}
_ => {
r_51 = __nm_ce976b50b3a22bcf2();
}
}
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
r_53 = __nm_ce976b50b3a22bcf2();
}
}
}
{ let __nm_s = r_53;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_ac72a09a::C0 => {
let mut t_54: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_55: Tstd_Map_3e2222ea;
t_54 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_55 = k_std_map_insert_a965dc39_u(t_54, v_33, t_29.f_0, t_36.f_1);
r_68 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_55)) };
}
__nm_Tstd_Option_ac72a09a::C1(__f0) => {
let mut v_56: Arc<String>;
let mut t_57: u8;
let mut r_67: Tstrata_types_Result_8e9abfbe;
v_56 = __f0;
t_57 = __nm_seq(&*{v_56.clone()}, &*{t_29.f_0.clone()});
if (t_57) != 0 {
let mut t_58: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_59: Tstd_Map_3e2222ea;
t_58 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_59 = k_std_map_insert_a965dc39_u(t_58, v_33, t_29.f_0, t_36.f_1);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_59)) };
} else {
let mut t_60: Arc<String>;
let mut t_61: Arc<String>;
let mut t_62: Arc<String>;
let mut t_63: Arc<String>;
let mut t_64: Arc<String>;
let mut t_65: Arc<String>;
let mut t_66: Tstrata_substrate_product_BundleError;
t_60 = __nm_cat(t_29.f_0.clone(), &*{" is keyed "});
t_61 = k_strata_kernel_debug_str_366768f8(t_29.f_0);
t_62 = __nm_cat(t_60, &*{t_61});
t_63 = __nm_cat(t_62, &*{" but names itself "});
t_64 = k_strata_kernel_debug_str_366768f8(v_56);
t_65 = __nm_cat(t_63, &*{t_64});
t_66 = (&*(x_5.clone()))(t_65);
r_67 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_66)) };
}
r_68 = r_67;
}
_ => {
__nm_trap();
}
}
}
r_73 = r_68;
}
__nm_Tstrata_types_Result_6525f067::C1(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: Arc<String>;
let mut t_71: Arc<String>;
let mut t_72: Tstrata_substrate_product_BundleError;
v_69 = __f0;
t_70 = __nm_cat(t_29.f_0, &*{": "});
t_71 = __nm_cat(t_70, &*{v_69});
t_72 = (&*(x_5.clone()))(t_71);
r_73 = Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C1(t_72)) };
}
_ => {
__nm_trap();
}
}
}
r_75 = r_73;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
r_75 = t_28;
}
_ => {
__nm_trap();
}
}
}
t_28 = r_75;
t_30 = (t_30).wrapping_add(1u64);
}
{ let __nm_s = t_28;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_8e9abfbe::C0(__f0) => {
let mut v_76: Tstd_Map_3e2222ea;
let mut t_80: Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_1a60211b>;
let mut t_81: Tstrata_types_Json;
let mut t_82: Tstrata_types_Result_ea2749df;
let mut r_88: Tstd_Tuple2_f348a204;
v_76 = __f0;
t_80 = { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstrata_types_Result_1a60211b { k_strata_substrate_product_parse_map_b93eaa0e_u_l_77(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstrata_types_Result_1a60211b>) };
t_81 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(v_76)) };
t_82 = k_strata_kernel_json_de_map_5bbe4a74_u(a1, t_80, a2, t_81);
{ let __nm_s = t_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_ea2749df::C0(__f0) => {
let mut v_83: Tstd_Map_83000ed9;
let mut t_84: Tstrata_types_Result_fa2f71ab;
v_83 = __f0;
t_84 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C0(v_83)) };
r_88 = Tstd_Tuple2_f348a204 { f_0: t_84, f_1: x_7 };
}
__nm_Tstrata_types_Result_ea2749df::C1(__f0) => {
let mut v_85: Arc<String>;
let mut t_86: Tstrata_substrate_product_BundleError;
let mut t_87: Tstrata_types_Result_fa2f71ab;
v_85 = __f0;
t_86 = (&*(x_5))(v_85);
t_87 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C1(t_86)) };
r_88 = Tstd_Tuple2_f348a204 { f_0: t_87, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_91 = r_88;
}
__nm_Tstrata_types_Result_8e9abfbe::C1(__f0) => {
let mut v_89: Tstrata_substrate_product_BundleError;
let mut t_90: Tstrata_types_Result_fa2f71ab;
v_89 = __f0;
t_90 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C1(v_89)) };
r_91 = Tstd_Tuple2_f348a204 { f_0: t_90, f_1: x_7 };
}
_ => {
__nm_trap();
}
}
}
r_92 = r_91;
}
_ => {
let mut t_14: Tstrata_substrate_product_BundleError;
let mut t_15: Tstrata_types_Result_fa2f71ab;
t_14 = (&*(x_5))(__nm_td21fbfbf7b422280());
t_15 = Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C1(t_14)) };
r_92 = Tstd_Tuple2_f348a204 { f_0: t_15, f_1: x_7 };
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

fn k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7__nm_init() -> Tstrata_types_Result_8e9abfbe {
let mut t_0: Tstd_Map_3e2222ea;
t_0 = k_std_map_empty_0cbb3f3c();
return Tstrata_types_Result_8e9abfbe { v: Arc::new(__nm_Tstrata_types_Result_8e9abfbe::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7() -> Tstrata_types_Result_8e9abfbe { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7, k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7__nm_init)) }

fn k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f__nm_init() -> Tstrata_types_Result_fa2f71ab {
let mut t_0: Tstd_Map_83000ed9;
t_0 = k_std_map_empty_635fc13a();
return Tstrata_types_Result_fa2f71ab { v: Arc::new(__nm_Tstrata_types_Result_fa2f71ab::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f() -> Tstrata_types_Result_fa2f71ab { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f, k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f__nm_init)) }

pub fn k_strata_substrate_product_parse_map_b93eaa0e_u_l_2(mut cp_3: Arc<String>, mut a0: Arc<String>) -> Tstrata_substrate_product_BundleError {
let mut t_4: Arc<String>;
t_4 = __nm_cat(cp_3, &*{a0});
return k_strata_substrate_product_BundleError_inv_c219b889(t_4);
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_93285e6e {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_1: Tstd_Option_3ee93bd4;
let mut r_43: Tstd_Tuple2_93285e6e;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_1 = k_std_map_get_a108ffd7_u(t_0, a0.clone(), __nm_t32680c0c293add69());
{ let __nm_s = t_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_2: Tstrata_types_Result_d629980e;
let mut t_3: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_4: Tstd_Map_3e2222ea;
t_2 = k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b();
t_3 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_4 = k_std_map_remove_4051ab66_u(t_3, a0, __nm_t32680c0c293add69());
r_43 = Tstd_Tuple2_93285e6e { f_0: t_2, f_1: t_4 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_5: Tstrata_types_Json;
let mut r_42: Tstd_Tuple2_93285e6e;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_6: Tstrata_types_Result_d629980e;
let mut t_7: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_8: Tstd_Map_3e2222ea;
t_6 = k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b();
t_7 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_8 = k_std_map_remove_4051ab66_u(t_7, a0, __nm_t32680c0c293add69());
r_42 = Tstd_Tuple2_93285e6e { f_0: t_6, f_1: t_8 };
}
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_33: Tstd_Map_3e2222ea;
let mut t_34: Big;
let mut t_35: Tstd_Tuple2_57f12d19;
let mut t_36: Tstd_Tuple2_57f12d19;
let mut r_39: Tstrata_types_Result_d629980e;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Tstd_Map_3e2222ea;
v_33 = __f0;
t_34 = Big::S(0i64);
t_35 = k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3();
t_36 = k_strata_substrate_product_parse_role_perm_e0122ea4_u(v_33, t_34, t_35);
{ let __nm_s = t_36.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_39 = Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C0(t_36.f_1)) };
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
let mut v_38: Tstrata_substrate_product_BundleError;
v_38 = __f0;
r_39 = Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C1(v_38)) };
}
_ => {
__nm_trap();
}
}
}
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_std_map_remove_4051ab66_u(t_40, a0, __nm_t32680c0c293add69());
r_42 = Tstd_Tuple2_93285e6e { f_0: r_39, f_1: t_41 };
}
_ => {
let mut t_10: Arc<String>;
let mut t_11: Tstrata_substrate_product_BundleError;
let mut t_12: Tstrata_types_Result_d629980e;
let mut t_13: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_14: Tstd_Map_3e2222ea;
t_10 = k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da();
t_11 = k_strata_substrate_product_BundleError_inv_c219b889(t_10);
t_12 = Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C1(t_11)) };
t_13 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_14 = k_std_map_remove_4051ab66_u(t_13, a0, __nm_t32680c0c293add69());
r_42 = Tstd_Tuple2_93285e6e { f_0: t_12, f_1: t_14 };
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

fn k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da__nm_init() -> Arc<String> {
return __nm_cat(__nm_t18b6ebaeee86299a(), &*{"must be a map from a role id to its permissions"});
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da, k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da__nm_init)) }

fn k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3__nm_init() -> Tstd_Tuple2_57f12d19 {
let mut t_0: Tstrata_types_Result_c86416eb;
let mut t_1: Tstd_Map_31574068;
t_0 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
t_1 = k_std_map_empty_91e5b045();
return Tstd_Tuple2_57f12d19 { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3() -> Tstd_Tuple2_57f12d19 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3, k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3__nm_init)) }

fn k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b__nm_init() -> Tstrata_types_Result_d629980e {
let mut t_0: Tstd_Map_31574068;
t_0 = k_std_map_empty_91e5b045();
return Tstrata_types_Result_d629980e { v: Arc::new(__nm_Tstrata_types_Result_d629980e::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b() -> Tstrata_types_Result_d629980e { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b, k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b__nm_init)) }

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u(mut a0: Tstd_Map_3e2222ea, mut a1: Big, mut a2: Tstd_Tuple2_57f12d19) -> Tstd_Tuple2_57f12d19 {
'l_tail: loop {
__nm_tick("strata.substrate.product.parse_role_permissions/loop0");
let mut t_0: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_1: Big;
let mut t_2: u8;
let mut r_74: Tstd_Tuple2_57f12d19;
t_0 = k_std_map_entries_cdcfb600(a0.clone());
t_1 = __nm_bofu(((({t_0}.len() as u64)) as u128));
t_2 = __nm_blt(a1.clone(), t_1);
if (t_2) != 0 {
let mut x_3: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_4: Big;
let mut x_5: Tstd_Tuple2_10f8778a;
let mut r_66: Tstd_Tuple2_57f12d19;
let mut x_67: Tstd_Tuple2_57f12d19;
let mut r_70: u8;
let mut r_73: Tstd_Tuple2_57f12d19;
x_3 = k_std_map_entries_cdcfb600(a0.clone());
t_4 = __nm_bofu((((x_3.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_4, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.parse_role_permissions/loop0", &*{"array: out of bounds"});
} else {
}
x_5 = {x_3}[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
{ let __nm_s = x_5.f_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_25: Arc<Vec<Tstrata_types_Json>>;
let mut t_26: Tstrata_types_Result_6609bc17;
let mut r_60: Tstd_Tuple2_57f12d19;
v_25 = __f0;
t_26 = k_strata_kernel_model_RoleId_new_e9c8ab63(x_5.f_0.clone());
{ let __nm_s = t_26;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_6609bc17::C0(__f0) => {
let mut v_27: Tstrata_types_RoleId;
let mut t_28: Tstrata_types_Result_426dc635;
let mut t_29: Tstrata_types_Result_426dc635;
let mut t_31: u64;
let mut t_32: u64;
let mut r_52: Tstd_Tuple2_57f12d19;
v_27 = __f0;
t_28 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a();
t_29 = t_28;
t_31 = 0u64;
t_32 = (v_25.len() as u64);
'l_L_33: loop {
__nm_tick("strata.substrate.product.parse_role_permissions/loop0");
let mut t_30: Tstrata_types_Json;
let mut r_45: Tstrata_types_Result_426dc635;
if ((((t_31) >= (t_32)) as u8)) != 0 {
break 'l_L_33;
} else {
}
t_30 = v_25[__nm_ix(t_31)].clone();
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_426dc635::C0(__f0) => {
let mut v_34: Arc<Vec<Tstrata_types_Permission>>;
let mut t_35: Tstrata_types_Result_bc233240;
let mut r_43: Tstrata_types_Result_426dc635;
v_34 = __f0;
t_35 = k_strata_substrate_product_permission_from_b7fa73d3(t_30);
{ let __nm_s = t_35;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_bc233240::C0(__f0) => {
let mut v_36: Tstrata_types_Permission;
let mut t_37: Arc<Vec<Tstrata_types_Permission>>;
v_36 = __f0;
t_37 = { let mut __t = v_34; let __v = v_36; __nm_push("strata.substrate.product.parse_role_permissions/loop0", &mut __t, __v); __t };
r_43 = Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C0(t_37)) };
}
__nm_Tstrata_types_Result_bc233240::C1(__f0) => {
let mut v_38: Arc<String>;
let mut t_39: Arc<String>;
let mut t_40: Arc<String>;
let mut t_41: Arc<String>;
let mut t_42: Tstrata_substrate_product_BundleError;
v_38 = __f0;
t_39 = __nm_cat(x_5.f_0.clone(), &*{": "});
t_40 = __nm_cat(t_39, &*{v_38});
t_41 = __nm_cat(__nm_t18b6ebaeee86299a(), &*{t_40});
t_42 = k_strata_substrate_product_BundleError_inv_c219b889(t_41);
r_43 = Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C1(t_42)) };
}
_ => {
__nm_trap();
}
}
}
r_45 = r_43;
}
__nm_Tstrata_types_Result_426dc635::C1(__f0) => {
let mut v_44: Tstrata_substrate_product_BundleError;
v_44 = __f0;
r_45 = Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C1(v_44)) };
}
_ => {
__nm_trap();
}
}
}
t_29 = r_45;
t_31 = (t_31).wrapping_add(1u64);
}
{ let __nm_s = t_29;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_426dc635::C0(__f0) => {
let mut v_46: Arc<Vec<Tstrata_types_Permission>>;
let mut t_47: Tstrata_types_Result_c86416eb;
let mut t_48: Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>;
let mut t_49: Tstd_Map_31574068;
v_46 = __f0;
t_47 = k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae();
t_48 = { (Arc::new(move |_a0: Tstrata_types_RoleId| -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering> { k_strata_types_RoleId_cmp_55fdfc22(_a0) }) as Arc<dyn Fn(Tstrata_types_RoleId) -> Arc<dyn Fn(Tstrata_types_RoleId) -> Tstd_Ordering>>) };
t_49 = k_std_map_insert_3e5051a7_u(t_48, a2.f_1, v_27, v_46);
r_52 = Tstd_Tuple2_57f12d19 { f_0: t_47, f_1: t_49 };
}
__nm_Tstrata_types_Result_426dc635::C1(__f0) => {
let mut v_50: Tstrata_substrate_product_BundleError;
let mut t_51: Tstrata_types_Result_c86416eb;
v_50 = __f0;
t_51 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(v_50)) };
r_52 = Tstd_Tuple2_57f12d19 { f_0: t_51, f_1: a2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_60 = r_52;
}
__nm_Tstrata_types_Result_6609bc17::C1(__f0) => {
let mut v_53: Tstrata_kernel_model_TypeConstraintViolation;
let mut t_54: Arc<String>;
let mut t_55: Arc<String>;
let mut t_56: Arc<String>;
let mut t_57: Arc<String>;
let mut t_58: Tstrata_substrate_product_BundleError;
let mut t_59: Tstrata_types_Result_c86416eb;
v_53 = __f0;
t_54 = __nm_cat(x_5.f_0, &*{": "});
t_55 = k_strata_kernel_model_TypeConstraintViolat_02f7051a(v_53);
t_56 = __nm_cat(t_54, &*{t_55});
t_57 = __nm_cat(__nm_t18b6ebaeee86299a(), &*{t_56});
t_58 = k_strata_substrate_product_BundleError_inv_c219b889(t_57);
t_59 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_58)) };
r_60 = Tstd_Tuple2_57f12d19 { f_0: t_59, f_1: a2.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_66 = r_60;
}
_ => {
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Tstrata_substrate_product_BundleError;
let mut t_9: Tstrata_types_Result_c86416eb;
t_6 = __nm_cat(x_5.f_0, &*{": must be a list of permissions"});
t_7 = __nm_cat(__nm_t18b6ebaeee86299a(), &*{t_6});
t_8 = k_strata_substrate_product_BundleError_inv_c219b889(t_7);
t_9 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_8)) };
r_66 = Tstd_Tuple2_57f12d19 { f_0: t_9, f_1: a2.f_1 };
}
}
}
x_67 = r_66;
{ let __nm_s = x_67.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_70 = 1u8;
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
r_70 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_70) != 0 {
let mut t_71: Big;
let mut t_72: Big;
let mut tcp_a0: Tstd_Map_3e2222ea;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_57f12d19;
t_71 = Big::S(1i64);
t_72 = __nm_badd(a1, t_71);
tcp_a0 = a0;
tcp_a1 = t_72;
tcp_a2 = x_67;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_73 = x_67;
}
r_74 = r_73;
} else {
r_74 = a2;
}
return r_74;
}
}

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae__nm_init() -> Tstrata_types_Result_c86416eb {
return Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae() -> Tstrata_types_Result_c86416eb { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae, k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae__nm_init)) }

fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a__nm_init() -> Tstrata_types_Result_426dc635 {
let mut t_0: Arc<Vec<Tstrata_types_Permission>>;
t_0 = Arc::new(Vec::<Tstrata_types_Permission>::new());
return Tstrata_types_Result_426dc635 { v: Arc::new(__nm_Tstrata_types_Result_426dc635::C0(t_0)) };
}

pub fn k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a() -> Tstrata_types_Result_426dc635 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a, k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a__nm_init)) }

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
let mut t_8: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName>;
let mut t_11: Tstd_Tuple2_313657a9;
let mut r_70: Tstd_Tuple2_0c066ac6;
t_0 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering> { k_strata_types_CapabilityName_cmp_66e8d360(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<dyn Fn(Tstrata_types_CapabilityName) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_CapabilityName| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityName) -> Arc<String>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_bc05778e { k_strata_kernel_json_de_types_CapabilityDe_368033a8(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_bc05778e>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_4(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_CapabilityDef| -> Tstrata_types_CapabilityName { k_strata_substrate_product_read_declaratio_8a186d91_l_9(_a0) }) as Arc<dyn Fn(Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName>) };
t_11 = k_strata_substrate_product_parse_list_f7a49db3_u(t_0, t_2, t_3, a0, __nm_t0606f5559c571b23(), __nm_tfde4253a55b7c4de(), t_8, t_10);
{ let __nm_s = t_11.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5e593781::C0(__f0) => {
let mut v_12: Tstd_Map_d4f4b733;
let mut t_13: Tstd_Tuple2_f89c4f6b;
let mut r_67: Tstd_Tuple2_0c066ac6;
v_12 = __f0;
t_13 = k_strata_substrate_product_read_settings_09aeb754(t_11.f_1);
{ let __nm_s = t_13.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_1827b603::C0(__f0) => {
let mut v_14: Tstd_Map_ca3cda9c;
let mut t_15: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>;
let mut t_17: Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>;
let mut t_18: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf>;
let mut t_23: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_25: Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit>;
let mut t_26: Tstd_Tuple2_4b8b992a;
let mut r_64: Tstd_Tuple2_0c066ac6;
v_14 = __f0;
t_15 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering> { k_strata_types_LedgerUnit_cmp_4ddc6f6a(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Tstd_Ordering>>) };
t_17 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnit| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_16(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnit) -> Arc<String>>) };
t_18 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_0c3b7cdf { k_strata_kernel_json_de_types_LedgerUnitDe_b762cfa0(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_0c3b7cdf>) };
t_23 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_19(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_25 = { (Arc::new(move |_a0: Tstrata_types_LedgerUnitDecl| -> Tstrata_types_LedgerUnit { k_strata_substrate_product_read_declaratio_8a186d91_l_24(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit>) };
t_26 = k_strata_substrate_product_parse_list_27ef959f_u(t_15, t_17, t_18, t_13.f_1, __nm_tfbaf8c2581e5e449(), __nm_tdf174922d38a9e92(), t_23, t_25);
{ let __nm_s = t_26.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c923305f::C0(__f0) => {
let mut v_27: Tstd_Map_918c0c4a;
let mut t_28: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>;
let mut t_30: Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>;
let mut t_31: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_549cf52b>;
let mut t_36: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_38: Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName>;
let mut t_39: Tstd_Tuple2_08d16738;
let mut r_61: Tstd_Tuple2_0c066ac6;
v_27 = __f0;
t_28 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering> { k_strata_types_LedgerPoolName_cmp_98c5684b(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Tstd_Ordering>>) };
t_30 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolName| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_29(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolName) -> Arc<String>>) };
t_31 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_549cf52b { k_strata_kernel_json_de_types_LedgerPoolDe_66ec7b08(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_549cf52b>) };
t_36 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_32(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_38 = { (Arc::new(move |_a0: Tstrata_types_LedgerPoolDecl| -> Tstrata_types_LedgerPoolName { k_strata_substrate_product_read_declaratio_8a186d91_l_37(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName>) };
t_39 = k_strata_substrate_product_parse_list_4f74e55d_u(t_28, t_30, t_31, t_26.f_1, __nm_t0c7176dfdb9ddc61(), __nm_t214fb570cff5d0e6(), t_36, t_38);
{ let __nm_s = t_39.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_e7d1b428::C0(__f0) => {
let mut v_40: Tstd_Map_19741f96;
let mut t_41: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_43: Arc<dyn Fn(Arc<String>) -> Arc<String>>;
let mut t_44: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae>;
let mut t_49: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_51: Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<String>>;
let mut t_52: Tstd_Tuple2_9942f373;
let mut r_58: Tstd_Tuple2_0c066ac6;
v_40 = __f0;
t_41 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_43 = { (Arc::new(move |_a0: Arc<String>| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_42(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<String>>) };
t_44 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_a53cdeae { k_strata_kernel_json_de_types_LedgerLimit_cc11cdfe(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_a53cdeae>) };
t_49 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_declaratio_8a186d91_l_45(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_51 = { (Arc::new(move |_a0: Tstrata_types_LedgerLimit| -> Arc<String> { k_strata_substrate_product_read_declaratio_8a186d91_l_50(_a0) }) as Arc<dyn Fn(Tstrata_types_LedgerLimit) -> Arc<String>>) };
t_52 = k_strata_substrate_product_parse_list_b3966baf_u(t_41, t_43, t_44, t_39.f_1, __nm_t065b5a90b3b5ea28(), __nm_tdf174922d38a9e92(), t_49, t_51);
{ let __nm_s = t_52.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_f84ddcb6::C0(__f0) => {
let mut v_53: Tstd_Map_25bae264;
let mut t_54: Tstd_Tuple5_1bae76c9;
let mut t_55: Tstrata_types_Result_a5070a23;
v_53 = __f0;
t_54 = Tstd_Tuple5_1bae76c9 { f_0: v_12, f_1: v_14, f_2: v_27, f_3: v_40, f_4: v_53 };
t_55 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C0(t_54)) };
r_58 = Tstd_Tuple2_0c066ac6 { f_0: t_55, f_1: t_52.f_1 };
}
__nm_Tstrata_types_Result_f84ddcb6::C1(__f0) => {
let mut v_56: Tstrata_substrate_product_BundleError;
let mut t_57: Tstrata_types_Result_a5070a23;
v_56 = __f0;
t_57 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_56)) };
r_58 = Tstd_Tuple2_0c066ac6 { f_0: t_57, f_1: t_52.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_61 = r_58;
}
__nm_Tstrata_types_Result_e7d1b428::C1(__f0) => {
let mut v_59: Tstrata_substrate_product_BundleError;
let mut t_60: Tstrata_types_Result_a5070a23;
v_59 = __f0;
t_60 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_59)) };
r_61 = Tstd_Tuple2_0c066ac6 { f_0: t_60, f_1: t_39.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_64 = r_61;
}
__nm_Tstrata_types_Result_c923305f::C1(__f0) => {
let mut v_62: Tstrata_substrate_product_BundleError;
let mut t_63: Tstrata_types_Result_a5070a23;
v_62 = __f0;
t_63 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_62)) };
r_64 = Tstd_Tuple2_0c066ac6 { f_0: t_63, f_1: t_26.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_67 = r_64;
}
__nm_Tstrata_types_Result_1827b603::C1(__f0) => {
let mut v_65: Tstrata_substrate_product_BundleError;
let mut t_66: Tstrata_types_Result_a5070a23;
v_65 = __f0;
t_66 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_65)) };
r_67 = Tstd_Tuple2_0c066ac6 { f_0: t_66, f_1: t_13.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_70 = r_67;
}
__nm_Tstrata_types_Result_5e593781::C1(__f0) => {
let mut v_68: Tstrata_substrate_product_BundleError;
let mut t_69: Tstrata_types_Result_a5070a23;
v_68 = __f0;
t_69 = Tstrata_types_Result_a5070a23 { v: Arc::new(__nm_Tstrata_types_Result_a5070a23::C1(v_68)) };
r_70 = Tstd_Tuple2_0c066ac6 { f_0: t_69, f_1: t_11.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_70;
}

fn k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4, k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4__nm_init)) }

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_1(mut a0: Tstrata_types_CapabilityName) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_16(mut a0: Tstrata_types_LedgerUnit) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_19(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_20(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_20(mut cp_22: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_21: Tstrata_types_Result_6525f067;
t_21 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_21, f_1: cp_22 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_24(mut a0: Tstrata_types_LedgerUnitDecl) -> Tstrata_types_LedgerUnit {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_29(mut a0: Tstrata_types_LedgerPoolName) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_32(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_33(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_33(mut cp_35: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_34: Tstrata_types_Result_6525f067;
t_34 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_34, f_1: cp_35 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_37(mut a0: Tstrata_types_LedgerPoolDecl) -> Tstrata_types_LedgerPoolName {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_4(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_42(mut a0: Arc<String>) -> Arc<String> {
return a0;
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_45(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_declaratio_8a186d91_l_46(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_46(mut cp_48: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_47: Tstrata_types_Result_6525f067;
t_47 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_47, f_1: cp_48 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_5(mut cp_7: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_6: Tstrata_types_Result_6525f067;
t_6 = k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4();
return Tstd_Tuple2_df67bd7f { f_0: t_6, f_1: cp_7 };
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_50(mut a0: Tstrata_types_LedgerLimit) -> Arc<String> {
return k_strata_kernel_products_ledger_limit_id_935b7f60_u(a0.f_0, a0.f_1, a0.f_6);
}

pub fn k_strata_substrate_product_read_declaratio_8a186d91_l_9(mut a0: Tstrata_types_CapabilityDef) -> Tstrata_types_CapabilityName {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_b3fa7ce5 {
let mut t_0: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<String>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_19845a09>;
let mut t_4: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_6: Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId>;
let mut t_7: Tstd_Tuple2_9415a829;
let mut r_37: Tstd_Tuple2_b3fa7ce5;
t_0 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering> { k_strata_types_TriggerId_cmp_3c6b0246(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<dyn Fn(Tstrata_types_TriggerId) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_TriggerId| -> Arc<String> { k_strata_substrate_product_read_definition_2514aace_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerId) -> Arc<String>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_19845a09 { k_strata_kernel_json_de_types_TriggerDef_712ce8f9(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_19845a09>) };
t_4 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__f5ffb31c(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_6 = { (Arc::new(move |_a0: Tstrata_types_TriggerDef| -> Tstrata_types_TriggerId { k_strata_substrate_product_read_definition_2514aace_l_5(_a0) }) as Arc<dyn Fn(Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId>) };
t_7 = k_strata_substrate_product_parse_list_764e8f80_u(t_0, t_2, t_3, a0, __nm_t9a89104ceb460bf6(), __nm_tfde4253a55b7c4de(), t_4, t_6);
{ let __nm_s = t_7.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_5fa1f897::C0(__f0) => {
let mut v_8: Tstd_Map_a25d6b91;
let mut t_9: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>;
let mut t_11: Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>;
let mut t_12: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ce2e1641>;
let mut t_13: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_15: Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId>;
let mut t_16: Tstd_Tuple2_f711689c;
let mut r_34: Tstd_Tuple2_b3fa7ce5;
v_8 = __f0;
t_9 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering> { k_strata_types_WorkflowId_cmp_c259c6a7(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<dyn Fn(Tstrata_types_WorkflowId) -> Tstd_Ordering>>) };
t_11 = { (Arc::new(move |_a0: Tstrata_types_WorkflowId| -> Arc<String> { k_strata_substrate_product_read_definition_2514aace_l_10(_a0) }) as Arc<dyn Fn(Tstrata_types_WorkflowId) -> Arc<String>>) };
t_12 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ce2e1641 { k_strata_kernel_json_de_types_AutomationDe_257d718e(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ce2e1641>) };
t_13 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__9e906497(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_15 = { (Arc::new(move |_a0: Tstrata_types_AutomationDef| -> Tstrata_types_WorkflowId { k_strata_substrate_product_read_definition_2514aace_l_14(_a0) }) as Arc<dyn Fn(Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId>) };
t_16 = k_strata_substrate_product_parse_list_c8ed93c0_u(t_9, t_11, t_12, t_7.f_1, __nm_t944418a083a6034f(), __nm_tfde4253a55b7c4de(), t_13, t_15);
{ let __nm_s = t_16.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_d894e8d5::C0(__f0) => {
let mut v_17: Tstd_Map_2d8a65c3;
let mut t_18: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>;
let mut t_20: Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<String>>;
let mut t_21: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6>;
let mut t_22: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_24: Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId>;
let mut t_25: Tstd_Tuple2_6a359e6d;
let mut r_31: Tstd_Tuple2_b3fa7ce5;
v_17 = __f0;
t_18 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering> { k_strata_types_TenantOperationId_cmp_177f04a6(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Tstd_Ordering>>) };
t_20 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationId| -> Arc<String> { k_strata_substrate_product_read_definition_2514aace_l_19(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationId) -> Arc<String>>) };
t_21 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_ff1d8be6 { k_strata_kernel_json_de_types_TenantOperat_775f5f87(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_ff1d8be6>) };
t_22 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_expressions_of__a46447ed(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_24 = { (Arc::new(move |_a0: Tstrata_types_TenantOperationDef| -> Tstrata_types_TenantOperationId { k_strata_substrate_product_read_definition_2514aace_l_23(_a0) }) as Arc<dyn Fn(Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId>) };
t_25 = k_strata_substrate_product_parse_list_f1f80a7e_u(t_18, t_20, t_21, t_16.f_1, __nm_ta3495f9154a02a09(), __nm_tfde4253a55b7c4de(), t_22, t_24);
{ let __nm_s = t_25.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_381138ac::C0(__f0) => {
let mut v_26: Tstd_Map_4319e4a8;
let mut t_27: Tstd_Tuple3_e1a1c51f;
let mut t_28: Tstrata_types_Result_5ab8bf58;
v_26 = __f0;
t_27 = Tstd_Tuple3_e1a1c51f { f_0: v_8, f_1: v_17, f_2: v_26 };
t_28 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C0(t_27)) };
r_31 = Tstd_Tuple2_b3fa7ce5 { f_0: t_28, f_1: t_25.f_1 };
}
__nm_Tstrata_types_Result_381138ac::C1(__f0) => {
let mut v_29: Tstrata_substrate_product_BundleError;
let mut t_30: Tstrata_types_Result_5ab8bf58;
v_29 = __f0;
t_30 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C1(v_29)) };
r_31 = Tstd_Tuple2_b3fa7ce5 { f_0: t_30, f_1: t_25.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_34 = r_31;
}
__nm_Tstrata_types_Result_d894e8d5::C1(__f0) => {
let mut v_32: Tstrata_substrate_product_BundleError;
let mut t_33: Tstrata_types_Result_5ab8bf58;
v_32 = __f0;
t_33 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C1(v_32)) };
r_34 = Tstd_Tuple2_b3fa7ce5 { f_0: t_33, f_1: t_16.f_1 };
}
_ => {
__nm_trap();
}
}
}
r_37 = r_34;
}
__nm_Tstrata_types_Result_5fa1f897::C1(__f0) => {
let mut v_35: Tstrata_substrate_product_BundleError;
let mut t_36: Tstrata_types_Result_5ab8bf58;
v_35 = __f0;
t_36 = Tstrata_types_Result_5ab8bf58 { v: Arc::new(__nm_Tstrata_types_Result_5ab8bf58::C1(v_35)) };
r_37 = Tstd_Tuple2_b3fa7ce5 { f_0: t_36, f_1: t_7.f_1 };
}
_ => {
__nm_trap();
}
}
}
return r_37;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_1(mut a0: Tstrata_types_TriggerId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_10(mut a0: Tstrata_types_WorkflowId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_14(mut a0: Tstrata_types_AutomationDef) -> Tstrata_types_WorkflowId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_19(mut a0: Tstrata_types_TenantOperationId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_23(mut a0: Tstrata_types_TenantOperationDef) -> Tstrata_types_TenantOperationId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_definition_2514aace_l_5(mut a0: Tstrata_types_TriggerDef) -> Tstrata_types_TriggerId {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u(mut a0: Arc<Vec<Tstrata_types_Json>>, mut a1: Big, mut a2: Tstd_Tuple2_f84ccbfb) -> Tstd_Tuple2_f84ccbfb {
'l_tail: loop {
__nm_tick("strata.substrate.product.read_event_kinds/loop0");
let mut t_0: Big;
let mut t_1: u8;
let mut r_136: Tstd_Tuple2_f84ccbfb;
t_0 = __nm_bofu((((a0.len() as u64)) as u128));
t_1 = __nm_blt(a1.clone(), t_0);
if (t_1) != 0 {
let mut x_2: Arc<Vec<Tstrata_types_Json>>;
let mut t_3: Big;
let mut x_4: Tstrata_types_Json;
let mut r_128: Tstd_Tuple2_f84ccbfb;
let mut x_129: Tstd_Tuple2_f84ccbfb;
let mut r_132: u8;
let mut r_135: Tstd_Tuple2_f84ccbfb;
x_2 = a0.clone();
t_3 = __nm_bofu((((x_2.len() as u64)) as u128));
if (((__nm_blt(a1.clone(), Big::S(0i64))) | (__nm_ble(t_3, a1.clone())))) != 0 {
__nm_fail("strata.substrate.product.read_event_kinds/loop0", &*{"array: out of bounds"});
} else {
}
x_4 = {x_2}[__nm_ix(((__nm_btos(a1.clone())) as u64))].clone();
{ let __nm_s = x_4;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C5(__f0) => {
let mut v_39: Tstd_Map_3e2222ea;
let mut t_40: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_41: Tstd_Option_3ee93bd4;
let mut r_127: Tstd_Tuple2_f84ccbfb;
v_39 = __f0;
t_40 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_41 = k_std_map_get_a108ffd7_u(t_40, v_39.clone(), __nm_t08f0939b59186bba());
{ let __nm_s = t_41;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_42: Arc<String>;
let mut t_43: Arc<String>;
let mut t_44: Arc<String>;
let mut t_45: Arc<String>;
let mut t_46: Tstrata_substrate_product_BundleError;
let mut t_47: Tstrata_types_Result_c86416eb;
t_42 = __nm_bdec(a1.clone());
t_43 = __nm_cat(__nm_t35a775124da7c412(), &*{t_42});
t_44 = __nm_cat(t_43, &*{" has no kind"});
t_45 = __nm_cat(__nm_t171b9d428a69abd2(), &*{t_44});
t_46 = k_strata_substrate_product_BundleError_inv_c219b889(t_45);
t_47 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_46)) };
r_127 = Tstd_Tuple2_f84ccbfb { f_0: t_47, f_1: a2.f_1 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_48: Tstrata_types_Json;
let mut r_126: Tstd_Tuple2_f84ccbfb;
v_48 = __f0;
{ let __nm_s = v_48;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_69: Arc<String>;
let mut t_70: u8;
let mut t_71: u8;
let mut t_72: Big;
let mut t_73: Big;
let mut t_74: u8;
let mut t_75: u8;
let mut r_111: Tstd_Tuple2_f84ccbfb;
v_69 = __f0;
t_70 = k_std_str_starts_with_27c40306_u(v_69.clone(), __nm_t340d8d1f9b483108());
t_71 = ((t_70) ^ (1u8));
t_72 = __nm_bofu(((__nm_sblen(&*{v_69.clone()})) as u128));
t_73 = Big::S(4i64);
t_74 = __nm_beq(t_72, t_73);
t_75 = ((t_71) | (t_74));
if (t_75) != 0 {
let mut t_76: Arc<String>;
let mut t_77: Arc<String>;
let mut t_78: Tstrata_substrate_product_BundleError;
let mut t_79: Tstrata_types_Result_c86416eb;
t_76 = __nm_cat(v_69, &*{" must begin with app. and a name"});
t_77 = __nm_cat(__nm_t171b9d428a69abd2(), &*{t_76});
t_78 = k_strata_substrate_product_BundleError_inv_c219b889(t_77);
t_79 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_78)) };
r_111 = Tstd_Tuple2_f84ccbfb { f_0: t_79, f_1: a2.f_1 };
} else {
let mut t_80: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_81: Tstd_Option_3ee93bd4;
let mut r_89: Big;
let mut x_90: Big;
let mut t_91: Big;
let mut t_92: u8;
let mut r_110: Tstd_Tuple2_f84ccbfb;
t_80 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_81 = k_std_map_get_a108ffd7_u(t_80, v_39, __nm_tfb57c70901b14bad());
{ let __nm_s = t_81;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
r_89 = Big::S(0i64);
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_82: Tstrata_types_Json;
let mut r_88: Big;
v_82 = __f0;
{ let __nm_s = v_82;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_86: Arc<Vec<Tstrata_types_Json>>;
v_86 = __f0;
r_88 = __nm_bofu(((({v_86}.len() as u64)) as u128));
}
_ => {
r_88 = Big::S(0i64);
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
x_90 = r_89;
t_91 = Big::S(16i64);
t_92 = __nm_blt(t_91, x_90.clone());
if (t_92) != 0 {
let mut t_93: Arc<String>;
let mut t_94: Arc<String>;
let mut t_95: Arc<String>;
let mut t_96: Arc<String>;
let mut t_97: Arc<String>;
let mut t_98: Tstrata_substrate_product_BundleError;
let mut t_99: Tstrata_types_Result_c86416eb;
t_93 = __nm_cat(v_69, &*{" has "});
t_94 = __nm_bdec(x_90);
t_95 = __nm_cat(t_93, &*{t_94});
t_96 = __nm_cat(t_95, &*{" fields, at most 16"});
t_97 = __nm_cat(__nm_t171b9d428a69abd2(), &*{t_96});
t_98 = k_strata_substrate_product_BundleError_inv_c219b889(t_97);
t_99 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_98)) };
r_110 = Tstd_Tuple2_f84ccbfb { f_0: t_99, f_1: a2.f_1 };
} else {
let mut t_100: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_101: u8;
let mut r_109: Tstd_Tuple2_f84ccbfb;
t_100 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_101 = k_std_set_has_d3ea80de_u(t_100, a2.f_1.clone(), v_69.clone());
if (t_101) != 0 {
let mut t_102: Arc<String>;
let mut t_103: Arc<String>;
let mut t_104: Tstrata_substrate_product_BundleError;
let mut t_105: Tstrata_types_Result_c86416eb;
t_102 = __nm_cat(v_69, &*{" is declared twice"});
t_103 = __nm_cat(__nm_t171b9d428a69abd2(), &*{t_102});
t_104 = k_strata_substrate_product_BundleError_inv_c219b889(t_103);
t_105 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_104)) };
r_109 = Tstd_Tuple2_f84ccbfb { f_0: t_105, f_1: a2.f_1 };
} else {
let mut t_106: Tstrata_types_Result_c86416eb;
let mut t_107: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_108: Tstd_Set_284063f7;
t_106 = k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061();
t_107 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_108 = k_std_set_insert_9d1a40e7_u(t_107, a2.f_1, v_69);
r_109 = Tstd_Tuple2_f84ccbfb { f_0: t_106, f_1: t_108 };
}
r_110 = r_109;
}
r_111 = r_110;
}
r_126 = r_111;
}
_ => {
let mut t_49: Arc<String>;
let mut t_50: Arc<String>;
let mut t_51: Arc<String>;
let mut t_52: Arc<String>;
let mut t_53: Tstrata_substrate_product_BundleError;
let mut t_54: Tstrata_types_Result_c86416eb;
t_49 = __nm_bdec(a1.clone());
t_50 = __nm_cat(__nm_t35a775124da7c412(), &*{t_49});
t_51 = __nm_cat(t_50, &*{" has no kind"});
t_52 = __nm_cat(__nm_t171b9d428a69abd2(), &*{t_51});
t_53 = k_strata_substrate_product_BundleError_inv_c219b889(t_52);
t_54 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_53)) };
r_126 = Tstd_Tuple2_f84ccbfb { f_0: t_54, f_1: a2.f_1 };
}
}
}
r_127 = r_126;
}
_ => {
__nm_trap();
}
}
}
r_128 = r_127;
}
_ => {
let mut t_5: Arc<String>;
let mut t_6: Arc<String>;
let mut t_7: Arc<String>;
let mut t_8: Arc<String>;
let mut t_9: Tstrata_substrate_product_BundleError;
let mut t_10: Tstrata_types_Result_c86416eb;
t_5 = __nm_bdec(a1.clone());
t_6 = __nm_cat(__nm_t35a775124da7c412(), &*{t_5});
t_7 = __nm_cat(t_6, &*{" has no kind"});
t_8 = __nm_cat(__nm_t171b9d428a69abd2(), &*{t_7});
t_9 = k_strata_substrate_product_BundleError_inv_c219b889(t_8);
t_10 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C1(t_9)) };
r_128 = Tstd_Tuple2_f84ccbfb { f_0: t_10, f_1: a2.f_1 };
}
}
}
x_129 = r_128;
{ let __nm_s = x_129.f_0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_132 = 1u8;
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
r_132 = 0u8;
}
_ => {
__nm_trap();
}
}
}
if (r_132) != 0 {
let mut t_133: Big;
let mut t_134: Big;
let mut tcp_a0: Arc<Vec<Tstrata_types_Json>>;
let mut tcp_a1: Big;
let mut tcp_a2: Tstd_Tuple2_f84ccbfb;
t_133 = Big::S(1i64);
t_134 = __nm_badd(a1, t_133);
tcp_a0 = a0;
tcp_a1 = t_134;
tcp_a2 = x_129;
a0 = tcp_a0;
a1 = tcp_a1;
a2 = tcp_a2;
continue 'l_tail;
} else {
r_135 = x_129;
}
r_136 = r_135;
} else {
r_136 = a2;
}
return r_136;
}
}

fn k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061__nm_init() -> Tstrata_types_Result_c86416eb {
return Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
}

pub fn k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061() -> Tstrata_types_Result_c86416eb { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061, k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061__nm_init)) }

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_89598b3a {
let mut t_0: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_1: Tstd_Option_3ee93bd4;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut x_3: Tstd_Map_3e2222ea;
let mut r_31: Tstd_Tuple2_89598b3a;
t_0 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_1 = k_std_map_get_a108ffd7_u(t_0, a0.clone(), __nm_t14dac6a405901262());
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
x_3 = k_std_map_remove_4051ab66_u(t_2, a0, __nm_t14dac6a405901262());
{ let __nm_s = x_1;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstd_Option_3ee93bd4::C0 => {
let mut t_4: Tstrata_types_Result_d57cd77e;
t_4 = k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e();
r_31 = Tstd_Tuple2_89598b3a { f_0: t_4, f_1: x_3 };
}
__nm_Tstd_Option_3ee93bd4::C1(__f0) => {
let mut v_5: Tstrata_types_Json;
let mut r_30: Tstd_Tuple2_89598b3a;
v_5 = __f0;
{ let __nm_s = v_5;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
let mut t_6: Tstrata_types_Result_d57cd77e;
t_6 = k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e();
r_30 = Tstd_Tuple2_89598b3a { f_0: t_6, f_1: x_3 };
}
__nm_Tstrata_types_Json::C4(__f0) => {
let mut v_19: Arc<Vec<Tstrata_types_Json>>;
let mut t_20: Big;
let mut t_21: Tstd_Tuple2_f84ccbfb;
let mut t_22: Tstd_Tuple2_f84ccbfb;
let mut r_25: Tstrata_types_Result_d57cd77e;
v_19 = __f0;
t_20 = Big::S(0i64);
t_21 = k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e();
t_22 = k_strata_substrate_product_read_event_kind_34bcc654_u(v_19, t_20, t_21);
{ let __nm_s = t_22.f_0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Result_c86416eb::C0(__f0) => {
r_25 = Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C0(t_22.f_1)) };
}
__nm_Tstrata_types_Result_c86416eb::C1(__f0) => {
let mut v_24: Tstrata_substrate_product_BundleError;
v_24 = __f0;
r_25 = Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C1(v_24)) };
}
_ => {
__nm_trap();
}
}
}
r_30 = Tstd_Tuple2_89598b3a { f_0: r_25, f_1: x_3 };
}
_ => {
let mut t_8: Arc<String>;
let mut t_9: Tstrata_substrate_product_BundleError;
let mut t_10: Tstrata_types_Result_d57cd77e;
t_8 = k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c();
t_9 = k_strata_substrate_product_BundleError_inv_c219b889(t_8);
t_10 = Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C1(t_9)) };
r_30 = Tstd_Tuple2_89598b3a { f_0: t_10, f_1: x_3 };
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

fn k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e__nm_init() -> Tstrata_types_Result_d57cd77e {
let mut t_0: Tstd_Set_284063f7;
t_0 = k_std_set_empty_f00da84b();
return Tstrata_types_Result_d57cd77e { v: Arc::new(__nm_Tstrata_types_Result_d57cd77e::C0(t_0)) };
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e() -> Tstrata_types_Result_d57cd77e { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e, k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e__nm_init)) }

fn k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c__nm_init() -> Arc<String> {
return __nm_cat(__nm_t171b9d428a69abd2(), &*{"must be a list of event kind declarations"});
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c, k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c__nm_init)) }

fn k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e__nm_init() -> Tstd_Tuple2_f84ccbfb {
let mut t_0: Tstrata_types_Result_c86416eb;
let mut t_1: Tstd_Set_284063f7;
t_0 = Tstrata_types_Result_c86416eb { v: Arc::new(__nm_Tstrata_types_Result_c86416eb::C0(0u8)) };
t_1 = k_std_set_empty_f00da84b();
return Tstd_Tuple2_f84ccbfb { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e() -> Tstd_Tuple2_f84ccbfb { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e, k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e__nm_init)) }

pub fn k_strata_substrate_product_read_settings_09aeb754(mut a0: Tstd_Map_3e2222ea) -> Tstd_Tuple2_f89c4f6b {
let mut t_0: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>;
let mut t_2: Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<String>>;
let mut t_3: Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_53ab3231>;
let mut t_8: Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>;
let mut t_10: Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingId>;
t_0 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering> { k_strata_types_SettingId_cmp_3ef80148(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<dyn Fn(Tstrata_types_SettingId) -> Tstd_Ordering>>) };
t_2 = { (Arc::new(move |_a0: Tstrata_types_SettingId| -> Arc<String> { k_strata_substrate_product_read_settings_09aeb754_l_1(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingId) -> Arc<String>>) };
t_3 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Tstrata_types_Result_53ab3231 { k_strata_kernel_json_de_types_SettingDef_01548733(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Tstrata_types_Result_53ab3231>) };
t_8 = { (Arc::new(move |_a0: Tstrata_types_Json| -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> { k_strata_substrate_product_read_settings_09aeb754_l_4(_a0) }) as Arc<dyn Fn(Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>>) };
t_10 = { (Arc::new(move |_a0: Tstrata_types_SettingDef| -> Tstrata_types_SettingId { k_strata_substrate_product_read_settings_09aeb754_l_9(_a0) }) as Arc<dyn Fn(Tstrata_types_SettingDef) -> Tstrata_types_SettingId>) };
return k_strata_substrate_product_parse_list_1bbbc158_u(t_0, t_2, t_3, a0, __nm_t46c782e85833834c(), __nm_tfde4253a55b7c4de(), t_8, t_10);
}

fn k_strata_substrate_product_read_settings_09aeb754_kd0113136__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_read_settings_09aeb754_kd0113136() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_read_settings_09aeb754_kd0113136, k_strata_substrate_product_read_settings_09aeb754_kd0113136__nm_init)) }

pub fn k_strata_substrate_product_read_settings_09aeb754_l_1(mut a0: Tstrata_types_SettingId) -> Arc<String> {
return a0.f_0;
}

pub fn k_strata_substrate_product_read_settings_09aeb754_l_4(mut a0: Tstrata_types_Json) -> Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Tuple2_df67bd7f { k_strata_substrate_product_read_settings_09aeb754_l_5(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Tuple2_df67bd7f>) };
}

pub fn k_strata_substrate_product_read_settings_09aeb754_l_5(mut cp_7: Tstrata_types_Json, mut a0: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut t_6: Tstrata_types_Result_6525f067;
t_6 = k_strata_substrate_product_read_settings_09aeb754_kd0113136();
return Tstd_Tuple2_df67bd7f { f_0: t_6, f_1: cp_7 };
}

pub fn k_strata_substrate_product_read_settings_09aeb754_l_9(mut a0: Tstrata_types_SettingDef) -> Tstrata_types_SettingId {
return a0.f_0;
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5(mut a0: Tstrata_types_Json) -> Tstrata_types_Json {
let mut r_49: Tstrata_types_Json;
{ let __nm_s = a0;
match Arc::unwrap_or_clone(__nm_s.v) {
__nm_Tstrata_types_Json::C0 => {
r_49 = __nm_c7d9f479e4b67435e();
}
__nm_Tstrata_types_Json::C1(__f0) => {
let mut v_0: u8;
v_0 = __f0;
r_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C1(v_0)) };
}
__nm_Tstrata_types_Json::C2(__f0) => {
let mut v_1: Arc<String>;
v_1 = __f0;
r_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C2(v_1)) };
}
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_2: Arc<String>;
v_2 = __f0;
r_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(v_2)) };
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
r_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C4(t_6)) };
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
let mut r_48: Tstrata_types_Json;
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
let mut t_36: u8;
let mut r_47: Tstrata_types_Json;
v_35 = __f0.clone();
t_36 = __nm_seq(&*{t_14.f_0}, &*{"body"});
if (t_36) != 0 {
let mut t_37: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_38: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_41: Arc<dyn Fn(Tstd_Tuple2_10f8778a) -> Tstd_Tuple2_10f8778a>;
let mut t_42: Arc<Vec<Tstd_Tuple2_10f8778a>>;
let mut t_43: u64;
let mut t_44: u64;
let mut t_46: Tstd_Map_3e2222ea;
t_37 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_38 = k_std_map_entries_cdcfb600(v_35);
t_41 = { (Arc::new(move |_a0: Tstd_Tuple2_10f8778a| -> Tstd_Tuple2_10f8778a { k_strata_substrate_product_snake_keys_3a8f97f5_l_39(_a0) }) as Arc<dyn Fn(Tstd_Tuple2_10f8778a) -> Tstd_Tuple2_10f8778a>) };
t_42 = Arc::new(Vec::<Tstd_Tuple2_10f8778a>::new());
t_43 = 0u64;
t_44 = (t_38.len() as u64);
'l_L_45: loop {
__nm_tick("strata.substrate.product.snake_keys");
if ((((t_43) >= (t_44)) as u8)) != 0 {
break 'l_L_45;
} else {
}
{ let __v = (&*(t_41.clone()))(t_38[__nm_ix(t_43)].clone()); __nm_push("strata.substrate.product.snake_keys", &mut t_42, __v); }
t_43 = (t_43).wrapping_add(1u64);
}
t_46 = k_std_map_of_entries_4c8f995d_u(t_37, t_42);
r_47 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_46)) };
} else {
r_47 = k_strata_substrate_product_snake_keys_3a8f97f5(t_14.f_1);
}
r_48 = r_47;
}
_ => {
r_48 = k_strata_substrate_product_snake_keys_3a8f97f5(t_14.f_1);
}
}
}
t_13 = k_std_map_insert_a965dc39_u(t_18, t_13, t_30, r_48);
t_15 = (t_15).wrapping_add(1u64);
}
r_49 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_13)) };
}
_ => {
__nm_trap();
}
}
}
return r_49;
}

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

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_l_39(mut a0: Tstd_Tuple2_10f8778a) -> Tstd_Tuple2_10f8778a {
let mut t_40: Tstrata_types_Json;
t_40 = k_strata_substrate_product_snake_keys_3a8f97f5(a0.f_1);
return Tstd_Tuple2_10f8778a { f_0: a0.f_0, f_1: t_40 };
}

pub fn k_strata_substrate_product_snake_keys_3a8f97f5_l_4(mut a0: Tstrata_types_Json) -> Tstrata_types_Json {
return k_strata_substrate_product_snake_keys_3a8f97f5(a0);
}

pub fn k_strata_substrate_product_text_to_ast_6607c626_u(mut a0: Tstrata_types_Json, mut a1: Arc<String>) -> Tstd_Tuple2_df67bd7f {
let mut r_19: Tstd_Tuple2_df67bd7f;
{ let __nm_s = a0.clone();
match &*__nm_s.v {
__nm_Tstrata_types_Json::C3(__f0) => {
let mut v_5: Arc<String>;
let mut t_6: Tstrata_types_Result_51e0da99;
let mut r_14: Tstd_Tuple2_df67bd7f;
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
r_14 = Tstd_Tuple2_df67bd7f { f_0: t_8, f_1: t_9 };
}
__nm_Tstrata_types_Result_51e0da99::C1(__f0) => {
let mut v_10: Arc<String>;
let mut t_11: Arc<String>;
let mut t_12: Arc<String>;
let mut t_13: Tstrata_types_Result_6525f067;
v_10 = __f0;
t_11 = __nm_cat(a1, &*{": "});
t_12 = __nm_cat(t_11, &*{v_10});
t_13 = Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C1(t_12)) };
r_14 = Tstd_Tuple2_df67bd7f { f_0: t_13, f_1: a0 };
}
_ => {
__nm_trap();
}
}
}
r_19 = r_14;
}
_ => {
let mut t_0: Tstrata_types_Result_6525f067;
t_0 = k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395();
r_19 = Tstd_Tuple2_df67bd7f { f_0: t_0, f_1: a0 };
}
}
}
return r_19;
}

fn k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395__nm_init() -> Tstrata_types_Result_6525f067 {
return Tstrata_types_Result_6525f067 { v: Arc::new(__nm_Tstrata_types_Result_6525f067::C0(0u8)) };
}

pub fn k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395() -> Tstrata_types_Result_6525f067 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395, k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395__nm_init)) }

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0(mut a0: Tstrata_substrate_ui_Manifest) -> Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3> {
return { let __c0 = a0; (Arc::new(move |_a0: Arc<String>| -> Tstd_Option_db508fe3 { k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Arc<String>) -> Tstd_Option_db508fe3>) };
}

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_l_0(mut cp_1: Tstrata_substrate_ui_Manifest, mut a0: Arc<String>) -> Tstd_Option_db508fe3 {
let mut t_2: Tstd_Option_db508fe3;
let mut t_3: Tstd_Option_db508fe3;
let mut t_5: u64;
let mut t_6: u64;
t_2 = __nm_c483666fb1a47e597();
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
r_13 = __nm_c483666fb1a47e597();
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

pub fn k_strata_substrate_ui_Manifest_screen_of_v_8b05cbf0_u(mut a0: Tstrata_substrate_ui_Manifest, mut a1: Arc<String>) -> Tstd_Option_db508fe3 {
let mut t_0: Tstd_Option_db508fe3;
let mut t_1: Tstd_Option_db508fe3;
let mut t_3: u64;
let mut t_4: u64;
t_0 = __nm_c483666fb1a47e597();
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
r_11 = __nm_c483666fb1a47e597();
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

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u(mut a0: Tstrata_substrate_ui_Narrow, mut a1: Tstrata_types_UiOutcome) -> Tstrata_types_UiOutcome {
let mut r_5: Tstd_Option_ac72a09a;
{ let __nm_s = a1.f_1.clone();
match &*__nm_s.v {
__nm_Tstd_Option_ac72a09a::C0 => {
r_5 = __nm_ce976b50b3a22bcf2();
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
r_4 = __nm_ce976b50b3a22bcf2();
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

pub fn k_strata_substrate_ui_Narrow_outcome_497c8a17_u_l_1(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2;
}

pub fn k_strata_substrate_ui_SCREEN_PART_c8bc6f79(mut a0: u8) -> Arc<String> {
return __nm_t1f80f27a94a67389();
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

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f(mut a0: Tstrata_substrate_ui_Viewer) -> Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_types_ObjectTypeId| -> u8 { k_strata_substrate_ui_Viewer_may_read_681e0b6f_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_types_ObjectTypeId) -> u8>) };
}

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
t_4 = __nm_cd8553772cad69445();
t_6 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_5)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_3, a0, t_4, t_6);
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

pub fn k_strata_substrate_ui_Viewer_may_read_681e0b6f_u_l_0(mut cp_1: Tstrata_types_TenantState, mut cp_3: Tstrata_types_ObjectTypeId, mut a0: Tstrata_types_Principal) -> u8 {
let mut t_2: Tstrata_types_Action;
let mut t_4: Tstrata_types_Resource;
t_2 = __nm_cd8553772cad69445();
t_4 = Tstrata_types_Resource { v: Arc::new(__nm_Tstrata_types_Resource::C0(cp_3)) };
return k_strata_kernel_rules_may_attempt_b0c6b353_u(cp_1, a0, t_2, t_4);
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
r_19 = __nm_cffb5dd7679e12e82();
}
r_23 = r_19;
}
_ => {
r_23 = __nm_cffb5dd7679e12e82();
}
}
}
return r_23;
}

pub fn k_strata_substrate_ui_action_of_ec483613_l_7(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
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

fn k_strata_substrate_ui_build_35c397a2_u_k93f5dec3__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t1f80f27a94a67389())) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_k93f5dec3() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_build_35c397a2_u_k93f5dec3, k_strata_substrate_ui_build_35c397a2_u_k93f5dec3__nm_init)) }

fn k_strata_substrate_ui_build_35c397a2_u_kc56f3f08__nm_init() -> Tstd_Tuple2_2187883f {
let mut t_0: Arc<Vec<Tstrata_substrate_ui_ManifestEntry>>;
let mut t_1: Tstd_Map_3e2222ea;
t_0 = Arc::new(Vec::<Tstrata_substrate_ui_ManifestEntry>::new());
t_1 = k_std_map_empty_0cbb3f3c();
return Tstd_Tuple2_2187883f { f_0: t_0, f_1: t_1 };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kc56f3f08() -> Tstd_Tuple2_2187883f { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_build_35c397a2_u_kc56f3f08, k_strata_substrate_ui_build_35c397a2_u_kc56f3f08__nm_init)) }

fn k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init() -> Tstrata_types_Json {
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(__nm_t9515948451f1ed54())) };
}

pub fn k_strata_substrate_ui_build_35c397a2_u_kd657187e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_build_35c397a2_u_kd657187e, k_strata_substrate_ui_build_35c397a2_u_kd657187e__nm_init)) }

pub fn k_strata_substrate_ui_build_35c397a2_u_l_28(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_2;
}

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

pub fn k_strata_substrate_ui_fingerprinted_53114fbd(mut a0: Tstd_Map_3e2222ea) -> Tstrata_types_Json {
let mut t_0: Tstrata_types_Json;
let mut x_1: Arc<String>;
let mut t_2: Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>;
let mut t_3: Tstrata_types_Json;
let mut t_4: Tstd_Map_3e2222ea;
t_0 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(a0.clone())) };
x_1 = k_strata_kernel_canon_hash_of_d98d0076(t_0);
t_2 = { (Arc::new(move |_a0: Arc<String>| -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering> { k_std_cmp_str_ffdd67d4(_a0) }) as Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Arc<String>) -> Tstd_Ordering>>) };
t_3 = Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C3(x_1)) };
t_4 = k_std_map_insert_a965dc39_u(t_2, a0, __nm_t9f5c4f0e0559dba2(), t_3);
return Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C5(t_4)) };
}

pub fn k_strata_substrate_ui_form_of_5b4182b5(mut a0: Tstrata_types_TenantSchema) -> Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>> {
return { let __c0 = a0; (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_form_of_5b4182b5_l_0(__c0.clone(), _a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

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
r_18 = __nm_cffb5dd7679e12e82();
}
r_23 = r_18;
}
_ => {
r_23 = __nm_cffb5dd7679e12e82();
}
}
}
return r_23;
}

pub fn k_strata_substrate_ui_form_of_5b4182b5_l_6(mut a0: Tstrata_substrate_ui_Kept) -> Tstd_Set_284063f7 {
return a0.f_0;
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
t_5 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
t_6 = __nm_bsub(t_5, x_0);
t_7 = Big::S(1i64);
t_8 = __nm_bsub(t_6, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a0.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{"str.slice: range out of bounds"});
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{a0.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.clone()}, t_10)) == (0u8)) as u8)))) != 0 {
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
t_16 = __nm_bofu(((__nm_sblen(&*{x_11.clone()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(x_12.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_15.clone()), x_12.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.kind_object", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(x_12.clone())) as u64));
if ((((((__nm_sbound(&*{x_11.clone()}, ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{x_11.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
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
return { (Arc::new(move |_a0: Tstrata_substrate_ui_Narrow| -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>> { k_strata_substrate_ui_live_of_50d8820a_l_0(_a0) }) as Arc<dyn Fn(Tstrata_substrate_ui_Narrow) -> Arc<dyn Fn(Arc<String>) -> Arc<dyn Fn(Tstrata_types_UiElement) -> Tstd_Option_48120f70>>>) };
}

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
r_11 = __nm_cffb5dd7679e12e82();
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

fn k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42__nm_init() -> Arc<Vec<Tstd_Tuple2_12d38a66>> {
return Arc::new(Vec::<Tstd_Tuple2_12d38a66>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42() -> Arc<Vec<Tstd_Tuple2_12d38a66>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42, k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42__nm_init)) }

fn k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b__nm_init() -> Tstd_Option_e3f30334 {
let mut t_0: Tstd_Option_c8e7db2b;
t_0 = __nm_c6c29b5aae6de8959();
return Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C1(t_0)) };
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b() -> Tstd_Option_e3f30334 { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b, k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b__nm_init)) }

fn k_strata_substrate_ui_screen_view_access_087086f8_kdbead212__nm_init() -> Arc<Vec<Arc<String>>> {
return Arc::new(Vec::<Arc<String>>::new());
}

pub fn k_strata_substrate_ui_screen_view_access_087086f8_kdbead212() -> Arc<Vec<Arc<String>>> { __NM_KS.with(|k| __nm_kget(&k.k_strata_substrate_ui_screen_view_access_087086f8_kdbead212, k_strata_substrate_ui_screen_view_access_087086f8_kdbead212__nm_init)) }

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
r_51 = __nm_cfb7bb8431c2b1e61();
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
let mut t_2: Tstd_Tuple2_c93ae201;
t_2 = Tstd_Tuple2_c93ae201 { f_0: __nm_t3776096e9733584b(), f_1: cp_1 };
return k_strata_substrate_ui_title_text_loop0_1105fe05_u(a0, t_2);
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
t_5 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
t_6 = Big::S(2i64);
t_7 = __nm_badd(x_0.clone(), t_6);
t_8 = __nm_bsub(t_5, t_7);
t_9 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_4.clone(), Big::S(0i64))) | (((__nm_blt(t_8.clone(), Big::S(0i64))) | (((__nm_blt(t_9.clone(), t_4.clone())) | (__nm_blt(__nm_bsub(t_9.clone(), t_4.clone()), t_8.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_10 = (((__nm_btos(t_4.clone())) as u64)).wrapping_add(((__nm_btos(t_8.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_4.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_10)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_11 = __nm_sslice(&*{a1.f_1.clone()}, ((__nm_btos(t_4)) as u64), ((__nm_btos(t_8)) as u64));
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
t_16 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_15.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_16.clone(), t_15.clone())) | (__nm_blt(__nm_bsub(t_16.clone(), t_15.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_17 = (((__nm_btos(t_15.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_15.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_17)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
t_18 = __nm_sslice(&*{a1.f_1.clone()}, ((__nm_btos(t_15)) as u64), ((__nm_btos(x_0.clone())) as u64));
x_19 = __nm_cat(a1.f_0, &*{t_18});
t_20 = Big::S(2i64);
t_21 = __nm_badd(x_0.clone(), t_20);
t_22 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_21.clone(), Big::S(0i64))) | (((__nm_blt(x_12.clone(), Big::S(0i64))) | (((__nm_blt(t_22.clone(), t_21.clone())) | (__nm_blt(__nm_bsub(t_22.clone(), t_21.clone()), x_12.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_23 = (((__nm_btos(t_21.clone())) as u64)).wrapping_add(((__nm_btos(x_12.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_21.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_23)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
x_24 = __nm_sslice(&*{a1.f_1.clone()}, ((__nm_btos(t_21)) as u64), ((__nm_btos(x_12.clone())) as u64));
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
t_37 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
t_38 = Big::S(3i64);
t_39 = __nm_badd(x_0, t_38);
t_40 = __nm_badd(t_39, x_12);
t_41 = __nm_bsub(t_37, t_40);
t_42 = __nm_bofu(((__nm_sblen(&*{a1.f_1.clone()})) as u128));
if (((__nm_blt(t_36.clone(), Big::S(0i64))) | (((__nm_blt(t_41.clone(), Big::S(0i64))) | (((__nm_blt(t_42.clone(), t_36.clone())) | (__nm_blt(__nm_bsub(t_42.clone(), t_36.clone()), t_41.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_43 = (((__nm_btos(t_36.clone())) as u64)).wrapping_add(((__nm_btos(t_41.clone())) as u64));
if ((((((__nm_sbound(&*{a1.f_1.clone()}, ((__nm_btos(t_36.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a1.f_1.clone()}, t_43)) == (0u8)) as u8)))) != 0 {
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
t_20 = __nm_bofu(((__nm_sblen(&*{a0.f_1.clone()})) as u128));
if (((__nm_blt(t_19.clone(), Big::S(0i64))) | (((__nm_blt(x_0.clone(), Big::S(0i64))) | (((__nm_blt(t_20.clone(), t_19.clone())) | (__nm_blt(__nm_bsub(t_20.clone(), t_19.clone()), x_0.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_21 = (((__nm_btos(t_19.clone())) as u64)).wrapping_add(((__nm_btos(x_0.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_1.clone()}, ((__nm_btos(t_19.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_1.clone()}, t_21)) == (0u8)) as u8)))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: not on character boundaries"});
} else {
}
t_22 = __nm_sslice(&*{a0.f_1.clone()}, ((__nm_btos(t_19)) as u64), ((__nm_btos(x_0.clone())) as u64));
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
t_29 = __nm_bofu(((__nm_sblen(&*{a0.f_1.clone()})) as u128));
t_30 = Big::S(1i64);
t_31 = __nm_badd(x_0, t_30);
t_32 = __nm_bsub(t_29, t_31);
t_33 = __nm_bofu(((__nm_sblen(&*{a0.f_1.clone()})) as u128));
if (((__nm_blt(t_28.clone(), Big::S(0i64))) | (((__nm_blt(t_32.clone(), Big::S(0i64))) | (((__nm_blt(t_33.clone(), t_28.clone())) | (__nm_blt(__nm_bsub(t_33.clone(), t_28.clone()), t_32.clone())))))))) != 0 {
__nm_fail("strata.substrate.ui.title_text/loop0/loop0", &*{"str.slice: range out of bounds"});
} else {
}
t_34 = (((__nm_btos(t_28.clone())) as u64)).wrapping_add(((__nm_btos(t_32.clone())) as u64));
if ((((((__nm_sbound(&*{a0.f_1.clone()}, ((__nm_btos(t_28.clone())) as u64))) == (0u8)) as u8)) | ((((__nm_sbound(&*{a0.f_1.clone()}, t_34)) == (0u8)) as u8)))) != 0 {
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
__nm_c0e5e25a44e392996: std::cell::RefCell<Option<Tstd_Option_85a400cc>>,
__nm_c144fb41293019ffb: std::cell::RefCell<Option<Tstd_Option_28373926>>,
__nm_c148df0f59dc6190c: std::cell::RefCell<Option<Tstd_Option_f2e77094>>,
__nm_c1b586e014aedd430: std::cell::RefCell<Option<Tstd_Option_eecd993a>>,
__nm_c1b7b0a112be7b460: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c250640f99e7ba8ed: std::cell::RefCell<Option<Tstd_Option_6afa7963>>,
__nm_c2664c713c57c4b46: std::cell::RefCell<Option<Tstd_Option_6287af5a>>,
__nm_c2ad431bdd3230290: std::cell::RefCell<Option<Tstd_Option_f8e46209>>,
__nm_c2e9adcd428e6089b: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c340b0e3c0ca04a22: std::cell::RefCell<Option<Tstd_Option_e7b653d4>>,
__nm_c34ead392977cd968: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c397f335f1a7a551e: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c46d2489927bca85c: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c483666fb1a47e597: std::cell::RefCell<Option<Tstd_Option_db508fe3>>,
__nm_c53916020d075f7ef: std::cell::RefCell<Option<Tstd_Option_6aa346c5>>,
__nm_c59bf7628cedb6ed0: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c60da956a0efc82e4: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c65ad18ab9f336134: std::cell::RefCell<Option<Tstd_Option_583c48b4>>,
__nm_c6a9e8e51cbb18f01: std::cell::RefCell<Option<Tstd_Option_e247e6e2>>,
__nm_c6c29b5aae6de8959: std::cell::RefCell<Option<Tstd_Option_c8e7db2b>>,
__nm_c7044886b9af99aef: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c748d5846b8237367: std::cell::RefCell<Option<Tstd_Option_af2ab5ca>>,
__nm_c7d08040f59e2978b: std::cell::RefCell<Option<Tstd_Option_e67dac91>>,
__nm_c7d9f479e4b67435e: std::cell::RefCell<Option<Tstrata_types_Json>>,
__nm_c7dc352d990dca6fd: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c80391f55008301ea: std::cell::RefCell<Option<Tstd_Option_dc91a3d8>>,
__nm_c887a2637f52247d8: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c99d0c1fe876cd729: std::cell::RefCell<Option<Tstd_Option_fc93d43d>>,
__nm_c9ab3405b037f5aee: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_c9d6c4659507f6044: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_ca54f9460455cb027: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_ca703a342d7d11f44: std::cell::RefCell<Option<Tstd_Option_91649729>>,
__nm_caaeb858ea7b6a696: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cbff9f4644b5a3a1b: std::cell::RefCell<Option<Tstrata_substrate_product_BundleErrorKind>>,
__nm_cc43cd3152c0146d5: std::cell::RefCell<Option<Tstd_Option_9106fc70>>,
__nm_cca4a86d84e9265b4: std::cell::RefCell<Option<Tstd_Option_502d9016>>,
__nm_ccd866dc036cb2e1d: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cd3cb96dd71011a2a: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cd44806a75e8356a1: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cd8553772cad69445: std::cell::RefCell<Option<Tstrata_types_Action>>,
__nm_cdfb4a3cb4c6e7ac1: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_ce976b50b3a22bcf2: std::cell::RefCell<Option<Tstd_Option_ac72a09a>>,
__nm_cec7ff1a8d9ae5790: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cee5d46d7317ce86b: std::cell::RefCell<Option<Tstd_Option_dd6e64c0>>,
__nm_cfb7bb8431c2b1e61: std::cell::RefCell<Option<Tstd_Option_e3f30334>>,
__nm_cfc67136ca0b3421b: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cfda856dc71d0f431: std::cell::RefCell<Option<Tstrata_types_EntityKind>>,
__nm_cffb5dd7679e12e82: std::cell::RefCell<Option<Tstd_Option_48120f70>>,
__nm_cffe6c06d97d8f81a: std::cell::RefCell<Option<Tstd_Option_5fb31810>>,
__nm_t001af81b3a657f43: std::cell::RefCell<Option<Arc<String>>>,
__nm_t03fc49745f60d1d2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0606f5559c571b23: std::cell::RefCell<Option<Arc<String>>>,
__nm_t065b5a90b3b5ea28: std::cell::RefCell<Option<Arc<String>>>,
__nm_t06cf00bf266a3062: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0767624864fd268a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t082c2750ac56fed7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08ec6cc90f8a25a5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t08f0939b59186bba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0c7176dfdb9ddc61: std::cell::RefCell<Option<Arc<String>>>,
__nm_t0febacfb63d3d42c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1040e350f8141b2e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13a33da385fae705: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13bd0a601f49e7f4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t13f978d51ead2246: std::cell::RefCell<Option<Arc<String>>>,
__nm_t14dac6a405901262: std::cell::RefCell<Option<Arc<String>>>,
__nm_t171b9d428a69abd2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t17d085916a0e1980: std::cell::RefCell<Option<Arc<String>>>,
__nm_t17f257ef7a888b42: std::cell::RefCell<Option<Arc<String>>>,
__nm_t18b6ebaeee86299a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t18cd4d7f0a27030e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1ac4171565cc4e30: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1cbe2c3134e0ac8e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t1f80f27a94a67389: std::cell::RefCell<Option<Arc<String>>>,
__nm_t203d5e90d9698135: std::cell::RefCell<Option<Arc<String>>>,
__nm_t214fb570cff5d0e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t21a2543b386fef6a: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2251846ea946e2a7: std::cell::RefCell<Option<Arc<String>>>,
__nm_t24f44a60b4bdddb5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t24f52ad7c7006428: std::cell::RefCell<Option<Arc<String>>>,
__nm_t25af556c88c046c3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t26b4f4068c15591b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2a76eab95a78aef3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2b56ebfb59891868: std::cell::RefCell<Option<Arc<String>>>,
__nm_t2e74f616d93a1ef3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t32680c0c293add69: std::cell::RefCell<Option<Arc<String>>>,
__nm_t340d8d1f9b483108: std::cell::RefCell<Option<Arc<String>>>,
__nm_t34cf85d360ae5d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t35a775124da7c412: std::cell::RefCell<Option<Arc<String>>>,
__nm_t369a0093dee4bc76: std::cell::RefCell<Option<Arc<String>>>,
__nm_t370f94ec1a1f27dc: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3776096e9733584b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t37c21d16e3619723: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3a586aaa070548f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3cac52fb2fecd92e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3de53c0c9ec093fd: std::cell::RefCell<Option<Arc<String>>>,
__nm_t3eb2cd34362f29f5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t420eae9aaa1705f3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t43cdb33d3c416173: std::cell::RefCell<Option<Arc<String>>>,
__nm_t46c782e85833834c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t47786195a864e097: std::cell::RefCell<Option<Arc<String>>>,
__nm_t48d9220caae0810f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t49fb22fc436165b3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4c39fa0a258d0ae0: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4d54f4973a3bbac5: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4de8e3d13e892d95: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4e3e7c215d40a943: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4eb20921f33ca459: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4f96131b72f4ed6b: std::cell::RefCell<Option<Arc<String>>>,
__nm_t4fedd35a5b9918c4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t51426dc2863367d8: std::cell::RefCell<Option<Arc<String>>>,
__nm_t516a6579558651cb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5183519a1d341112: std::cell::RefCell<Option<Arc<String>>>,
__nm_t550e117041cdb5e3: std::cell::RefCell<Option<Arc<String>>>,
__nm_t571dc4b7f47c2daa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5a7fabf7feff0fcb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t5b6c0817a60a0810: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6632155433afdc90: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6637f98eefd5393d: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6873a545fdc434c6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t68dc801a7b886e33: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6a587334aaa6e9f6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6cbb580ddc7e08af: std::cell::RefCell<Option<Arc<String>>>,
__nm_t6efef83df1a96d20: std::cell::RefCell<Option<Arc<String>>>,
__nm_t72e17821cf34695f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7377f77db2032719: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7387539cbbc4e4bb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75419ae57e4af79c: std::cell::RefCell<Option<Arc<String>>>,
__nm_t759c8cc1ed64c3c2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t75b150e36b0729a2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7630958b9f95a915: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7ce1aca9817d26ca: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7d4242f5ec06be8f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7de66865b572c372: std::cell::RefCell<Option<Arc<String>>>,
__nm_t7e59852307ebb3ab: std::cell::RefCell<Option<Arc<String>>>,
__nm_t85f01e661e521fdb: std::cell::RefCell<Option<Arc<String>>>,
__nm_t87ccc4a815fc00ce: std::cell::RefCell<Option<Arc<String>>>,
__nm_t890a516885a0e93e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8df6b4a017f8604f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8dff35bfa74037b4: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8eadb1458a59a45f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t8ec64cb51f29ad73: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9147a4787588aac2: std::cell::RefCell<Option<Arc<String>>>,
__nm_t92ae99dd4913747e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t944418a083a6034f: std::cell::RefCell<Option<Arc<String>>>,
__nm_t95151d61bd33b1e6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9515948451f1ed54: std::cell::RefCell<Option<Arc<String>>>,
__nm_t96f2c46d1f2c20ba: std::cell::RefCell<Option<Arc<String>>>,
__nm_t99445b6fcd402a7e: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9a89104ceb460bf6: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9dc9fd89e92834aa: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9ddbd027c1af55ea: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9e6ccf2bd40ccd73: std::cell::RefCell<Option<Arc<String>>>,
__nm_t9f5c4f0e0559dba2: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta3495f9154a02a09: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta47c8abb316740f1: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta55b9302ec071120: std::cell::RefCell<Option<Arc<String>>>,
__nm_ta79dc0c08fc9336b: std::cell::RefCell<Option<Arc<String>>>,
__nm_taa009a244ca756a6: std::cell::RefCell<Option<Arc<String>>>,
__nm_taac851aa4442229d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tab263ab6d1cbb196: std::cell::RefCell<Option<Arc<String>>>,
__nm_tad999cb3595f2e29: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb24a5876733d2e89: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3567205c278791d: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb3a16a0627226fb4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb6de26b1bbd9d889: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb76ab85461c70eb3: std::cell::RefCell<Option<Arc<String>>>,
__nm_tb85598ec2d5aab49: std::cell::RefCell<Option<Arc<String>>>,
__nm_tba85a7e78f79845b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbc88312ff8400cb2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbccf9675ddb4e96c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tbe2cec0c4ad55f29: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc2dd4539a8ad3e25: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc4522a444aceff5b: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc53076276e0c0460: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc56859000121560c: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc80f08ba1a7ceb71: std::cell::RefCell<Option<Arc<String>>>,
__nm_tc817a3adc1156a35: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc2515fc048ddba2: std::cell::RefCell<Option<Arc<String>>>,
__nm_tcc65a358ebe2d6d4: std::cell::RefCell<Option<Arc<String>>>,
__nm_tce3bd338827d5214: std::cell::RefCell<Option<Arc<String>>>,
__nm_td21fbfbf7b422280: std::cell::RefCell<Option<Arc<String>>>,
__nm_td7e78ef9a5a89079: std::cell::RefCell<Option<Arc<String>>>,
__nm_td92c31757fc1b7eb: std::cell::RefCell<Option<Arc<String>>>,
__nm_td9a955d19b38d96f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tda228ee5dc576ee3: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdaf93fff9c2ac2e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdda4e01519e87e79: std::cell::RefCell<Option<Arc<String>>>,
__nm_tdf174922d38a9e92: std::cell::RefCell<Option<Arc<String>>>,
__nm_te4ee4efa794e6db5: std::cell::RefCell<Option<Arc<String>>>,
__nm_te6d9a4ef52f0dc59: std::cell::RefCell<Option<Arc<String>>>,
__nm_te89a4cde241e6844: std::cell::RefCell<Option<Arc<String>>>,
__nm_tea0bef17aebc7063: std::cell::RefCell<Option<Arc<String>>>,
__nm_teb1d117f80b63dd1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf06c2ecf16ad0c70: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf08a4150a5920381: std::cell::RefCell<Option<Arc<String>>>,
__nm_tf3f8f96fae6e76bf: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfa0d368552a7035f: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfa4936d23c093dc8: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfacfe76ae66cb6ac: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb4ab9dc95bbb5e5: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfb57c70901b14bad: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfbaf8c2581e5e449: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfd54bc21bfb4e0e1: std::cell::RefCell<Option<Arc<String>>>,
__nm_tfde4253a55b7c4de: std::cell::RefCell<Option<Arc<String>>>,
k_std_array_filter_5daa710c_u_k97954dab: std::cell::RefCell<Option<Arc<Vec<Tstrata_substrate_product_OwnedEntity>>>>,
k_std_array_merge_d23d3c2f_u_k20954ebe: std::cell::RefCell<Option<Tstd_Tuple2_8e050a9b>>,
k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442: std::cell::RefCell<Option<Tstrata_types_Result_2a77e3f6>>,
k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231: std::cell::RefCell<Option<Tstrata_types_Result_318929c7>>,
k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534: std::cell::RefCell<Option<Tstrata_types_Result_b458f903>>,
k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e: std::cell::RefCell<Option<Tstrata_types_Result_318929c7>>,
k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4: std::cell::RefCell<Option<Tstrata_types_Result_bf59562b>>,
k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_c93ae201>>>>,
k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f: std::cell::RefCell<Option<Tstrata_types_Result_d2fe202b>>,
k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e: std::cell::RefCell<Option<Arc<Vec<Tstrata_substrate_product_InstalledRecord>>>>,
k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa: std::cell::RefCell<Option<Tstrata_types_Result_815ecb07>>,
k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9: std::cell::RefCell<Option<Tstrata_types_Result_eac5af0b>>,
k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c: std::cell::RefCell<Option<Tstrata_types_Result_48c63e4b>>,
k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3: std::cell::RefCell<Option<Arc<Vec<Tstrata_substrate_product_Unbuilt>>>>,
k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe: std::cell::RefCell<Option<Tstrata_types_Result_71c52d90>>,
k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64: std::cell::RefCell<Option<Tstrata_types_Result_71c52d90>>,
k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__5201220b_kbb047e32: std::cell::RefCell<Option<Tstd_Tuple2_47456d24>>,
k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4: std::cell::RefCell<Option<Tstd_Tuple2_fb7c312f>>,
k_strata_substrate_product_expressions_of__5201220b_kea9d5a24: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15: std::cell::RefCell<Option<Tstd_Tuple2_47456d24>>,
k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__9e906497_k016b0910: std::cell::RefCell<Option<Tstd_Tuple2_47456d24>>,
k_strata_substrate_product_expressions_of__9e906497_k8f185702: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926: std::cell::RefCell<Option<Tstd_Tuple2_fb7c312f>>,
k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb: std::cell::RefCell<Option<Tstd_Tuple2_47456d24>>,
k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_parse_list_03a31595_u_k72d4062a: std::cell::RefCell<Option<Tstrata_types_Result_f397ee50>>,
k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b: std::cell::RefCell<Option<Tstrata_types_Result_1827b603>>,
k_strata_substrate_product_parse_list_27ef959f_u_k7468871a: std::cell::RefCell<Option<Tstrata_types_Result_c923305f>>,
k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1: std::cell::RefCell<Option<Tstrata_types_Result_e7d1b428>>,
k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6: std::cell::RefCell<Option<Tstrata_types_Result_68f31d50>>,
k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142: std::cell::RefCell<Option<Tstrata_types_Result_5fa1f897>>,
k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45: std::cell::RefCell<Option<Tstrata_types_Result_527b125c>>,
k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8: std::cell::RefCell<Option<Tstrata_types_Result_a3fcc7b6>>,
k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0: std::cell::RefCell<Option<Tstrata_types_Result_ba13e324>>,
k_strata_substrate_product_parse_list_b3966baf_u_k08c03369: std::cell::RefCell<Option<Tstrata_types_Result_f84ddcb6>>,
k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653: std::cell::RefCell<Option<Tstrata_types_Result_d894e8d5>>,
k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512: std::cell::RefCell<Option<Tstrata_types_Result_381138ac>>,
k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec: std::cell::RefCell<Option<Tstrata_types_Result_5e593781>>,
k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2: std::cell::RefCell<Option<Tstrata_types_Result_64a2a18d>>,
k_strata_substrate_product_parse_map_12b0c934_u_k11789278: std::cell::RefCell<Option<Tstrata_types_Result_689205c2>>,
k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3: std::cell::RefCell<Option<Tstrata_types_Result_1af50578>>,
k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902: std::cell::RefCell<Option<Tstrata_types_Result_e95f812c>>,
k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d: std::cell::RefCell<Option<Tstrata_types_Result_70bc78bf>>,
k_strata_substrate_product_parse_map_68ffad28_u_k528eded5: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd: std::cell::RefCell<Option<Tstrata_types_Result_8686fe9c>>,
k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264: std::cell::RefCell<Option<Tstrata_types_Result_6816c1b3>>,
k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7: std::cell::RefCell<Option<Tstrata_types_Result_8e9abfbe>>,
k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f: std::cell::RefCell<Option<Tstrata_types_Result_fa2f71ab>>,
k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da: std::cell::RefCell<Option<Arc<String>>>,
k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3: std::cell::RefCell<Option<Tstd_Tuple2_57f12d19>>,
k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b: std::cell::RefCell<Option<Tstrata_types_Result_d629980e>>,
k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae: std::cell::RefCell<Option<Tstrata_types_Result_c86416eb>>,
k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a: std::cell::RefCell<Option<Tstrata_types_Result_426dc635>>,
k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061: std::cell::RefCell<Option<Tstrata_types_Result_c86416eb>>,
k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e: std::cell::RefCell<Option<Tstrata_types_Result_d57cd77e>>,
k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c: std::cell::RefCell<Option<Arc<String>>>,
k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e: std::cell::RefCell<Option<Tstd_Tuple2_f84ccbfb>>,
k_strata_substrate_product_read_settings_09aeb754_kd0113136: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395: std::cell::RefCell<Option<Tstrata_types_Result_6525f067>>,
k_strata_substrate_ui_build_35c397a2_u_k93f5dec3: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_substrate_ui_build_35c397a2_u_kc56f3f08: std::cell::RefCell<Option<Tstd_Tuple2_2187883f>>,
k_strata_substrate_ui_build_35c397a2_u_kd657187e: std::cell::RefCell<Option<Tstrata_types_Json>>,
k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c: std::cell::RefCell<Option<Arc<Vec<Tstrata_types_Json>>>>,
k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_12d38a66>>>>,
k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b: std::cell::RefCell<Option<Tstd_Option_e3f30334>>,
k_strata_substrate_ui_screen_view_access_087086f8_kdbead212: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82: std::cell::RefCell<Option<Arc<Vec<Arc<String>>>>>,
k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666: std::cell::RefCell<Option<Tstd_Option_e3f30334>>,
k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd: std::cell::RefCell<Option<Arc<Vec<Tstd_Tuple2_12d38a66>>>>,
k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e: std::cell::RefCell<Option<Tstrata_types_Json>>,
}
thread_local! { static __NM_KS: __nm_Ks = const { __nm_Ks { __nm_c0d5c8910c10c79fb: std::cell::RefCell::new(None), __nm_c0e5e25a44e392996: std::cell::RefCell::new(None), __nm_c144fb41293019ffb: std::cell::RefCell::new(None), __nm_c148df0f59dc6190c: std::cell::RefCell::new(None), __nm_c1b586e014aedd430: std::cell::RefCell::new(None), __nm_c1b7b0a112be7b460: std::cell::RefCell::new(None), __nm_c250640f99e7ba8ed: std::cell::RefCell::new(None), __nm_c2664c713c57c4b46: std::cell::RefCell::new(None), __nm_c2ad431bdd3230290: std::cell::RefCell::new(None), __nm_c2e9adcd428e6089b: std::cell::RefCell::new(None), __nm_c340b0e3c0ca04a22: std::cell::RefCell::new(None), __nm_c34ead392977cd968: std::cell::RefCell::new(None), __nm_c397f335f1a7a551e: std::cell::RefCell::new(None), __nm_c46d2489927bca85c: std::cell::RefCell::new(None), __nm_c483666fb1a47e597: std::cell::RefCell::new(None), __nm_c53916020d075f7ef: std::cell::RefCell::new(None), __nm_c59bf7628cedb6ed0: std::cell::RefCell::new(None), __nm_c60da956a0efc82e4: std::cell::RefCell::new(None), __nm_c65ad18ab9f336134: std::cell::RefCell::new(None), __nm_c6a9e8e51cbb18f01: std::cell::RefCell::new(None), __nm_c6c29b5aae6de8959: std::cell::RefCell::new(None), __nm_c7044886b9af99aef: std::cell::RefCell::new(None), __nm_c748d5846b8237367: std::cell::RefCell::new(None), __nm_c7d08040f59e2978b: std::cell::RefCell::new(None), __nm_c7d9f479e4b67435e: std::cell::RefCell::new(None), __nm_c7dc352d990dca6fd: std::cell::RefCell::new(None), __nm_c80391f55008301ea: std::cell::RefCell::new(None), __nm_c887a2637f52247d8: std::cell::RefCell::new(None), __nm_c99d0c1fe876cd729: std::cell::RefCell::new(None), __nm_c9ab3405b037f5aee: std::cell::RefCell::new(None), __nm_c9d6c4659507f6044: std::cell::RefCell::new(None), __nm_ca54f9460455cb027: std::cell::RefCell::new(None), __nm_ca703a342d7d11f44: std::cell::RefCell::new(None), __nm_caaeb858ea7b6a696: std::cell::RefCell::new(None), __nm_cbff9f4644b5a3a1b: std::cell::RefCell::new(None), __nm_cc43cd3152c0146d5: std::cell::RefCell::new(None), __nm_cca4a86d84e9265b4: std::cell::RefCell::new(None), __nm_ccd866dc036cb2e1d: std::cell::RefCell::new(None), __nm_cd3cb96dd71011a2a: std::cell::RefCell::new(None), __nm_cd44806a75e8356a1: std::cell::RefCell::new(None), __nm_cd8553772cad69445: std::cell::RefCell::new(None), __nm_cdfb4a3cb4c6e7ac1: std::cell::RefCell::new(None), __nm_ce976b50b3a22bcf2: std::cell::RefCell::new(None), __nm_cec7ff1a8d9ae5790: std::cell::RefCell::new(None), __nm_cee5d46d7317ce86b: std::cell::RefCell::new(None), __nm_cfb7bb8431c2b1e61: std::cell::RefCell::new(None), __nm_cfc67136ca0b3421b: std::cell::RefCell::new(None), __nm_cfda856dc71d0f431: std::cell::RefCell::new(None), __nm_cffb5dd7679e12e82: std::cell::RefCell::new(None), __nm_cffe6c06d97d8f81a: std::cell::RefCell::new(None), __nm_t001af81b3a657f43: std::cell::RefCell::new(None), __nm_t03fc49745f60d1d2: std::cell::RefCell::new(None), __nm_t0606f5559c571b23: std::cell::RefCell::new(None), __nm_t065b5a90b3b5ea28: std::cell::RefCell::new(None), __nm_t06cf00bf266a3062: std::cell::RefCell::new(None), __nm_t0767624864fd268a: std::cell::RefCell::new(None), __nm_t082c2750ac56fed7: std::cell::RefCell::new(None), __nm_t08ec6cc90f8a25a5: std::cell::RefCell::new(None), __nm_t08f0939b59186bba: std::cell::RefCell::new(None), __nm_t0c7176dfdb9ddc61: std::cell::RefCell::new(None), __nm_t0febacfb63d3d42c: std::cell::RefCell::new(None), __nm_t1040e350f8141b2e: std::cell::RefCell::new(None), __nm_t13a33da385fae705: std::cell::RefCell::new(None), __nm_t13bd0a601f49e7f4: std::cell::RefCell::new(None), __nm_t13f978d51ead2246: std::cell::RefCell::new(None), __nm_t14dac6a405901262: std::cell::RefCell::new(None), __nm_t171b9d428a69abd2: std::cell::RefCell::new(None), __nm_t17d085916a0e1980: std::cell::RefCell::new(None), __nm_t17f257ef7a888b42: std::cell::RefCell::new(None), __nm_t18b6ebaeee86299a: std::cell::RefCell::new(None), __nm_t18cd4d7f0a27030e: std::cell::RefCell::new(None), __nm_t1ac4171565cc4e30: std::cell::RefCell::new(None), __nm_t1cbe2c3134e0ac8e: std::cell::RefCell::new(None), __nm_t1f80f27a94a67389: std::cell::RefCell::new(None), __nm_t203d5e90d9698135: std::cell::RefCell::new(None), __nm_t214fb570cff5d0e6: std::cell::RefCell::new(None), __nm_t21a2543b386fef6a: std::cell::RefCell::new(None), __nm_t2251846ea946e2a7: std::cell::RefCell::new(None), __nm_t24f44a60b4bdddb5: std::cell::RefCell::new(None), __nm_t24f52ad7c7006428: std::cell::RefCell::new(None), __nm_t25af556c88c046c3: std::cell::RefCell::new(None), __nm_t26b4f4068c15591b: std::cell::RefCell::new(None), __nm_t2a76eab95a78aef3: std::cell::RefCell::new(None), __nm_t2b56ebfb59891868: std::cell::RefCell::new(None), __nm_t2e74f616d93a1ef3: std::cell::RefCell::new(None), __nm_t32680c0c293add69: std::cell::RefCell::new(None), __nm_t340d8d1f9b483108: std::cell::RefCell::new(None), __nm_t34cf85d360ae5d95: std::cell::RefCell::new(None), __nm_t35a775124da7c412: std::cell::RefCell::new(None), __nm_t369a0093dee4bc76: std::cell::RefCell::new(None), __nm_t370f94ec1a1f27dc: std::cell::RefCell::new(None), __nm_t3776096e9733584b: std::cell::RefCell::new(None), __nm_t37c21d16e3619723: std::cell::RefCell::new(None), __nm_t3a586aaa070548f1: std::cell::RefCell::new(None), __nm_t3cac52fb2fecd92e: std::cell::RefCell::new(None), __nm_t3de53c0c9ec093fd: std::cell::RefCell::new(None), __nm_t3eb2cd34362f29f5: std::cell::RefCell::new(None), __nm_t420eae9aaa1705f3: std::cell::RefCell::new(None), __nm_t43cdb33d3c416173: std::cell::RefCell::new(None), __nm_t46c782e85833834c: std::cell::RefCell::new(None), __nm_t47786195a864e097: std::cell::RefCell::new(None), __nm_t48d9220caae0810f: std::cell::RefCell::new(None), __nm_t49fb22fc436165b3: std::cell::RefCell::new(None), __nm_t4c39fa0a258d0ae0: std::cell::RefCell::new(None), __nm_t4d54f4973a3bbac5: std::cell::RefCell::new(None), __nm_t4de8e3d13e892d95: std::cell::RefCell::new(None), __nm_t4e3e7c215d40a943: std::cell::RefCell::new(None), __nm_t4eb20921f33ca459: std::cell::RefCell::new(None), __nm_t4f96131b72f4ed6b: std::cell::RefCell::new(None), __nm_t4fedd35a5b9918c4: std::cell::RefCell::new(None), __nm_t51426dc2863367d8: std::cell::RefCell::new(None), __nm_t516a6579558651cb: std::cell::RefCell::new(None), __nm_t5183519a1d341112: std::cell::RefCell::new(None), __nm_t550e117041cdb5e3: std::cell::RefCell::new(None), __nm_t571dc4b7f47c2daa: std::cell::RefCell::new(None), __nm_t5a7fabf7feff0fcb: std::cell::RefCell::new(None), __nm_t5b6c0817a60a0810: std::cell::RefCell::new(None), __nm_t6632155433afdc90: std::cell::RefCell::new(None), __nm_t6637f98eefd5393d: std::cell::RefCell::new(None), __nm_t6873a545fdc434c6: std::cell::RefCell::new(None), __nm_t68dc801a7b886e33: std::cell::RefCell::new(None), __nm_t6a587334aaa6e9f6: std::cell::RefCell::new(None), __nm_t6cbb580ddc7e08af: std::cell::RefCell::new(None), __nm_t6efef83df1a96d20: std::cell::RefCell::new(None), __nm_t72e17821cf34695f: std::cell::RefCell::new(None), __nm_t7377f77db2032719: std::cell::RefCell::new(None), __nm_t7387539cbbc4e4bb: std::cell::RefCell::new(None), __nm_t75419ae57e4af79c: std::cell::RefCell::new(None), __nm_t759c8cc1ed64c3c2: std::cell::RefCell::new(None), __nm_t75b150e36b0729a2: std::cell::RefCell::new(None), __nm_t7630958b9f95a915: std::cell::RefCell::new(None), __nm_t7ce1aca9817d26ca: std::cell::RefCell::new(None), __nm_t7d4242f5ec06be8f: std::cell::RefCell::new(None), __nm_t7de66865b572c372: std::cell::RefCell::new(None), __nm_t7e59852307ebb3ab: std::cell::RefCell::new(None), __nm_t85f01e661e521fdb: std::cell::RefCell::new(None), __nm_t87ccc4a815fc00ce: std::cell::RefCell::new(None), __nm_t890a516885a0e93e: std::cell::RefCell::new(None), __nm_t8df6b4a017f8604f: std::cell::RefCell::new(None), __nm_t8dff35bfa74037b4: std::cell::RefCell::new(None), __nm_t8eadb1458a59a45f: std::cell::RefCell::new(None), __nm_t8ec64cb51f29ad73: std::cell::RefCell::new(None), __nm_t9147a4787588aac2: std::cell::RefCell::new(None), __nm_t92ae99dd4913747e: std::cell::RefCell::new(None), __nm_t944418a083a6034f: std::cell::RefCell::new(None), __nm_t95151d61bd33b1e6: std::cell::RefCell::new(None), __nm_t9515948451f1ed54: std::cell::RefCell::new(None), __nm_t96f2c46d1f2c20ba: std::cell::RefCell::new(None), __nm_t99445b6fcd402a7e: std::cell::RefCell::new(None), __nm_t9a89104ceb460bf6: std::cell::RefCell::new(None), __nm_t9dc9fd89e92834aa: std::cell::RefCell::new(None), __nm_t9ddbd027c1af55ea: std::cell::RefCell::new(None), __nm_t9e6ccf2bd40ccd73: std::cell::RefCell::new(None), __nm_t9f5c4f0e0559dba2: std::cell::RefCell::new(None), __nm_ta3495f9154a02a09: std::cell::RefCell::new(None), __nm_ta47c8abb316740f1: std::cell::RefCell::new(None), __nm_ta55b9302ec071120: std::cell::RefCell::new(None), __nm_ta79dc0c08fc9336b: std::cell::RefCell::new(None), __nm_taa009a244ca756a6: std::cell::RefCell::new(None), __nm_taac851aa4442229d: std::cell::RefCell::new(None), __nm_tab263ab6d1cbb196: std::cell::RefCell::new(None), __nm_tad999cb3595f2e29: std::cell::RefCell::new(None), __nm_tb24a5876733d2e89: std::cell::RefCell::new(None), __nm_tb3567205c278791d: std::cell::RefCell::new(None), __nm_tb3a16a0627226fb4: std::cell::RefCell::new(None), __nm_tb6de26b1bbd9d889: std::cell::RefCell::new(None), __nm_tb76ab85461c70eb3: std::cell::RefCell::new(None), __nm_tb85598ec2d5aab49: std::cell::RefCell::new(None), __nm_tba85a7e78f79845b: std::cell::RefCell::new(None), __nm_tbc88312ff8400cb2: std::cell::RefCell::new(None), __nm_tbccf9675ddb4e96c: std::cell::RefCell::new(None), __nm_tbe2cec0c4ad55f29: std::cell::RefCell::new(None), __nm_tc2dd4539a8ad3e25: std::cell::RefCell::new(None), __nm_tc4522a444aceff5b: std::cell::RefCell::new(None), __nm_tc53076276e0c0460: std::cell::RefCell::new(None), __nm_tc56859000121560c: std::cell::RefCell::new(None), __nm_tc80f08ba1a7ceb71: std::cell::RefCell::new(None), __nm_tc817a3adc1156a35: std::cell::RefCell::new(None), __nm_tcc2515fc048ddba2: std::cell::RefCell::new(None), __nm_tcc65a358ebe2d6d4: std::cell::RefCell::new(None), __nm_tce3bd338827d5214: std::cell::RefCell::new(None), __nm_td21fbfbf7b422280: std::cell::RefCell::new(None), __nm_td7e78ef9a5a89079: std::cell::RefCell::new(None), __nm_td92c31757fc1b7eb: std::cell::RefCell::new(None), __nm_td9a955d19b38d96f: std::cell::RefCell::new(None), __nm_tda228ee5dc576ee3: std::cell::RefCell::new(None), __nm_tdaf93fff9c2ac2e5: std::cell::RefCell::new(None), __nm_tdda4e01519e87e79: std::cell::RefCell::new(None), __nm_tdf174922d38a9e92: std::cell::RefCell::new(None), __nm_te4ee4efa794e6db5: std::cell::RefCell::new(None), __nm_te6d9a4ef52f0dc59: std::cell::RefCell::new(None), __nm_te89a4cde241e6844: std::cell::RefCell::new(None), __nm_tea0bef17aebc7063: std::cell::RefCell::new(None), __nm_teb1d117f80b63dd1: std::cell::RefCell::new(None), __nm_tf06c2ecf16ad0c70: std::cell::RefCell::new(None), __nm_tf08a4150a5920381: std::cell::RefCell::new(None), __nm_tf3f8f96fae6e76bf: std::cell::RefCell::new(None), __nm_tfa0d368552a7035f: std::cell::RefCell::new(None), __nm_tfa4936d23c093dc8: std::cell::RefCell::new(None), __nm_tfacfe76ae66cb6ac: std::cell::RefCell::new(None), __nm_tfb4ab9dc95bbb5e5: std::cell::RefCell::new(None), __nm_tfb57c70901b14bad: std::cell::RefCell::new(None), __nm_tfbaf8c2581e5e449: std::cell::RefCell::new(None), __nm_tfd54bc21bfb4e0e1: std::cell::RefCell::new(None), __nm_tfde4253a55b7c4de: std::cell::RefCell::new(None), k_std_array_filter_5daa710c_u_k97954dab: std::cell::RefCell::new(None), k_std_array_merge_d23d3c2f_u_k20954ebe: std::cell::RefCell::new(None), k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k12276442: std::cell::RefCell::new(None), k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k472a3231: std::cell::RefCell::new(None), k_strata_substrate_json_de_bundle_Permissi_c69c62d8_k81f6e534: std::cell::RefCell::new(None), k_strata_substrate_json_de_bundle_Permissi_c69c62d8_ke3b6ea9e: std::cell::RefCell::new(None), k_strata_substrate_json_de_bundle_Permissi_c69c62d8_kfe68714d: std::cell::RefCell::new(None), k_strata_substrate_json_de_product_Platfor_b8bb0954_k74f7b4bc: std::cell::RefCell::new(None), k_strata_substrate_json_de_product_Platfor_b8bb0954_k872508b4: std::cell::RefCell::new(None), k_strata_substrate_json_de_product_Platfor_b8bb0954_kb48fc2cd: std::cell::RefCell::new(None), k_strata_substrate_json_de_product_Platfor_b8bb0954_kc9eb720f: std::cell::RefCell::new(None), k_strata_substrate_json_str_product_Instal_1f7d1174_kdd0ab639: std::cell::RefCell::new(None), k_strata_substrate_json_str_product_OwnedE_54eb1dbb_k66917c22: std::cell::RefCell::new(None), k_strata_substrate_json_str_product_Platfo_8e2a1526_kcc7b461c: std::cell::RefCell::new(None), k_strata_substrate_product_BUILT_SECTIONS_b9bf9d89_kf4130164: std::cell::RefCell::new(None), k_strata_substrate_product_BUNDLE_MEMBERS_62efc325_ka707bd63: std::cell::RefCell::new(None), k_strata_substrate_product_InstalledRecord_a063514f_k090fc37e: std::cell::RefCell::new(None), k_strata_substrate_product_InstalledRecord_b5b3db08_kbf183ffa: std::cell::RefCell::new(None), k_strata_substrate_product_ProductBundle_f_3efa7488_k1d41b2d9: std::cell::RefCell::new(None), k_strata_substrate_product_ProductBundle_f_3efa7488_k9f07eef7: std::cell::RefCell::new(None), k_strata_substrate_product_ProductBundle_f_3efa7488_kf0dfe55c: std::cell::RefCell::new(None), k_strata_substrate_product_ProductBundle_f_3efa7488_kf39d69e3: std::cell::RefCell::new(None), k_strata_substrate_product_SegmentChanges__e45e6091_kd446fffe: std::cell::RefCell::new(None), k_strata_substrate_product_SegmentChanges__e45e6091_u_k57581b64: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__3472f997_u_kc7c9a851: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__5201220b_kbb047e32: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__5201220b_kbc01c7f4: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__5201220b_kea9d5a24: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__6b3d4d6b_k5f48c004: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__6b3d4d6b_ke00d3b15: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__8f6a53bf_k79f599ea: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__9e906497_k016b0910: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__9e906497_k8f185702: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__a0398e8e_kfe2e761f: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__a46447ed_kf5d30a8f: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__ad0ccc06_kd9465049: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__f2894fa0_u_k528e76b0: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__f2894fa0_u_k57349926: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__f2894fa0_u_kb2a1d4fb: std::cell::RefCell::new(None), k_strata_substrate_product_expressions_of__f5ffb31c_k4c98c7dc: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_03a31595_u_k72d4062a: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_1bbbc158_u_k5d28282b: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_27ef959f_u_k7468871a: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_4f74e55d_u_k2fd486e1: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_5a015007_u_k6ccd73c6: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_764e8f80_u_kc7cce142: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_78c795db_u_k38f7ea45: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_8f85c32c_u_k9de69be8: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_9134bfda_u_k75f6abe0: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_b3966baf_u_k08c03369: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_c8ed93c0_u_k4d22d653: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_f1f80a7e_u_k817df512: std::cell::RefCell::new(None), k_strata_substrate_product_parse_list_f7a49db3_u_k60795fec: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_00411a99_u_ka1871e9c: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_00411a99_u_kf07f07c2: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_12b0c934_u_k11789278: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_12b0c934_u_k411d45ad: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_1fe2ec6a_u_k5811ecbe: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_1fe2ec6a_u_k9cc900d3: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_23b0cd18_u_kd753ffee: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_23b0cd18_u_kfe3c2902: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_68ffad28_u_k2576f55d: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_68ffad28_u_k528eded5: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_7a6d4389_u_k32a51ad3: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_7a6d4389_u_k7768affd: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_ae7dd33d_u_k4149d264: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_ae7dd33d_u_k60d1c4ae: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_b93eaa0e_u_k028733c7: std::cell::RefCell::new(None), k_strata_substrate_product_parse_map_b93eaa0e_u_k233cc53f: std::cell::RefCell::new(None), k_strata_substrate_product_parse_role_perm_4996b9de_k00df19da: std::cell::RefCell::new(None), k_strata_substrate_product_parse_role_perm_4996b9de_ke082aea3: std::cell::RefCell::new(None), k_strata_substrate_product_parse_role_perm_4996b9de_ke12dfb6b: std::cell::RefCell::new(None), k_strata_substrate_product_parse_role_perm_e0122ea4_u_k460e86ae: std::cell::RefCell::new(None), k_strata_substrate_product_parse_role_perm_e0122ea4_u_kce03284a: std::cell::RefCell::new(None), k_strata_substrate_product_read_declaratio_8a186d91_k8ed7b0e4: std::cell::RefCell::new(None), k_strata_substrate_product_read_event_kind_34bcc654_u_k1be74061: std::cell::RefCell::new(None), k_strata_substrate_product_read_event_kind_3a0b46d4_k170ad44e: std::cell::RefCell::new(None), k_strata_substrate_product_read_event_kind_3a0b46d4_k429a3c6c: std::cell::RefCell::new(None), k_strata_substrate_product_read_event_kind_3a0b46d4_k54046a6e: std::cell::RefCell::new(None), k_strata_substrate_product_read_settings_09aeb754_kd0113136: std::cell::RefCell::new(None), k_strata_substrate_product_text_to_ast_6607c626_u_k013b6395: std::cell::RefCell::new(None), k_strata_substrate_ui_build_35c397a2_u_k93f5dec3: std::cell::RefCell::new(None), k_strata_substrate_ui_build_35c397a2_u_kc56f3f08: std::cell::RefCell::new(None), k_strata_substrate_ui_build_35c397a2_u_kd657187e: std::cell::RefCell::new(None), k_strata_substrate_ui_object_shape_e5001e25_u_k6285b18c: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_k7ca1be42: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_kd06b755b: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_kdbead212: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_u_k4d05ad82: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_u_k77b37666: std::cell::RefCell::new(None), k_strata_substrate_ui_screen_view_access_087086f8_u_kaff68edd: std::cell::RefCell::new(None), k_strata_substrate_ui_section_shapes_4580cc46_u_k0bed4e1e: std::cell::RefCell::new(None), } }; }
#[inline]
fn __nm_c0d5c8910c10c79fb() -> Tstd_Option_0c3d9270 { __NM_KS.with(|k| __nm_kget(&k.__nm_c0d5c8910c10c79fb, || Tstd_Option_0c3d9270 { v: Arc::new(__nm_Tstd_Option_0c3d9270::C0) })) }
#[inline]
fn __nm_c0e5e25a44e392996() -> Tstd_Option_85a400cc { __NM_KS.with(|k| __nm_kget(&k.__nm_c0e5e25a44e392996, || Tstd_Option_85a400cc { v: Arc::new(__nm_Tstd_Option_85a400cc::C0) })) }
#[inline]
fn __nm_c144fb41293019ffb() -> Tstd_Option_28373926 { __NM_KS.with(|k| __nm_kget(&k.__nm_c144fb41293019ffb, || Tstd_Option_28373926 { v: Arc::new(__nm_Tstd_Option_28373926::C0) })) }
#[inline]
fn __nm_c148df0f59dc6190c() -> Tstd_Option_f2e77094 { __NM_KS.with(|k| __nm_kget(&k.__nm_c148df0f59dc6190c, || Tstd_Option_f2e77094 { v: Arc::new(__nm_Tstd_Option_f2e77094::C0) })) }
#[inline]
fn __nm_c1b586e014aedd430() -> Tstd_Option_eecd993a { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b586e014aedd430, || Tstd_Option_eecd993a { v: Arc::new(__nm_Tstd_Option_eecd993a::C0) })) }
#[inline]
fn __nm_c1b7b0a112be7b460() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c1b7b0a112be7b460, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C16) })) }
#[inline]
fn __nm_c250640f99e7ba8ed() -> Tstd_Option_6afa7963 { __NM_KS.with(|k| __nm_kget(&k.__nm_c250640f99e7ba8ed, || Tstd_Option_6afa7963 { v: Arc::new(__nm_Tstd_Option_6afa7963::C0) })) }
#[inline]
fn __nm_c2664c713c57c4b46() -> Tstd_Option_6287af5a { __NM_KS.with(|k| __nm_kget(&k.__nm_c2664c713c57c4b46, || Tstd_Option_6287af5a { v: Arc::new(__nm_Tstd_Option_6287af5a::C0) })) }
#[inline]
fn __nm_c2ad431bdd3230290() -> Tstd_Option_f8e46209 { __NM_KS.with(|k| __nm_kget(&k.__nm_c2ad431bdd3230290, || Tstd_Option_f8e46209 { v: Arc::new(__nm_Tstd_Option_f8e46209::C0) })) }
#[inline]
fn __nm_c2e9adcd428e6089b() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c2e9adcd428e6089b, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C8) })) }
#[inline]
fn __nm_c340b0e3c0ca04a22() -> Tstd_Option_e7b653d4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c340b0e3c0ca04a22, || Tstd_Option_e7b653d4 { v: Arc::new(__nm_Tstd_Option_e7b653d4::C0) })) }
#[inline]
fn __nm_c34ead392977cd968() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c34ead392977cd968, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C3) })) }
#[inline]
fn __nm_c397f335f1a7a551e() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c397f335f1a7a551e, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C7) })) }
#[inline]
fn __nm_c46d2489927bca85c() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c46d2489927bca85c, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C20) })) }
#[inline]
fn __nm_c483666fb1a47e597() -> Tstd_Option_db508fe3 { __NM_KS.with(|k| __nm_kget(&k.__nm_c483666fb1a47e597, || Tstd_Option_db508fe3 { v: Arc::new(__nm_Tstd_Option_db508fe3::C0) })) }
#[inline]
fn __nm_c53916020d075f7ef() -> Tstd_Option_6aa346c5 { __NM_KS.with(|k| __nm_kget(&k.__nm_c53916020d075f7ef, || Tstd_Option_6aa346c5 { v: Arc::new(__nm_Tstd_Option_6aa346c5::C0) })) }
#[inline]
fn __nm_c59bf7628cedb6ed0() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c59bf7628cedb6ed0, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C13) })) }
#[inline]
fn __nm_c60da956a0efc82e4() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c60da956a0efc82e4, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C2) })) }
#[inline]
fn __nm_c65ad18ab9f336134() -> Tstd_Option_583c48b4 { __NM_KS.with(|k| __nm_kget(&k.__nm_c65ad18ab9f336134, || Tstd_Option_583c48b4 { v: Arc::new(__nm_Tstd_Option_583c48b4::C0) })) }
#[inline]
fn __nm_c6a9e8e51cbb18f01() -> Tstd_Option_e247e6e2 { __NM_KS.with(|k| __nm_kget(&k.__nm_c6a9e8e51cbb18f01, || Tstd_Option_e247e6e2 { v: Arc::new(__nm_Tstd_Option_e247e6e2::C0) })) }
#[inline]
fn __nm_c6c29b5aae6de8959() -> Tstd_Option_c8e7db2b { __NM_KS.with(|k| __nm_kget(&k.__nm_c6c29b5aae6de8959, || Tstd_Option_c8e7db2b { v: Arc::new(__nm_Tstd_Option_c8e7db2b::C0) })) }
#[inline]
fn __nm_c7044886b9af99aef() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c7044886b9af99aef, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C4) })) }
#[inline]
fn __nm_c748d5846b8237367() -> Tstd_Option_af2ab5ca { __NM_KS.with(|k| __nm_kget(&k.__nm_c748d5846b8237367, || Tstd_Option_af2ab5ca { v: Arc::new(__nm_Tstd_Option_af2ab5ca::C0) })) }
#[inline]
fn __nm_c7d08040f59e2978b() -> Tstd_Option_e67dac91 { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d08040f59e2978b, || Tstd_Option_e67dac91 { v: Arc::new(__nm_Tstd_Option_e67dac91::C0) })) }
#[inline]
fn __nm_c7d9f479e4b67435e() -> Tstrata_types_Json { __NM_KS.with(|k| __nm_kget(&k.__nm_c7d9f479e4b67435e, || Tstrata_types_Json { v: Arc::new(__nm_Tstrata_types_Json::C0) })) }
#[inline]
fn __nm_c7dc352d990dca6fd() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c7dc352d990dca6fd, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C5) })) }
#[inline]
fn __nm_c80391f55008301ea() -> Tstd_Option_dc91a3d8 { __NM_KS.with(|k| __nm_kget(&k.__nm_c80391f55008301ea, || Tstd_Option_dc91a3d8 { v: Arc::new(__nm_Tstd_Option_dc91a3d8::C0) })) }
#[inline]
fn __nm_c887a2637f52247d8() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c887a2637f52247d8, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C17) })) }
#[inline]
fn __nm_c99d0c1fe876cd729() -> Tstd_Option_fc93d43d { __NM_KS.with(|k| __nm_kget(&k.__nm_c99d0c1fe876cd729, || Tstd_Option_fc93d43d { v: Arc::new(__nm_Tstd_Option_fc93d43d::C0) })) }
#[inline]
fn __nm_c9ab3405b037f5aee() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c9ab3405b037f5aee, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C18) })) }
#[inline]
fn __nm_c9d6c4659507f6044() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_c9d6c4659507f6044, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C9) })) }
#[inline]
fn __nm_ca54f9460455cb027() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ca54f9460455cb027, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C19) })) }
#[inline]
fn __nm_ca703a342d7d11f44() -> Tstd_Option_91649729 { __NM_KS.with(|k| __nm_kget(&k.__nm_ca703a342d7d11f44, || Tstd_Option_91649729 { v: Arc::new(__nm_Tstd_Option_91649729::C0) })) }
#[inline]
fn __nm_caaeb858ea7b6a696() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_caaeb858ea7b6a696, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C12) })) }
#[inline]
fn __nm_cbff9f4644b5a3a1b() -> Tstrata_substrate_product_BundleErrorKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cbff9f4644b5a3a1b, || Tstrata_substrate_product_BundleErrorKind { v: Arc::new(__nm_Tstrata_substrate_product_BundleErrorKind::C0) })) }
#[inline]
fn __nm_cc43cd3152c0146d5() -> Tstd_Option_9106fc70 { __NM_KS.with(|k| __nm_kget(&k.__nm_cc43cd3152c0146d5, || Tstd_Option_9106fc70 { v: Arc::new(__nm_Tstd_Option_9106fc70::C0) })) }
#[inline]
fn __nm_cca4a86d84e9265b4() -> Tstd_Option_502d9016 { __NM_KS.with(|k| __nm_kget(&k.__nm_cca4a86d84e9265b4, || Tstd_Option_502d9016 { v: Arc::new(__nm_Tstd_Option_502d9016::C0) })) }
#[inline]
fn __nm_ccd866dc036cb2e1d() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_ccd866dc036cb2e1d, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C6) })) }
#[inline]
fn __nm_cd3cb96dd71011a2a() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cd3cb96dd71011a2a, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C14) })) }
#[inline]
fn __nm_cd44806a75e8356a1() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cd44806a75e8356a1, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C1) })) }
#[inline]
fn __nm_cd8553772cad69445() -> Tstrata_types_Action { __NM_KS.with(|k| __nm_kget(&k.__nm_cd8553772cad69445, || Tstrata_types_Action { v: Arc::new(__nm_Tstrata_types_Action::C0) })) }
#[inline]
fn __nm_cdfb4a3cb4c6e7ac1() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cdfb4a3cb4c6e7ac1, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C10) })) }
#[inline]
fn __nm_ce976b50b3a22bcf2() -> Tstd_Option_ac72a09a { __NM_KS.with(|k| __nm_kget(&k.__nm_ce976b50b3a22bcf2, || Tstd_Option_ac72a09a { v: Arc::new(__nm_Tstd_Option_ac72a09a::C0) })) }
#[inline]
fn __nm_cec7ff1a8d9ae5790() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cec7ff1a8d9ae5790, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C0) })) }
#[inline]
fn __nm_cee5d46d7317ce86b() -> Tstd_Option_dd6e64c0 { __NM_KS.with(|k| __nm_kget(&k.__nm_cee5d46d7317ce86b, || Tstd_Option_dd6e64c0 { v: Arc::new(__nm_Tstd_Option_dd6e64c0::C0) })) }
#[inline]
fn __nm_cfb7bb8431c2b1e61() -> Tstd_Option_e3f30334 { __NM_KS.with(|k| __nm_kget(&k.__nm_cfb7bb8431c2b1e61, || Tstd_Option_e3f30334 { v: Arc::new(__nm_Tstd_Option_e3f30334::C0) })) }
#[inline]
fn __nm_cfc67136ca0b3421b() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfc67136ca0b3421b, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C15) })) }
#[inline]
fn __nm_cfda856dc71d0f431() -> Tstrata_types_EntityKind { __NM_KS.with(|k| __nm_kget(&k.__nm_cfda856dc71d0f431, || Tstrata_types_EntityKind { v: Arc::new(__nm_Tstrata_types_EntityKind::C11) })) }
#[inline]
fn __nm_cffb5dd7679e12e82() -> Tstd_Option_48120f70 { __NM_KS.with(|k| __nm_kget(&k.__nm_cffb5dd7679e12e82, || Tstd_Option_48120f70 { v: Arc::new(__nm_Tstd_Option_48120f70::C0) })) }
#[inline]
fn __nm_cffe6c06d97d8f81a() -> Tstd_Option_5fb31810 { __NM_KS.with(|k| __nm_kget(&k.__nm_cffe6c06d97d8f81a, || Tstd_Option_5fb31810 { v: Arc::new(__nm_Tstd_Option_5fb31810::C0) })) }
#[inline]
fn __nm_t001af81b3a657f43() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t001af81b3a657f43, || Arc::new(String::from("file")))) }
#[inline]
fn __nm_t03fc49745f60d1d2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t03fc49745f60d1d2, || Arc::new(String::from("workflows")))) }
#[inline]
fn __nm_t0606f5559c571b23() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0606f5559c571b23, || Arc::new(String::from("capabilities")))) }
#[inline]
fn __nm_t065b5a90b3b5ea28() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t065b5a90b3b5ea28, || Arc::new(String::from("ledger-limits")))) }
#[inline]
fn __nm_t06cf00bf266a3062() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t06cf00bf266a3062, || Arc::new(String::from("unknown member ")))) }
#[inline]
fn __nm_t0767624864fd268a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0767624864fd268a, || Arc::new(String::from("unknown field `")))) }
#[inline]
fn __nm_t082c2750ac56fed7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t082c2750ac56fed7, || Arc::new(String::from("ref<")))) }
#[inline]
fn __nm_t08ec6cc90f8a25a5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08ec6cc90f8a25a5, || Arc::new(String::from("\"below\":")))) }
#[inline]
fn __nm_t08f0939b59186bba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t08f0939b59186bba, || Arc::new(String::from("kind")))) }
#[inline]
fn __nm_t0c7176dfdb9ddc61() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0c7176dfdb9ddc61, || Arc::new(String::from("ledger-pools")))) }
#[inline]
fn __nm_t0febacfb63d3d42c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t0febacfb63d3d42c, || Arc::new(String::from("role-permissions gives permissions to ")))) }
#[inline]
fn __nm_t1040e350f8141b2e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1040e350f8141b2e, || Arc::new(String::from("owner")))) }
#[inline]
fn __nm_t13a33da385fae705() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13a33da385fae705, || Arc::new(String::from("\"owns\":")))) }
#[inline]
fn __nm_t13bd0a601f49e7f4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13bd0a601f49e7f4, || Arc::new(String::from("segments")))) }
#[inline]
fn __nm_t13f978d51ead2246() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t13f978d51ead2246, || Arc::new(String::from("notice-templates")))) }
#[inline]
fn __nm_t14dac6a405901262() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t14dac6a405901262, || Arc::new(String::from("event-kinds")))) }
#[inline]
fn __nm_t171b9d428a69abd2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t171b9d428a69abd2, || Arc::new(String::from("tenant bundle: event-kinds: ")))) }
#[inline]
fn __nm_t17d085916a0e1980() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t17d085916a0e1980, || Arc::new(String::from("holds")))) }
#[inline]
fn __nm_t17f257ef7a888b42() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t17f257ef7a888b42, || Arc::new(String::from("query")))) }
#[inline]
fn __nm_t18b6ebaeee86299a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t18b6ebaeee86299a, || Arc::new(String::from("tenant bundle: role-permissions: ")))) }
#[inline]
fn __nm_t18cd4d7f0a27030e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t18cd4d7f0a27030e, || Arc::new(String::from("missing field `min`")))) }
#[inline]
fn __nm_t1ac4171565cc4e30() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1ac4171565cc4e30, || Arc::new(String::from("\"product\":")))) }
#[inline]
fn __nm_t1cbe2c3134e0ac8e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1cbe2c3134e0ac8e, || Arc::new(String::from("[")))) }
#[inline]
fn __nm_t1f80f27a94a67389() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t1f80f27a94a67389, || Arc::new(String::from("screen")))) }
#[inline]
fn __nm_t203d5e90d9698135() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t203d5e90d9698135, || Arc::new(String::from("template")))) }
#[inline]
fn __nm_t214fb570cff5d0e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t214fb570cff5d0e6, || Arc::new(String::from("pool")))) }
#[inline]
fn __nm_t21a2543b386fef6a() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t21a2543b386fef6a, || Arc::new(String::from("auth")))) }
#[inline]
fn __nm_t2251846ea946e2a7() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2251846ea946e2a7, || Arc::new(String::from("Principal")))) }
#[inline]
fn __nm_t24f44a60b4bdddb5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t24f44a60b4bdddb5, || Arc::new(String::from("invalid type: ")))) }
#[inline]
fn __nm_t24f52ad7c7006428() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t24f52ad7c7006428, || Arc::new(String::from("?")))) }
#[inline]
fn __nm_t25af556c88c046c3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t25af556c88c046c3, || Arc::new(String::from("the document must be an object")))) }
#[inline]
fn __nm_t26b4f4068c15591b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t26b4f4068c15591b, || Arc::new(String::from("}")))) }
#[inline]
fn __nm_t2a76eab95a78aef3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2a76eab95a78aef3, || Arc::new(String::from("read")))) }
#[inline]
fn __nm_t2b56ebfb59891868() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2b56ebfb59891868, || Arc::new(String::from("inputs")))) }
#[inline]
fn __nm_t2e74f616d93a1ef3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t2e74f616d93a1ef3, || Arc::new(String::from("guard")))) }
#[inline]
fn __nm_t32680c0c293add69() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t32680c0c293add69, || Arc::new(String::from("role-permissions")))) }
#[inline]
fn __nm_t340d8d1f9b483108() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t340d8d1f9b483108, || Arc::new(String::from("app.")))) }
#[inline]
fn __nm_t34cf85d360ae5d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t34cf85d360ae5d95, || Arc::new(String::from("platform")))) }
#[inline]
fn __nm_t35a775124da7c412() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t35a775124da7c412, || Arc::new(String::from("#")))) }
#[inline]
fn __nm_t369a0093dee4bc76() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t369a0093dee4bc76, || Arc::new(String::from("action")))) }
#[inline]
fn __nm_t370f94ec1a1f27dc() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t370f94ec1a1f27dc, || Arc::new(String::from("bool")))) }
#[inline]
fn __nm_t3776096e9733584b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3776096e9733584b, || Arc::new(String::from("")))) }
#[inline]
fn __nm_t37c21d16e3619723() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t37c21d16e3619723, || Arc::new(String::from("\"Var\"")))) }
#[inline]
fn __nm_t3a586aaa070548f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3a586aaa070548f1, || Arc::new(String::from(".")))) }
#[inline]
fn __nm_t3cac52fb2fecd92e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3cac52fb2fecd92e, || Arc::new(String::from("\"platform\":")))) }
#[inline]
fn __nm_t3de53c0c9ec093fd() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3de53c0c9ec093fd, || Arc::new(String::from("conditions")))) }
#[inline]
fn __nm_t3eb2cd34362f29f5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t3eb2cd34362f29f5, || Arc::new(String::from("depth")))) }
#[inline]
fn __nm_t420eae9aaa1705f3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t420eae9aaa1705f3, || Arc::new(String::from("separations")))) }
#[inline]
fn __nm_t43cdb33d3c416173() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t43cdb33d3c416173, || Arc::new(String::from("list<")))) }
#[inline]
fn __nm_t46c782e85833834c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t46c782e85833834c, || Arc::new(String::from("settings")))) }
#[inline]
fn __nm_t47786195a864e097() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t47786195a864e097, || Arc::new(String::from("set")))) }
#[inline]
fn __nm_t48d9220caae0810f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t48d9220caae0810f, || Arc::new(String::from("invalid length ")))) }
#[inline]
fn __nm_t49fb22fc436165b3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t49fb22fc436165b3, || Arc::new(String::from("marks")))) }
#[inline]
fn __nm_t4c39fa0a258d0ae0() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4c39fa0a258d0ae0, || Arc::new(String::from("must be a list of definitions")))) }
#[inline]
fn __nm_t4d54f4973a3bbac5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4d54f4973a3bbac5, || Arc::new(String::from("displayType")))) }
#[inline]
fn __nm_t4de8e3d13e892d95() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4de8e3d13e892d95, || Arc::new(String::from("steps")))) }
#[inline]
fn __nm_t4e3e7c215d40a943() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4e3e7c215d40a943, || Arc::new(String::from("struct PlatformRange")))) }
#[inline]
fn __nm_t4eb20921f33ca459() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4eb20921f33ca459, || Arc::new(String::from("actions")))) }
#[inline]
fn __nm_t4f96131b72f4ed6b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4f96131b72f4ed6b, || Arc::new(String::from("content has the section ")))) }
#[inline]
fn __nm_t4fedd35a5b9918c4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t4fedd35a5b9918c4, || Arc::new(String::from("object")))) }
#[inline]
fn __nm_t51426dc2863367d8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t51426dc2863367d8, || Arc::new(String::from(":")))) }
#[inline]
fn __nm_t516a6579558651cb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t516a6579558651cb, || Arc::new(String::from("time")))) }
#[inline]
fn __nm_t5183519a1d341112() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5183519a1d341112, || Arc::new(String::from("\"id\":")))) }
#[inline]
fn __nm_t550e117041cdb5e3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t550e117041cdb5e3, || Arc::new(String::from("layout")))) }
#[inline]
fn __nm_t571dc4b7f47c2daa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t571dc4b7f47c2daa, || Arc::new(String::from("policies")))) }
#[inline]
fn __nm_t5a7fabf7feff0fcb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5a7fabf7feff0fcb, || Arc::new(String::from("matched")))) }
#[inline]
fn __nm_t5b6c0817a60a0810() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t5b6c0817a60a0810, || Arc::new(String::from("\"Now\"")))) }
#[inline]
fn __nm_t6632155433afdc90() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6632155433afdc90, || Arc::new(String::from("\"Through\"")))) }
#[inline]
fn __nm_t6637f98eefd5393d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6637f98eefd5393d, || Arc::new(String::from("aggregate")))) }
#[inline]
fn __nm_t6873a545fdc434c6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6873a545fdc434c6, || Arc::new(String::from("body")))) }
#[inline]
fn __nm_t68dc801a7b886e33() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t68dc801a7b886e33, || Arc::new(String::from("props")))) }
#[inline]
fn __nm_t6a587334aaa6e9f6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6a587334aaa6e9f6, || Arc::new(String::from("predicate: ")))) }
#[inline]
fn __nm_t6cbb580ddc7e08af() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6cbb580ddc7e08af, || Arc::new(String::from("${")))) }
#[inline]
fn __nm_t6efef83df1a96d20() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t6efef83df1a96d20, || Arc::new(String::from("\"min\":")))) }
#[inline]
fn __nm_t72e17821cf34695f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t72e17821cf34695f, || Arc::new(String::from("str")))) }
#[inline]
fn __nm_t7377f77db2032719() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7377f77db2032719, || Arc::new(String::from("predicate")))) }
#[inline]
fn __nm_t7387539cbbc4e4bb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7387539cbbc4e4bb, || Arc::new(String::from("forms")))) }
#[inline]
fn __nm_t75419ae57e4af79c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75419ae57e4af79c, || Arc::new(String::from("scope")))) }
#[inline]
fn __nm_t759c8cc1ed64c3c2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t759c8cc1ed64c3c2, || Arc::new(String::from("missing field `object`")))) }
#[inline]
fn __nm_t75b150e36b0729a2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t75b150e36b0729a2, || Arc::new(String::from("test")))) }
#[inline]
fn __nm_t7630958b9f95a915() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7630958b9f95a915, || Arc::new(String::from("Condition")))) }
#[inline]
fn __nm_t7ce1aca9817d26ca() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7ce1aca9817d26ca, || Arc::new(String::from("content")))) }
#[inline]
fn __nm_t7d4242f5ec06be8f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7d4242f5ec06be8f, || Arc::new(String::from("queries")))) }
#[inline]
fn __nm_t7de66865b572c372() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7de66865b572c372, || Arc::new(String::from("key")))) }
#[inline]
fn __nm_t7e59852307ebb3ab() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t7e59852307ebb3ab, || Arc::new(String::from("run_key")))) }
#[inline]
fn __nm_t85f01e661e521fdb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t85f01e661e521fdb, || Arc::new(String::from("content must be an object of sections")))) }
#[inline]
fn __nm_t87ccc4a815fc00ce() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t87ccc4a815fc00ce, || Arc::new(String::from("hash")))) }
#[inline]
fn __nm_t890a516885a0e93e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t890a516885a0e93e, || Arc::new(String::from("\"schema-version\":")))) }
#[inline]
fn __nm_t8df6b4a017f8604f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8df6b4a017f8604f, || Arc::new(String::from("the segment \"")))) }
#[inline]
fn __nm_t8dff35bfa74037b4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8dff35bfa74037b4, || Arc::new(String::from("address")))) }
#[inline]
fn __nm_t8eadb1458a59a45f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8eadb1458a59a45f, || Arc::new(String::from("tenant bundle: ")))) }
#[inline]
fn __nm_t8ec64cb51f29ad73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t8ec64cb51f29ad73, || Arc::new(String::from("platform: ")))) }
#[inline]
fn __nm_t9147a4787588aac2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9147a4787588aac2, || Arc::new(String::from("product must be lower-case words joined by hyphens, not ")))) }
#[inline]
fn __nm_t92ae99dd4913747e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t92ae99dd4913747e, || Arc::new(String::from("when")))) }
#[inline]
fn __nm_t944418a083a6034f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t944418a083a6034f, || Arc::new(String::from("automations")))) }
#[inline]
fn __nm_t95151d61bd33b1e6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t95151d61bd33b1e6, || Arc::new(String::from("view")))) }
#[inline]
fn __nm_t9515948451f1ed54() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9515948451f1ed54, || Arc::new(String::from("errors")))) }
#[inline]
fn __nm_t96f2c46d1f2c20ba() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t96f2c46d1f2c20ba, || Arc::new(String::from("operation")))) }
#[inline]
fn __nm_t99445b6fcd402a7e() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t99445b6fcd402a7e, || Arc::new(String::from("missing field `actions`")))) }
#[inline]
fn __nm_t9a89104ceb460bf6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9a89104ceb460bf6, || Arc::new(String::from("triggers")))) }
#[inline]
fn __nm_t9dc9fd89e92834aa() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9dc9fd89e92834aa, || Arc::new(String::from("int")))) }
#[inline]
fn __nm_t9ddbd027c1af55ea() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9ddbd027c1af55ea, || Arc::new(String::from("data did not match any variant of untagged enum PermissionSpec")))) }
#[inline]
fn __nm_t9e6ccf2bd40ccd73() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9e6ccf2bd40ccd73, || Arc::new(String::from("ref")))) }
#[inline]
fn __nm_t9f5c4f0e0559dba2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_t9f5c4f0e0559dba2, || Arc::new(String::from("fingerprint")))) }
#[inline]
fn __nm_ta3495f9154a02a09() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta3495f9154a02a09, || Arc::new(String::from("operations")))) }
#[inline]
fn __nm_ta47c8abb316740f1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta47c8abb316740f1, || Arc::new(String::from("default")))) }
#[inline]
fn __nm_ta55b9302ec071120() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta55b9302ec071120, || Arc::new(String::from("\"kind\":")))) }
#[inline]
fn __nm_ta79dc0c08fc9336b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_ta79dc0c08fc9336b, || Arc::new(String::from("record")))) }
#[inline]
fn __nm_taa009a244ca756a6() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taa009a244ca756a6, || Arc::new(String::from("sections")))) }
#[inline]
fn __nm_taac851aa4442229d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_taac851aa4442229d, || Arc::new(String::from("condition")))) }
#[inline]
fn __nm_tab263ab6d1cbb196() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tab263ab6d1cbb196, || Arc::new(String::from("ui")))) }
#[inline]
fn __nm_tad999cb3595f2e29() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tad999cb3595f2e29, || Arc::new(String::from("route")))) }
#[inline]
fn __nm_tb24a5876733d2e89() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb24a5876733d2e89, || Arc::new(String::from("value")))) }
#[inline]
fn __nm_tb3567205c278791d() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3567205c278791d, || Arc::new(String::from("name")))) }
#[inline]
fn __nm_tb3a16a0627226fb4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb3a16a0627226fb4, || Arc::new(String::from("transitions")))) }
#[inline]
fn __nm_tb6de26b1bbd9d889() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb6de26b1bbd9d889, || Arc::new(String::from("]")))) }
#[inline]
fn __nm_tb76ab85461c70eb3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb76ab85461c70eb3, || Arc::new(String::from("constraints")))) }
#[inline]
fn __nm_tb85598ec2d5aab49() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tb85598ec2d5aab49, || Arc::new(String::from("\"version\":")))) }
#[inline]
fn __nm_tba85a7e78f79845b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tba85a7e78f79845b, || Arc::new(String::from("messages")))) }
#[inline]
fn __nm_tbc88312ff8400cb2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbc88312ff8400cb2, || Arc::new(String::from("amount")))) }
#[inline]
fn __nm_tbccf9675ddb4e96c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbccf9675ddb4e96c, || Arc::new(String::from("required")))) }
#[inline]
fn __nm_tbe2cec0c4ad55f29() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tbe2cec0c4ad55f29, || Arc::new(String::from("mail-templates")))) }
#[inline]
fn __nm_tc2dd4539a8ad3e25() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc2dd4539a8ad3e25, || Arc::new(String::from("tokens")))) }
#[inline]
fn __nm_tc4522a444aceff5b() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc4522a444aceff5b, || Arc::new(String::from("reference")))) }
#[inline]
fn __nm_tc53076276e0c0460() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc53076276e0c0460, || Arc::new(String::from("principal")))) }
#[inline]
fn __nm_tc56859000121560c() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc56859000121560c, || Arc::new(String::from("version")))) }
#[inline]
fn __nm_tc80f08ba1a7ceb71() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc80f08ba1a7ceb71, || Arc::new(String::from("objects")))) }
#[inline]
fn __nm_tc817a3adc1156a35() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tc817a3adc1156a35, || Arc::new(String::from("at")))) }
#[inline]
fn __nm_tcc2515fc048ddba2() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc2515fc048ddba2, || Arc::new(String::from("language")))) }
#[inline]
fn __nm_tcc65a358ebe2d6d4() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tcc65a358ebe2d6d4, || Arc::new(String::from("title")))) }
#[inline]
fn __nm_tce3bd338827d5214() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tce3bd338827d5214, || Arc::new(String::from("invalid length 0, expected struct PlatformRange with 2 elements")))) }
#[inline]
fn __nm_td21fbfbf7b422280() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td21fbfbf7b422280, || Arc::new(String::from("must be a map from an id to its definition")))) }
#[inline]
fn __nm_td7e78ef9a5a89079() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td7e78ef9a5a89079, || Arc::new(String::from("{")))) }
#[inline]
fn __nm_td92c31757fc1b7eb() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td92c31757fc1b7eb, || Arc::new(String::from("views")))) }
#[inline]
fn __nm_td9a955d19b38d96f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_td9a955d19b38d96f, || Arc::new(String::from("joins")))) }
#[inline]
fn __nm_tda228ee5dc576ee3() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tda228ee5dc576ee3, || Arc::new(String::from("to")))) }
#[inline]
fn __nm_tdaf93fff9c2ac2e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdaf93fff9c2ac2e5, || Arc::new(String::from("single")))) }
#[inline]
fn __nm_tdda4e01519e87e79() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdda4e01519e87e79, || Arc::new(String::from("product ")))) }
#[inline]
fn __nm_tdf174922d38a9e92() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tdf174922d38a9e92, || Arc::new(String::from("unit")))) }
#[inline]
fn __nm_te4ee4efa794e6db5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te4ee4efa794e6db5, || Arc::new(String::from("unmatched")))) }
#[inline]
fn __nm_te6d9a4ef52f0dc59() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te6d9a4ef52f0dc59, || Arc::new(String::from("legs")))) }
#[inline]
fn __nm_te89a4cde241e6844() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_te89a4cde241e6844, || Arc::new(String::from("below")))) }
#[inline]
fn __nm_tea0bef17aebc7063() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tea0bef17aebc7063, || Arc::new(String::from("\"Param\"")))) }
#[inline]
fn __nm_teb1d117f80b63dd1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_teb1d117f80b63dd1, || Arc::new(String::from("shape")))) }
#[inline]
fn __nm_tf06c2ecf16ad0c70() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf06c2ecf16ad0c70, || Arc::new(String::from("live")))) }
#[inline]
fn __nm_tf08a4150a5920381() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf08a4150a5920381, || Arc::new(String::from("second")))) }
#[inline]
fn __nm_tf3f8f96fae6e76bf() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tf3f8f96fae6e76bf, || Arc::new(String::from("filter")))) }
#[inline]
fn __nm_tfa0d368552a7035f() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfa0d368552a7035f, || Arc::new(String::from("roles")))) }
#[inline]
fn __nm_tfa4936d23c093dc8() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfa4936d23c093dc8, || Arc::new(String::from("product")))) }
#[inline]
fn __nm_tfacfe76ae66cb6ac() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfacfe76ae66cb6ac, || Arc::new(String::from("min")))) }
#[inline]
fn __nm_tfb4ab9dc95bbb5e5() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb4ab9dc95bbb5e5, || Arc::new(String::from("expr")))) }
#[inline]
fn __nm_tfb57c70901b14bad() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfb57c70901b14bad, || Arc::new(String::from("fields")))) }
#[inline]
fn __nm_tfbaf8c2581e5e449() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfbaf8c2581e5e449, || Arc::new(String::from("ledger-units")))) }
#[inline]
fn __nm_tfd54bc21bfb4e0e1() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfd54bc21bfb4e0e1, || Arc::new(String::from("type")))) }
#[inline]
fn __nm_tfde4253a55b7c4de() -> Arc<String> { __NM_KS.with(|k| __nm_kget(&k.__nm_tfde4253a55b7c4de, || Arc::new(String::from("id")))) }

